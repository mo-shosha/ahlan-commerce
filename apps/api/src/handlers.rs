use axum::{
    Json,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
    response::Html,
    Extension,
};
use rootcause::{Report, prelude::ResultExt};

use crate::dto::{
    CreateImportJobRequest, CreateImportJobResponse, CreateProductRequest, CreateProductResponse,
    HealthResponse, ImportJobResponse, ProductListResponse, ProductPublicationRequest,
    ProductResponse,
};
use crate::state::AppState;
use crate::storefront::{get_cached_product_page_html, invalidate_product_page};
use crate::app_error::{AppError, AppErrorKind};

pub async fn root() -> &'static str {
    "Welcome to Ahlan Commerce by Shosha"
}

pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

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

    Ok((StatusCode::CREATED, Json(CreateProductResponse { product: product.into() })))
}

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

pub async fn simulated_internal_failure(Extension(request_id): Extension<String>,) -> Result<StatusCode, AppError> {
    simulate_inventory_sync()
        .map_err(|cause| AppError::internal(cause, request_id))?;

    Ok(StatusCode::NO_CONTENT)
}


