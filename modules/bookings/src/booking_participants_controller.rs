use axum::{
    extract::{Path, State},
    Json,
};
use auth::Auth;
use common::{extractor::validated_body::ValidatedBody, AppResult, AppState};

use crate::{
    booking_participants_dto::{
        BookingsParticipantsDTO, CreateBookingParticipantResponseDTO,
        DeleteBookingParticipantResponseDTO, UpdateBookingParticipantResponseDTO,
    },
    booking_participants_service,
};

#[utoipa::path(
    method(patch),
    path = "/{id_booking}/participants/{id}",
    tag = common::openapi::BOOKING_TAG,
    request_body(content_type = "application/json", content = BookingsParticipantsDTO),
    params(
        ("id_booking" = u64, Path, description = "Idendifier"), 
        ("id" = u64, Path, description = "Idendifier")
    ),
    responses(
        (status = OK, body = UpdateBookingParticipantResponseDTO, content_type = "application/json")
    )
)]
pub async fn update_booking_participant(
    State(state): State<AppState>,
    Path((id_booking, id)): Path<(i32, i32)>,
    auth: Auth,
    ValidatedBody(input): ValidatedBody<BookingsParticipantsDTO>,
) -> AppResult<Json<UpdateBookingParticipantResponseDTO>> {
    Ok(Json(UpdateBookingParticipantResponseDTO {
        data: booking_participants_service::update(
            &state.db,
            &state.redis,
            &auth,
            id_booking,
            id,
            input,
        )
        .await?,
    }))
}

#[utoipa::path(
    method(post),
    path = "/{id_booking}/participants",
    tag = common::openapi::BOOKING_TAG,
    request_body(content_type = "application/json", content = BookingsParticipantsDTO),
    params(
        ("id_booking" = u64, Path, description = "Idendifier"),
    ),
    responses(
        (status = OK, body = CreateBookingParticipantResponseDTO, content_type = "application/json")
    )
)]
pub async fn create_booking_participant(
    State(state): State<AppState>,
    Path(id_booking): Path<i32>,
    auth: Auth,
    ValidatedBody(input): ValidatedBody<BookingsParticipantsDTO>,
) -> AppResult<Json<CreateBookingParticipantResponseDTO>> {
    Ok(Json(CreateBookingParticipantResponseDTO {
        data: booking_participants_service::create(
            &state.db,
            &state.redis,
            &auth,
            id_booking,
            input,
        )
        .await?,
    }))
}

#[utoipa::path(
    method(delete),
    path = "/{id_booking}/participants/{id}",
    tag = common::openapi::BOOKING_TAG,
    params(
        ("id_booking" = u64, Path, description = "Idendifier"), 
        ("id" = u64, Path, description = "Idendifier")
    ),
    responses(
        (
            status = OK,
            body = DeleteBookingParticipantResponseDTO,
            content_type = "application/json"
        )
    )
)]
pub async fn delete_booking_participant(
    State(state): State<AppState>,
    Path((id_booking, id)): Path<(i32, i32)>,
    auth: Auth,
) -> AppResult<Json<DeleteBookingParticipantResponseDTO>> {
    Ok(Json(DeleteBookingParticipantResponseDTO {
        data: booking_participants_service::delete(&state.db, &state.redis, &auth, id_booking, id)
            .await?,
    }))
}
