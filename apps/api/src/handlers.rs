use axum::{
    Extension, Json,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
    response::Html,
};
use rootcause::{Report, prelude::ResultExt};

use crate::app_error::{AppError, AppErrorKind};
use crate::dto::{
    CreateImportJobRequest, CreateImportJobResponse, CreateProductRequest, CreateProductResponse,
    ErrorResponse, HealthResponse, ImportJobResponse, ProductListResponse,
    ProductPublicationRequest, ProductResponse,
};
use crate::state::AppState;
use crate::storefront::{get_cached_product_page_html, invalidate_product_page};

#[utoipa::path(
    get,
    path = "/",
    tag = "meta",
    responses(
        (status = 200, description = "Welcome message", body = String)
    )
)]
pub async fn root() -> &'static str {
    "Welcome to Ahlan Commerce by Shosha"
}

#[utoipa::path(
    get,
    path = "/health",
    tag = "meta",
    responses(
        (status = 200, description = "API process is up", body = HealthResponse)
    )
)]
pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

#[utoipa::path(
    get,
    path = "/api/products",
    tag = "products",
    responses(
        (status = 200, description = "All products", body = ProductListResponse),
        (status = 503, description = "Database unavailable", body = ErrorResponse),
        (status = 500, description = "Unexpected failure", body = ErrorResponse)
    )
)]
pub async fn list_products(
    State(state): State<AppState>,
    Extension(request_id): Extension<String>,
) -> Result<Json<ProductListResponse>, AppError> {
    let products = state
        .catalog
        .list_products(&state.db)
        .await
        .map_err(|error| AppError::from_catalog(error, request_id))?;

    Ok(Json(ProductListResponse {
        products: products.into_iter().map(ProductResponse::from).collect(),
    }))
}

#[utoipa::path(
    get,
    path = "/api/products/published",
    tag = "products",
    responses(
        (status = 200, description = "Published products only", body = ProductListResponse),
        (status = 503, description = "Database unavailable", body = ErrorResponse),
        (status = 500, description = "Unexpected failure", body = ErrorResponse)
    )
)]
pub async fn list_published_products(
    State(state): State<AppState>,
    Extension(request_id): Extension<String>,
) -> Result<Json<ProductListResponse>, AppError> {
    let products = state
        .catalog
        .list_published_products(&state.db)
        .await
        .map_err(|error| AppError::from_catalog(error, request_id))?;

    Ok(Json(ProductListResponse {
        products: products.into_iter().map(ProductResponse::from).collect(),
    }))
}

#[utoipa::path(
    patch,
    path = "/api/products/{id}/publication",
    tag = "products",
    params(
        ("id" = String, Path, description = "Product id (UUIDv7)")
    ),
    request_body = ProductPublicationRequest,
    responses(
        (status = 200, description = "Updated product", body = ProductResponse),
        (status = 400, description = "Invalid id or body", body = ErrorResponse),
        (status = 404, description = "Product not found", body = ErrorResponse),
        (status = 503, description = "Database unavailable", body = ErrorResponse),
        (status = 500, description = "Unexpected failure", body = ErrorResponse)
    )
)]
pub async fn set_product_publication(
    State(state): State<AppState>,
    Extension(request_id): Extension<String>,
    Path(product_id): Path<String>,
    payload: Result<Json<ProductPublicationRequest>, JsonRejection>,
) -> Result<Json<ProductResponse>, AppError> {
    let Json(request) = payload
        .map_err(|rejection| AppError::from_json_rejection(rejection, request_id.clone()))?;

    let product = state
        .catalog
        .set_product_publication(&state.db, &product_id, request.published)
        .await
        .map_err(|error| {
            let app_error = AppError::from_catalog(error, request_id.clone());
            tracing::warn!(
                operation = "set_product_publication",
                product_id = %product_id,
                error_code = app_error.error_code(),
                "Product publication change rejected"
            );
            app_error
        })?;

    invalidate_product_page(&state.cache, &product.handle).await;

    tracing::info!(
        operation = "set_product_publication",
        product_id = %product.id,
        product_handle = %product.handle,
        published = product.published,
        "Product publication changed"
    );

    Ok(Json(ProductResponse::from(product)))
}

