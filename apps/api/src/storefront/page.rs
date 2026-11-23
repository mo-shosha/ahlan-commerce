use std::time::Duration;

use cache::keys;
use cache::Cache;
use catalog::ProductCatalog;
use chrono::Utc;
use db::Pool;
use serde::{Deserialize, Serialize};

use super::context::{build_product_page_context, ProductPageContext};
use super::render::render_product_page;
use crate::app_error::AppError;

pub const PRODUCT_PAGE_TTL: Duration = Duration::from_secs(300);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachedProductPage {
    pub html: String,
    pub product_id: String,
    pub product_updated_at: String,
    pub rendered_at: String,
}

pub async fn get_cached_product_page_html(
    cache: &Cache,
    catalog: &ProductCatalog,
    db: &Pool,
    handle: &str,
    request_id: &str,
) -> Result<Option<String>, AppError> {
    let cache_key = keys::storefront_product_page(handle);

    if let Some(cached) = cache.get_json::<CachedProductPage>(&cache_key).await {
        return Ok(Some(cached.html));
    }

    let Some(context) = build_product_page_context(catalog, db, handle, request_id).await? else {
        return Ok(None);
    };

    let html = render_product_page(&context);
    let value = CachedProductPage::from_context_and_html(&context, &html);
    let _ = cache.set_json(&cache_key, &value, PRODUCT_PAGE_TTL).await;

    Ok(Some(html))
}

pub async fn invalidate_product_page(cache: &Cache, handle: &str) {
    let cache_key = keys::storefront_product_page(handle);
    let _ = cache.delete(&cache_key).await;
}

impl CachedProductPage {
    fn from_context_and_html(context: &ProductPageContext, html: &str) -> Self {
        Self {
            html: html.to_string(),
            product_id: context.product_id.clone(),
            product_updated_at: context.product_updated_at.to_rfc3339_opts(
                chrono::SecondsFormat::Secs,
                true,
            ),
            rendered_at: Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        }
    }
}
