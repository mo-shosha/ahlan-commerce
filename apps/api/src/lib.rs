pub mod app_error;
pub mod config;
pub mod constants;
pub mod dto;
pub mod graphql;
pub mod handlers;
pub mod middleware;
pub mod openapi;
pub mod state;
pub mod storefront;

use axum::{
    Router, body::Body,
    extract::MatchedPath,
    http::{Request, Response},
    middleware::from_fn,
    routing::post,
};
use tower_http::trace::TraceLayer;
use tracing::{Span, field, info_span};
use utoipa_scalar::{Scalar, Servable};

use crate::constants::routes;
use crate::graphql::graphql_handler;
use crate::middleware::request_id_middleware;
use crate::openapi::documented_router;
use crate::state::AppState;

pub use openapi::openapi_spec;

pub fn router(state: AppState) -> Router {
    let trace_layer = TraceLayer::new_for_http()
        .make_span_with(|request: &Request<Body>| {
            let request_id = request
                .extensions()
                .get::<String>()
                .cloned()
                .unwrap_or_else(|| "missing".to_string());

            let route = request
                .extensions()
                .get::<MatchedPath>()
                .map(|path| path.as_str().to_owned())
                .unwrap_or_else(|| request.uri().path().to_owned());

            info_span!(
                "http_request",
                request_id = %request_id,
                method = %request.method(),
                route = %route,
                status = field::Empty,
                latency_ms = field::Empty,
                error_code = field::Empty,
            )
        })
        .on_response(
            |response: &Response<axum::body::Body>,
             latency: std::time::Duration,
             span: &Span| {
                let status = response.status().as_u16();
                let latency_ms = latency.as_millis() as u64;

                span.record("status", status);
                span.record("latency_ms", latency_ms);

                tracing::info!(
                    parent: span,
                    status,
                    latency_ms,
                    "HTTP request completed"
                );
            },
        );

    let (router, api) = documented_router()
        .route(routes::GRAPHQL, post(graphql_handler))
        .fallback(handlers::not_found)
        .split_for_parts();

    router
        .merge(Scalar::with_url(routes::DOCS_SCALAR, api))
        .layer(trace_layer)
        .layer(from_fn(request_id_middleware))
        .with_state(state)
}
