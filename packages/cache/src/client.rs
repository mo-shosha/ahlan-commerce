use std::time::Duration;

use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use redis::AsyncCommands;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::CacheError;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Clone)]
pub struct Cache {
    connection: Option<ConnectionManager>,
}

impl Cache {
    pub async fn connect(redis_url: &str) -> Result<Self, CacheError> {
        let client =
            redis::Client::open(redis_url).map_err(|error| CacheError::InvalidConfig(Box::new(error)))?;
        let manager_config = ConnectionManagerConfig::new()
            .set_connection_timeout(CONNECT_TIMEOUT)
            .set_number_of_retries(0);
        let connection = ConnectionManager::new_with_config(client, manager_config)
            .await
            .map_err(CacheError::from_redis)?;
        Ok(Self {
            connection: Some(connection),
        })
    }

    pub async fn connect_or_unavailable(redis_url: &str) -> Self {
        match Self::connect(redis_url).await {
            Ok(cache) => cache,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "Redis unavailable at startup; continuing without shared cache"
                );
                Self::unavailable()
            }
        }
    }

    pub fn unavailable() -> Self {
        Self { connection: None }
    }

    pub fn is_available(&self) -> bool {
        self.connection.is_some()
    }

    pub async fn get_json<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        let Some(mut connection) = self.connection.clone() else {
            tracing::warn!(
                cache_key = %key,
                "Redis unavailable fallback"
            );
            return None;
        };

        let raw: Result<Option<String>, redis::RedisError> = connection.get(key).await;
        match raw {
            Ok(Some(payload)) => match serde_json::from_str::<T>(&payload) {
                Ok(value) => {
                    tracing::info!(cache_key = %key, "cache hit");
                    Some(value)
                }
                Err(error) => {
                    tracing::warn!(
                        cache_key = %key,
                        error = %error,
                        "cache miss"
                    );
                    None
                }
            },
            Ok(None) => {
                tracing::info!(cache_key = %key, "cache miss");
                None
            }
            Err(error) => {
                tracing::warn!(
                    cache_key = %key,
                    error = %CacheError::from_redis(error),
                    "Redis unavailable fallback"
                );
                None
            }
        }
    }

    pub async fn set_json<T: Serialize + ?Sized>(
        &self,
        key: &str,
        value: &T,
        ttl: Duration,
    ) -> bool {
        let Some(mut connection) = self.connection.clone() else {
            tracing::warn!(
                cache_key = %key,
                "cache set failure"
            );
            return false;
        };

        let payload = match serde_json::to_string(value) {
            Ok(payload) => payload,
            Err(error) => {
                tracing::warn!(
                    cache_key = %key,
                    error = %error,
                    "cache set failure"
                );
                return false;
            }
        };

        let seconds = ttl.as_secs().max(1);
        let result: Result<(), redis::RedisError> = connection.set_ex(key, payload, seconds).await;
        match result {
            Ok(()) => true,
            Err(error) => {
                tracing::warn!(
                    cache_key = %key,
                    error = %CacheError::from_redis(error),
                    "cache set failure"
                );
                false
            }
        }
    }


    pub async fn delete(&self, key: &str) -> bool {
        let Some(mut connection) = self.connection.clone() else {
            tracing::warn!(
                cache_key = %key,
                "cache delete failure"
            );
            return false;
        };

        let result: Result<u64, redis::RedisError> = connection.del(key).await;
        match result {
            Ok(_) => true,
            Err(error) => {
                tracing::warn!(
                    cache_key = %key,
                    error = %CacheError::from_redis(error),
                    "cache delete failure"
                );
                false
            }
        }
    }
}
