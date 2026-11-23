use catalog::{Product, ProductCatalog};
use db::Pool;

use crate::app_error::AppError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProductPageContext {
    pub product_id: String,
    pub title: String,
    pub handle: String,
    pub price_cents: u32,
    pub inventory_quantity: u32,
    pub product_updated_at: chrono::DateTime<chrono::Utc>,
}

impl ProductPageContext {
    pub fn from_product(product: Product) -> Self {
        Self {
            product_id: product.id.to_string(),
            title: product.title,
            handle: product.handle,
            price_cents: product.price_cents,
            inventory_quantity: product.inventory_quantity,
            product_updated_at: product.updated_at,
        }
    }
}

pub async fn build_product_page_context(
    catalog: &ProductCatalog,
    db: &Pool,
    handle: &str,
    request_id: &str,
) -> Result<Option<ProductPageContext>, AppError> {
    let product = catalog
        .get_published_product_by_handle(db, handle)
        .await
        .map_err(|error| AppError::from_catalog(error, request_id.to_string()))?;

    Ok(product.map(ProductPageContext::from_product))
}
