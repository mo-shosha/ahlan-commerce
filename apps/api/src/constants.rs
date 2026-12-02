pub mod routes {
    pub const ROOT: &str = "/";
    pub const HEALTH: &str = "/health";
    pub const GRAPHQL: &str = "/graphql";
    pub const PRODUCTS: &str = "/api/products";
    pub const PUBLISHED_PRODUCTS: &str = "/api/products/published";
    pub const PRODUCT_PUBLICATION: &str = "/api/products/{id}/publication";
    pub const STOREFRONT_PRODUCT: &str = "/products/{handle}";
    pub const IMPORT_JOBS: &str = "/api/import-jobs";
    pub const SIMULATED_INTERNAL_FAILURE: &str = "/api/debug/internal-failure";
    pub const DOCS_SCALAR: &str = "/docs/scalar";
}

pub mod env_keys {
    pub const API_ADDR: &str = "AHLAN_API_ADDR";
    pub const DATABASE_URL: &str = "DATABASE_URL";
    pub const REDIS_URL: &str = "REDIS_URL";
}

pub mod defaults {
    use std::time::Duration;

    pub const API_ADDR: &str = "0.0.0.0:3000";
    pub const DATABASE_URL_EXAMPLE: &str =
        "postgres://postgres:postgres@localhost:5433/ahlan_commerce";
    pub const REDIS_URL_EXAMPLE: &str = "redis://127.0.0.1:6379";
    pub const DB_MAX_CONNECTIONS: usize = 5;
    pub const DB_ACQUIRE_TIMEOUT: Duration = Duration::from_secs(3);
}
