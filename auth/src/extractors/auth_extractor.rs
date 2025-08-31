use axum::extract::{FromRef, FromRequestParts};
use axum_extra::extract::cookie::Key;
use common::{error::AppError, AppResult, AppState};
use http::request::Parts;

use crate::auth_session::{Auth, AuthSession};

impl<S> FromRequestParts<S> for Auth
where
    AppState: FromRef<S>,
    Key: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> AppResult<Self> {
        let session = AuthSession::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::Unauthorized)?;

        match session.user {
            Some(auth) => Ok(auth),
            None => Err(AppError::Unauthorized),
        }
    }
}
