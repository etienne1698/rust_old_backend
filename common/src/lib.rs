use axum::extract::FromRef;
use axum_extra::extract::cookie::Key;
use sea_orm::DatabaseConnection;

pub mod cache;
pub mod error;
pub mod extractor;
pub mod helpers;
pub mod openapi;
pub mod email;
pub mod sms;
pub mod env;

pub type AppResult<T> = Result<T, error::AppError>;

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub redis: redis::aio::ConnectionManager,
    pub key: Key,
}

// this impl tells `PrivateCookieJar` how to access the key from our state
impl FromRef<AppState> for Key {
    fn from_ref(state: &AppState) -> Self {
        state.key.clone()
    }
}
