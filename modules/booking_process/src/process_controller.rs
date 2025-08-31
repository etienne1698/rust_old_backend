use axum::{
    extract::{Path, Query, State},
    Json,
};
use common::{
    error::AppError,
    extractor::{validated_body::ValidatedBody, validated_query::ValidatedQuery},
    AppResult, AppState,
};
use module_bookings::bookings_dto::{CreateBookingRequestDTO, CreateBookingResponseDTO};

use crate::{
    process_dto::{
        GetBookingByUUIDResponseDTO, GetBookingByUUIDResponseDataDTO,
        GetEventsByProductUUIDRequestDTO, GetEventsByProductUUIDResponseDTO,
        GetProductByUUIDResponseDTO,
    },
    process_service,
};

#[utoipa::path(
    method(get),
    path = "/product/{uuid}",
    tag = common::openapi::BOOKING_PROCESS_TAG,
    params(
        ("uuid" = String, Path, description = "Product Idendifier"),
    ),
    responses(
        (status = OK, body = GetProductByUUIDResponseDTO, content_type = "application/json")
    )
)]
pub async fn get_product_by_uuid(
    State(state): State<AppState>,
    Path(uuid): Path<String>,
) -> AppResult<Json<GetProductByUUIDResponseDTO>> {
    let data = process_service::get_product_by_uuid(&state.db, &uuid).await?;
    match data {
        Some(data) => Ok(Json(GetProductByUUIDResponseDTO { data })),
        None => Err(AppError::NotFound),
    }
}

#[utoipa::path(
    method(get),
    path = "/booking/{uuid}",
    tag = common::openapi::BOOKING_PROCESS_TAG,
    params(
        ("uuid" = String, Path, description = "Product Idendifier"),
    ),
    responses(
        (status = OK, body = GetBookingByUUIDResponseDTO, content_type = "application/json")
    )
)]
pub async fn get_booking_by_uuid(
    State(state): State<AppState>,
    Path(uuid): Path<String>,
) -> AppResult<Json<GetBookingByUUIDResponseDTO>> {
    let data = process_service::get_booking_by_uuid(&state.db, &uuid).await?;
    Ok(Json(GetBookingByUUIDResponseDTO {
        data: GetBookingByUUIDResponseDataDTO {
            booking: data.0,
            event: data.1,
        },
    }))
}

#[utoipa::path(
    method(get),
    path = "/product/{uuid}/events",
    tag = common::openapi::BOOKING_PROCESS_TAG,
    params(
        ("uuid" = String, Path, description = "Product Idendifier"),
        ("start_start" = String, Query, description = "Filter Start"), 
        ("start_end" = String, Query, description = "Filter End")
    ),
    responses(
        (status = OK, body = GetEventsByProductUUIDResponseDTO, content_type = "application/json")
    )
)]
pub async fn get_all_events_by_product_uuid(
    State(state): State<AppState>,
    Path(uuid): Path<String>,
    ValidatedQuery(filters): ValidatedQuery<GetEventsByProductUUIDRequestDTO>,
) -> AppResult<Json<GetEventsByProductUUIDResponseDTO>> {
    let data = process_service::get_events_by_product_uuid(&state.db, &uuid, filters).await?;
    Ok(Json(GetEventsByProductUUIDResponseDTO { data }))
}

#[utoipa::path(
    method(post),
    path = "/booking",
    tag = common::openapi::BOOKING_PROCESS_TAG,
    request_body(content_type = "application/json", content = CreateBookingRequestDTO),
    params(
        ("date" = Option<String>, Query, description = "Date"),
    ),
    responses(
        (status = OK, body = CreateBookingResponseDTO, content_type = "application/json")
    )
)]
pub async fn create_booking_from_process(
    State(state): State<AppState>,
    Query(date): Query<Option<String>>,
    ValidatedBody(input): ValidatedBody<CreateBookingRequestDTO>,
) -> AppResult<Json<CreateBookingResponseDTO>> {
    Ok(Json(CreateBookingResponseDTO {
        data: process_service::create_bookings(&state.db, input, date).await?,
    }))
}
