use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::dto::{
    CreateImportJobRequest, CreateImportJobResponse, CreateProductRequest, CreateProductResponse,
    ErrorDetails, ErrorResponse, HealthResponse, ImportJobResponse, ProductListResponse,
    ProductPublicationRequest, ProductResponse,
};
use crate::handlers;
use crate::state::AppState;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Ahlan Commerce API",
        version = "0.1.0",
        description = "REST contract for Ahlan Commerce. GraphQL lives at POST /graphql; see docs/generated/schema.graphql."
    ),
    components(schemas(
        HealthResponse,
        CreateProductRequest,
        CreateProductResponse,
        ProductPublicationRequest,
        ProductListResponse,
        ProductResponse,
        CreateImportJobRequest,
        CreateImportJobResponse,
        ImportJobResponse,
        ErrorResponse,
        ErrorDetails,
    )),
    tags(
        (name = "meta", description = "Process health and welcome"),
        (name = "products", description = "Product catalog REST endpoints"),
        (name = "storefront", description = "HTML product pages"),
        (name = "import", description = "Background import jobs"),
        (name = "debug", description = "Local debugging helpers")
    )
)]
struct ApiDoc;

pub fn openapi_spec() -> utoipa::openapi::OpenApi {
    documented_router().into_openapi()
}

pub(crate) fn documented_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(handlers::root))
        .routes(routes!(handlers::health))
        .routes(routes!(
            handlers::list_products,
            handlers::create_product
        ))
        .routes(routes!(handlers::list_published_products))
        .routes(routes!(handlers::set_product_publication))
        .routes(routes!(handlers::storefront_product_page))
        .routes(routes!(handlers::create_import_job))
        .routes(routes!(handlers::simulated_internal_failure))
}
