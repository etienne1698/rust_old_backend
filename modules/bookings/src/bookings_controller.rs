use crate::bookings_dto::CreateBookingRequestQueryDTO;

use super::bookings_dto::DeleteBookingsResponseDTO;
use super::{
    bookings_dto::{
        CreateBookingRequestDTO, CreateBookingResponseDTO, GetBookingResponseDTO,
        UpdateBookingRequestDTO, UpdateBookingResponseDTO,
    },
    bookings_service,
};
use auth::Auth;
use axum::{
    extract::{Path, State},
    Json,
};
use common::extractor::validated_query::ValidatedQuery;
use common::{error::AppError, extractor::validated_body::ValidatedBody, AppResult, AppState};

#[utoipa::path(
    method(get),
    path = "/{id}",
    tag = common::openapi::BOOKING_TAG,
    params(("id" = u64, Path, description = "Idendifier")),
    responses(
        (status = OK, body = GetBookingResponseDTO, content_type = "application/json")
    )
)]
pub async fn get_by_id_booking(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    auth: Auth,
) -> AppResult<Json<GetBookingResponseDTO>> {
    let booking = bookings_service::get_by_id(&state.db, &state.redis, &auth, id).await?;
    match booking {
        Some(booking) => Ok(Json(GetBookingResponseDTO { data: booking })),
        None => Err(AppError::NotFound),
    }
}
#[utoipa::path(
    method(post),
    path = "/",
    tag = common::openapi::BOOKING_TAG,
    params(
        ("send" = bool, Query, description = "Send"),
        ("sms" = bool, Query, description = "Send has sms"),
        ("date" = Option<String>, Query, description = "Date"),
    ),
    request_body(content_type = "application/json", content = CreateBookingRequestDTO),
    responses(
        (status = OK, body = CreateBookingResponseDTO, content_type = "application/json")
    )
)]
pub async fn create_booking(
    State(state): State<AppState>,
    auth: Auth,
    ValidatedQuery(query): ValidatedQuery<CreateBookingRequestQueryDTO>,
    ValidatedBody(input): ValidatedBody<CreateBookingRequestDTO>,
) -> AppResult<Json<CreateBookingResponseDTO>> {
    Ok(Json(CreateBookingResponseDTO {
        data: bookings_service::create(
            &state.db,
            &state.redis,
            &auth,
            input,
            query.send,
            query.sms,
            query.date,
        )
        .await?,
    }))
}
#[utoipa::path(
    method(patch),
    path = "/{id}",
    tag = common::openapi::BOOKING_TAG,
    request_body(content_type = "application/json", content = UpdateBookingRequestDTO),
    params(("id" = u64, Path, description = "Idendifier")),
    responses(
        (status = OK, body = UpdateBookingResponseDTO, content_type = "application/json")
    )
)]
pub async fn update_booking(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    auth: Auth,
    ValidatedBody(input): ValidatedBody<UpdateBookingRequestDTO>,
) -> AppResult<Json<UpdateBookingResponseDTO>> {
    Ok(Json(UpdateBookingResponseDTO {
        data: bookings_service::update(&state.db, &state.redis, &auth, id, input).await?,
    }))
}
#[utoipa::path(
    method(delete),
    path = "/{id}",
    tag = common::openapi::BOOKING_TAG,
    params(("id" = u64, Path, description = "Idendifier")),
    responses(
        (
            status = OK,
            body = DeleteBookingsResponseDTO,
            content_type = "application/json"
        )
    )
)]
pub async fn delete_booking(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    auth: Auth,
) -> AppResult<Json<DeleteBookingsResponseDTO>> {
    Ok(Json(DeleteBookingsResponseDTO {
        data: bookings_service::delete(&state.db, &state.redis, &auth, id).await?,
    }))
}