#[utoipa::path(
    get,
    path = "/products/{handle}",
    tag = "storefront",
    params(
        ("handle" = String, Path, description = "Product handle")
    ),
    responses(
        (status = 200, description = "HTML for a published product", body = String, content_type = "text/html"),
        (status = 404, description = "Missing or unpublished product", body = ErrorResponse),
        (status = 503, description = "Database unavailable", body = ErrorResponse),
        (status = 500, description = "Unexpected failure", body = ErrorResponse)
    )
)]
pub async fn storefront_product_page(
    State(state): State<AppState>,
    Extension(request_id): Extension<String>,
    Path(handle): Path<String>,
) -> Result<Html<String>, AppError> {
    let html = get_cached_product_page_html(
        &state.cache,
        &state.catalog,
        &state.db,
        &handle,
        &request_id,
    )
    .await?
    .ok_or_else(|| AppError::new(AppErrorKind::NotFound, request_id))?;

    Ok(Html(html))
}

#[utoipa::path(
    post,
    path = "/api/products",
    tag = "products",
    request_body = CreateProductRequest,
    responses(
        (status = 201, description = "Product created", body = CreateProductResponse),
        (status = 400, description = "Validation failed", body = ErrorResponse),
        (status = 409, description = "Handle already exists", body = ErrorResponse),
        (status = 503, description = "Database unavailable", body = ErrorResponse),
        (status = 500, description = "Unexpected failure", body = ErrorResponse)
    )
)]
pub async fn create_product(
    State(state): State<AppState>,
    Extension(request_id): Extension<String>,
    payload: Result<Json<CreateProductRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<CreateProductResponse>), AppError> {
    let Json(request) = payload
        .map_err(|rejection| AppError::from_json_rejection(rejection, request_id.clone()))?;
    let product_handle = request.handle.clone();

    let product = state
        .catalog
        .create_product(&state.db, request.into())
        .await
        .map_err(|error| {
            let app_error = AppError::from_catalog(error, request_id.clone());
            tracing::warn!(
                operation = "create_product",
                product_handle = %product_handle,
                error_code = app_error.error_code(),
                "Product creation rejected"
            );
            app_error
        })?;

    invalidate_product_page(&state.cache, &product.handle).await;

    tracing::info!(
        operation = "create_product",
        product_id = %product.id,
        product_handle = %product.handle,
        "Product created"
    );

    Ok((
        StatusCode::CREATED,
        Json(CreateProductResponse {
            product: product.into(),
        }),
    ))
}

#[utoipa::path(
    post,
    path = "/api/import-jobs",
    tag = "import",
    request_body = CreateImportJobRequest,
    responses(
        (status = 202, description = "Import job queued", body = CreateImportJobResponse),
        (status = 400, description = "input_path missing or empty", body = ErrorResponse),
        (status = 503, description = "Database unavailable", body = ErrorResponse),
        (status = 500, description = "Unexpected failure", body = ErrorResponse)
    )
)]
pub async fn create_import_job(
    State(state): State<AppState>,
    Extension(request_id): Extension<String>,
    payload: Result<Json<CreateImportJobRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<CreateImportJobResponse>), AppError> {
    let Json(request) = payload
        .map_err(|rejection| AppError::from_json_rejection(rejection, request_id.clone()))?;

    let job = state
        .import_jobs
        .enqueue(&state.db, request.input_path)
        .await
        .map_err(|error| {
            let app_error = AppError::from_catalog(error, request_id.clone());
            tracing::warn!(
                operation = "create_import_job",
                error_code = app_error.error_code(),
                "Import job enqueue rejected"
            );
            app_error
        })?;

    tracing::info!(
        operation = "create_import_job",
        job_id = %job.id,
        status = %job.status,
        "Import job queued"
    );

    Ok((
        StatusCode::ACCEPTED,
        Json(CreateImportJobResponse {
            job: ImportJobResponse::from(job),
        }),
    ))
}

pub async fn not_found(Extension(request_id): Extension<String>) -> AppError {
    AppError::new(AppErrorKind::NotFound, request_id)
}

pub fn simulate_inventory_sync() -> Result<u32, Report> {
    let stored_quantity = "ten";

    let quantity = stored_quantity
        .parse::<u32>()
        .context("Inventory sync failed: stored quantity is not a number")?;

    Ok(quantity)
}

#[utoipa::path(
    get,
    path = "/api/debug/internal-failure",
    tag = "debug",
    responses(
        (status = 500, description = "Always fails with internal_error", body = ErrorResponse)
    )
)]
pub async fn simulated_internal_failure(
    Extension(request_id): Extension<String>,
) -> Result<StatusCode, AppError> {
    simulate_inventory_sync().map_err(|cause| AppError::internal(cause, request_id))?;

    Ok(StatusCode::NO_CONTENT)
}
