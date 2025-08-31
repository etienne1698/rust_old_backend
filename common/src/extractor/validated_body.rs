use std::fmt::Debug;

use axum::{
    extract::{rejection::FormRejection, FromRequest, Request},
    Form, Json,
};
use serde::de::DeserializeOwned;
use validator::Validate;

use crate::{error::AppError, AppResult};

#[derive(Debug, Clone, Default)]
pub struct ValidatedBody<T>(pub T);

impl<T, S> FromRequest<S> for ValidatedBody<T>
where
    T: DeserializeOwned + Validate + Debug,
    S: Send + Sync,
    Form<T>: FromRequest<S, Rejection = FormRejection>,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> AppResult<Self> {
        let Json(body) = Json::<T>::from_request(req, state).await?;
        body.validate()?;
        Ok(ValidatedBody(body))
    }
}
