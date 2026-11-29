use std::sync::Arc;
use std::time::Duration;

use api::{
    config::Config,
    constants::{env_keys, routes},
    router,
    state::AppState,
};
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use cache::keys;
use cache::Cache;
use catalog::{
    ImportJobService, ProductCatalog,
    testing::{FixedClock, FixedIds},
};
use db::testing::TestDb;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

const FIRST_ID: &str = "018f7b2a-9f62-7d0c-8c4f-7a1f37c1d001";
const SECOND_ID: &str = "018f7b2a-9f62-7d0c-8c4f-7a1f37c1d002";
const NOW: &str = "2026-01-01T00:00:00Z";

async fn app_for(test_db: &TestDb, ids: &[&str], cache: Cache) -> Router {
    let config = Config::from_lookup(|key| match key {
        env_keys::DATABASE_URL => Some(test_db.database_url().to_string()),
        env_keys::REDIS_URL => Some("redis://127.0.0.1:6379".to_string()),
        _ => None,
    })
    .expect("test config is valid");
    let ids = Arc::new(FixedIds::new(ids.iter().copied()));
    let clock = Arc::new(FixedClock::from_rfc3339(NOW));
    let catalog = ProductCatalog::new(ids.clone(), clock.clone());
    let import_jobs = ImportJobService::new(ids, clock);
    router(AppState::new(
        config,
        test_db.pool().await,
        cache,
        catalog,
        import_jobs,
    ))
}

async fn live_cache() -> Option<Cache> {
    let url = std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    match Cache::connect(&url).await {
        Ok(cache) => Some(cache),
        Err(error) => {
            eprintln!("skipping live Redis storefront test: {error}");
            None
        }
    }
}

fn storefront_uri(handle: &str) -> String {
    routes::STOREFRONT_PRODUCT.replace("{handle}", handle)
}

fn get(uri: &str) -> Request<Body> {
    Request::get(uri).body(Body::empty()).unwrap()
}

fn post_json(uri: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn patch_publication(id: &str, published: bool) -> Request<Body> {
    Request::builder()
        .method(Method::PATCH)
        .uri(routes::PRODUCT_PUBLICATION.replace("{id}", id))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "published": published }).to_string()))
        .unwrap()
}

fn laptop_request() -> Value {
    json!({
        "title": "Laptop",
        "handle": "laptop",
        "description": "Light laptop for travel.",
        "price_cents": 50000,
        "inventory_quantity": 10,
        "published": true
    })
}

fn phone_request() -> Value {
    json!({
        "title": "Phone",
        "handle": "phone",
        "price_cents": 30000,
        "inventory_quantity": 5,
        "published": false
    })
}

async fn send_html(app: &Router, request: Request<Body>) -> (StatusCode, String) {
    let response = app.clone().oneshot(request).await.expect("request failed");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body failed")
        .to_bytes();
    (status, String::from_utf8(bytes.to_vec()).expect("utf8 body"))
}

async fn send_json(app: &Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.clone().oneshot(request).await.expect("request failed");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body failed")
        .to_bytes();
    let body = serde_json::from_slice(&bytes).expect("json body");
    (status, body)
}

