use catalog::{ImportJob, NewProduct, Product};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: &'static str,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateProductRequest {
    pub title: String,
    pub handle: String,
    pub description: Option<String>,
    pub price_cents: u32,
    pub inventory_quantity: u32,
    pub published: bool,
}

impl From<CreateProductRequest> for NewProduct {
    fn from(request: CreateProductRequest) -> Self {
        Self {
            title: request.title,
            handle: request.handle,
            description: request.description,
            price_cents: request.price_cents,
            inventory_quantity: request.inventory_quantity,
            published: request.published,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProductPublicationRequest {
    pub published: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CreateProductResponse {
    pub product: ProductResponse,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductListResponse {
    pub products: Vec<ProductResponse>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProductResponse {
    pub id: Uuid,
    pub title: String,
    pub handle: String,
    pub description: Option<String>,
    pub price_cents: u32,
    pub inventory_quantity: u32,
    pub published: bool,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Product> for ProductResponse {
    fn from(product: Product) -> Self {
        Self {
            id: product.id.as_uuid(),
            title: product.title,
            handle: product.handle,
            description: product.description,
            price_cents: product.price_cents,
            inventory_quantity: product.inventory_quantity,
            published: product.published,
            published_at: product.published_at,
            created_at: product.created_at,
            updated_at: product.updated_at,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateImportJobRequest {
    pub input_path: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CreateImportJobResponse {
    pub job: ImportJobResponse,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ImportJobResponse {
    pub id: Uuid,
    pub status: String,
}

impl From<ImportJob> for ImportJobResponse {
    fn from(job: ImportJob) -> Self {
        Self {
            id: job.id.as_uuid(),
            status: job.status,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorResponse {
    pub error: ErrorDetails,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorDetails {
    pub code: &'static str,
    pub message: String,
    pub request_id: String,
}
