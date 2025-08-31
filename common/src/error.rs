use axum::{
    extract::rejection::{JsonRejection, QueryRejection},
    http::StatusCode,
    response::IntoResponse,
};
use sea_orm::DbErr;
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    DatabaseError(#[from] sea_orm::DbErr),

    #[error("Database error: {0}")]
    DatabaseTransactionError(#[from] sea_orm::TransactionError<DbErr>),

    #[error("Not found")]
    NotFound,

    #[error("Validation error: {0}")]
    ValidationError(#[from] validator::ValidationErrors),

    #[error("Json error: {0}")]
    JsonError(#[from] JsonRejection),

    #[error("query error: {0}")]
    QueryError(#[from] QueryRejection),

    #[error("Undefined error")]
    UndefinedError,

    #[error("Unauthorized error")]
    Unauthorized,

    #[error("Password error")]
    PasswordError,

    #[error("stripe error: {0}")]
    StripeError(#[from] stripe::StripeError),

}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        match self {
            AppError::DatabaseError(err) => {
                println!("{err}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    axum::Json(json!({ "error": "Internal server error" })),
                )
                    .into_response()
            }
            AppError::DatabaseTransactionError(err) => {
                println!("{err}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    axum::Json(json!({ "error": "Internal server error" })),
                )
                    .into_response()
            }
            AppError::StripeError(err) => {
                println!("{err}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    axum::Json(json!({ "error": "Internal server error" })),
                )
                    .into_response()
            }
            AppError::NotFound => (
                StatusCode::NOT_FOUND,
                axum::Json(json!({ "error": "Not found" })),
            )
                .into_response(),
            AppError::UndefinedError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                axum::Json(json!({ "error": "Internal server error" })),
            )
                .into_response(),
            AppError::ValidationError(err) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                axum::Json(json!({ "errors": err.errors() })),
            )
                .into_response(),
            AppError::JsonError(err) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                axum::Json(json!({ "errors": err.to_string() })),
            )
                .into_response(),
            AppError::QueryError(err) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                axum::Json(json!({ "errors": err.to_string() })),
            )
                .into_response(),
            AppError::PasswordError => (
                StatusCode::UNAUTHORIZED,
                axum::Json(json!({ "error": "password error" })),
            )
                .into_response(),
            AppError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                axum::Json(json!({ "error": "Unauthorized" })),
            )
                .into_response(),
        }
    }
}
