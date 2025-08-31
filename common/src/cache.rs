
use redis::{
    aio::ConnectionManager, AsyncCommands, RedisError, SetExpiry, SetOptions, ToRedisArgs,
};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::json;

pub async fn get<T>(conn: &ConnectionManager, key: &str) -> Option<T>
where
    T: DeserializeOwned,
{
    let cached_data_str: Result<String, RedisError> = conn.clone().get(key).await;
    match cached_data_str {
        Ok(cached_data_str) => {
            let data = serde_json::from_str::<T>(&cached_data_str);
            match data {
                Ok(data) => Some(data),
                _ => None,
            }
        }
        _ => None,
    }
}

pub async fn set<T>(conn: &ConnectionManager, key: &str, value: &T)
where
    T: Serialize,
{
    set_with_expiry(conn, key, value, 60_000).await
}

pub async fn set_with_expiry<T, K>(conn: &ConnectionManager, key: K, value: &T, milliseconds: u64)
where
    T: Serialize,
    K: ToRedisArgs + Sync + Send,
{
    let mut conn = conn.clone();
    let options = SetOptions::default().with_expiration(SetExpiry::PX(milliseconds));
    let _: Result<String, RedisError> = conn
        .set_options(key, &json!(value).to_string(), options)
        .await;
}

pub async fn del(conn: &ConnectionManager, key: &str) {
    let mut conn = conn.clone();
    let _: Result<String, RedisError> = conn.del(key).await;
}
