use std::time::Duration;

use cache::keys;
use cache::Cache;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SamplePage {
    html: String,
    product_id: String,
}

fn redis_url() -> String {
    std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string())
}

async fn live_cache() -> Option<Cache> {
    match Cache::connect(&redis_url()).await {
        Ok(cache) => Some(cache),
        Err(error) => {
            eprintln!("skipping live Redis test: {error}");
            None
        }
    }
}

#[tokio::test]
async fn unavailable_cache_misses_and_ignores_writes() {
    let cache = Cache::unavailable();
    let key = keys::storefront_product_page("offline-handle");
    let page = SamplePage {
        html: "<html></html>".to_string(),
        product_id: "018f7b2a-9f62-7d0c-8c4f-7a1f37c1d001".to_string(),
    };

    assert!(!cache.is_available());
    assert!(cache.get_json::<SamplePage>(&key).await.is_none());
    assert!(!cache.set_json(&key, &page, Duration::from_secs(30)).await);
    assert!(!cache.delete(&key).await);
}

#[tokio::test]
async fn set_get_delete_roundtrip() {
    let Some(cache) = live_cache().await else {
        return;
    };

    let key = keys::storefront_product_page("cache-roundtrip");
    let page = SamplePage {
        html: "<!doctype html><html><body>mug</body></html>".to_string(),
        product_id: "018f7b2a-9f62-7d0c-8c4f-7a1f37c1d001".to_string(),
    };

    let _ = cache.delete(&key).await;

    assert!(
        cache
            .set_json(&key, &page, Duration::from_secs(60))
            .await,
        "set should succeed against live Redis"
    );

    let hit = cache
        .get_json::<SamplePage>(&key)
        .await
        .expect("cache hit after set");
    assert_eq!(hit, page);

    assert!(cache.delete(&key).await, "delete should succeed");
    assert!(
        cache.get_json::<SamplePage>(&key).await.is_none(),
        "key should miss after delete"
    );
}

#[tokio::test]
async fn invalid_json_is_treated_as_miss() {
    let Some(cache) = live_cache().await else {
        return;
    };

    let key = keys::storefront_product_page("cache-bad-json");
    let client = redis::Client::open(redis_url()).expect("valid redis url");
    let mut con = client
        .get_connection_manager()
        .await
        .expect("redis connection");
    let _: () = redis::cmd("SET")
        .arg(&key)
        .arg("not-json")
        .arg("EX")
        .arg(60u64)
        .query_async(&mut con)
        .await
        .expect("raw set");

    assert!(
        cache.get_json::<SamplePage>(&key).await.is_none(),
        "invalid JSON must surface as a miss"
    );
    let _ = cache.delete(&key).await;
}

#[tokio::test]
async fn connect_or_unavailable_survives_bad_url() {
    // Invalid scheme fails at Client::open without waiting on TCP.
    let cache = Cache::connect_or_unavailable("not-a-redis-url").await;
    assert!(!cache.is_available());
    assert!(
        cache
            .get_json::<SamplePage>(keys::storefront_product_page("any").as_str())
            .await
            .is_none()
    );
}

#[tokio::test]
async fn connect_or_unavailable_survives_refused_port() {
    // Closed local port: short connect timeout in Cache::connect must not hang the process.
    let cache = Cache::connect_or_unavailable("redis://127.0.0.1:1").await;
    assert!(!cache.is_available());
}
