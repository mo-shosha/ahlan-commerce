use std::error::Error as StdError;

type BoxError = Box<dyn StdError + Send + Sync>;

#[derive(Debug, thiserror::Error)]
pub enum CacheError {
    #[error("redis configuration is invalid")]
    InvalidConfig(#[source] BoxError),

    #[error("redis is unavailable")]
    Unavailable(#[source] BoxError),
}

impl CacheError {
    pub(crate) fn from_redis(error: redis::RedisError) -> Self {
        Self::Unavailable(Box::new(error))
    }
}
