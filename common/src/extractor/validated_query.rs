use std::fmt::Debug;

use axum::extract::{FromRequestParts, Query};
use http::request::Parts;
use serde::de::DeserializeOwned;
use validator::Validate;

use crate::{error::AppError, AppResult};

#[derive(Debug, Clone, Default)]
pub struct ValidatedQuery<T>(pub T);

impl<T, S> FromRequestParts<S> for ValidatedQuery<T>
where
    T: DeserializeOwned + Validate + Debug,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> AppResult<Self> {
        let Query(body) = Query::<T>::from_request_parts(parts, state)
            .await?;
        body.validate()?;
        Ok(ValidatedQuery(body))
    }
}