#[tokio::test]
async fn published_product_page_returns_html() {
    let test_db = TestDb::create().await;
    let app = app_for(&test_db, &[FIRST_ID], Cache::unavailable()).await;

    let (status, _) = send_json(&app, post_json(routes::PRODUCTS, laptop_request())).await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, html) = send_html(&app, get(&storefront_uri("laptop"))).await;

    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("<h1>Laptop</h1>"), "{html}");
    assert!(html.contains(r#"<p class="price">$500.00</p>"#), "{html}");
    assert!(
        html.contains(r#"<p class="availability">In stock (10 available)</p>"#),
        "{html}"
    );
    test_db.drop().await;
}

#[tokio::test]
async fn missing_handle_returns_404() {
    let test_db = TestDb::create().await;
    let app = app_for(&test_db, &[FIRST_ID], Cache::unavailable()).await;

    let (status, _) = send_html(&app, get(&storefront_uri("no-such-product"))).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    test_db.drop().await;
}

#[tokio::test]
async fn unpublished_product_returns_404() {
    let test_db = TestDb::create().await;
    let app = app_for(&test_db, &[FIRST_ID], Cache::unavailable()).await;

    let (status, _) = send_json(&app, post_json(routes::PRODUCTS, phone_request())).await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, _) = send_html(&app, get(&storefront_uri("phone"))).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    test_db.drop().await;
}

#[tokio::test]
async fn redis_unavailable_still_renders_html() {
    let test_db = TestDb::create().await;
    let app = app_for(&test_db, &[FIRST_ID], Cache::unavailable()).await;

    let (status, _) = send_json(&app, post_json(routes::PRODUCTS, laptop_request())).await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, html) = send_html(&app, get(&storefront_uri("laptop"))).await;

    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("<h1>Laptop</h1>"), "{html}");
    test_db.drop().await;
}

#[tokio::test]
async fn cache_hit_miss_and_publication_invalidation() {
    let Some(cache) = live_cache().await else {
        return;
    };

    let test_db = TestDb::create().await;
    let app = app_for(&test_db, &[FIRST_ID, SECOND_ID], cache.clone()).await;
    let cache_key = keys::storefront_product_page("laptop");
    let _ = cache.delete(&cache_key).await;

    let (status, created) = send_json(&app, post_json(routes::PRODUCTS, laptop_request())).await;
    assert_eq!(status, StatusCode::CREATED);
    let product_id = created["product"]["id"].as_str().expect("id").to_string();

    let (status, first_html) = send_html(&app, get(&storefront_uri("laptop"))).await;
    assert_eq!(status, StatusCode::OK);
    assert!(first_html.contains("<h1>Laptop</h1>"));

    #[derive(serde::Deserialize)]
    struct CachedPage {
        html: String,
    }
    let cached = cache
        .get_json::<CachedPage>(&cache_key)
        .await
        .expect("miss fills cache");
    assert!(cached.html.contains("<h1>Laptop</h1>"));

    let (status, second_html) = send_html(&app, get(&storefront_uri("laptop"))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(second_html, first_html);

    let (status, _) = send_json(&app, patch_publication(&product_id, false)).await;
    assert_eq!(status, StatusCode::OK);

    assert!(
        cache.get_json::<CachedPage>(&cache_key).await.is_none(),
        "publication update must invalidate storefront cache"
    );

    let (status, _) = send_html(&app, get(&storefront_uri("laptop"))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    test_db.drop().await;
}

#[tokio::test]
async fn create_invalidates_existing_storefront_cache_entry() {
    let Some(cache) = live_cache().await else {
        return;
    };

    let test_db = TestDb::create().await;
    let cache_key = keys::storefront_product_page("laptop");
    let _ = cache.delete(&cache_key).await;

    // Seed a stale cache entry before the product exists.
    #[derive(serde::Serialize, serde::Deserialize)]
    struct CachedPage {
        html: String,
        product_id: String,
        product_updated_at: String,
        rendered_at: String,
    }
    assert!(
        cache
            .set_json(
                &cache_key,
                &CachedPage {
                    html: "<html>stale</html>".to_string(),
                    product_id: FIRST_ID.to_string(),
                    product_updated_at: NOW.to_string(),
                    rendered_at: NOW.to_string(),
                },
                Duration::from_secs(60),
            )
            .await
    );

    let app = app_for(&test_db, &[FIRST_ID], cache.clone()).await;
    let (status, _) = send_json(&app, post_json(routes::PRODUCTS, laptop_request())).await;
    assert_eq!(status, StatusCode::CREATED);

    assert!(
        cache
            .get_json::<CachedPage>(&cache_key)
            .await
            .is_none(),
        "product create must delete storefront:product-page:{{handle}}"
    );

    test_db.drop().await;
}
