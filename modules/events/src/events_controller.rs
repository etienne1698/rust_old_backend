use crate::events_dto::GetAllEventsRequestDTO;

use super::events_dto::{DeleteEventsResponseDTO, GetAllEventsResponseDTO};
use super::{
    events_dto::{
        CreateEventRequestDTO, CreateEventResponseDTO, GetEventResponseDTO, UpdateEventRequestDTO,
        UpdateEventResponseDTO,
    },
    events_service,
};
use axum::{
    extract::{Path, State},
    Json,
};
use auth::Auth;
use common::extractor::validated_query::ValidatedQuery;
use common::{
    error::AppError, extractor::validated_body::ValidatedBody, AppResult, AppState,
};

#[utoipa::path(
    method(get),
    path = "/",
    tag = common::openapi::EVENT_TAG,
    params(
        ("start_start" = String, Query, description = "Filter Start"), 
        ("start_end" = String, Query, description = "Filter End")
    ),
    responses(
        (status = OK, body = GetAllEventsResponseDTO, content_type = "application/json")
    )
)]
pub async fn get_all_events(
    State(state): State<AppState>,
    auth: Auth,
    ValidatedQuery(filters): ValidatedQuery<GetAllEventsRequestDTO>,
) -> AppResult<Json<GetAllEventsResponseDTO>> {
    let data = events_service::get_all(&state.db, &state.redis, &auth, filters).await?;
    Ok(Json(GetAllEventsResponseDTO { data }))
}
#[utoipa::path(
    method(get),
    path = "/{id}",
    tag = common::openapi::EVENT_TAG,
    params(("id" = u64, Path, description = "Idendifier")),
    responses(
        (status = OK, body = GetEventResponseDTO, content_type = "application/json")
    )
)]
pub async fn get_by_id_event(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    auth: Auth,
) -> AppResult<Json<GetEventResponseDTO>> {
    let event = events_service::get_by_id(&state.db, &state.redis, &auth, id).await?;
    match event {
        Some(event) => Ok(Json(GetEventResponseDTO { data: event })),
        None => Err(AppError::NotFound),
    }
}
#[utoipa::path(
    method(post),
    path = "/",
    tag = common::openapi::EVENT_TAG,
    request_body(content_type = "application/json", content = CreateEventRequestDTO),
    responses(
        (status = OK, body = CreateEventResponseDTO, content_type = "application/json")
    )
)]
pub async fn create_event(
    State(state): State<AppState>,
    auth: Auth,
    ValidatedBody(input): ValidatedBody<CreateEventRequestDTO>,
) -> AppResult<Json<CreateEventResponseDTO>> {
    Ok(Json(CreateEventResponseDTO {
        data: events_service::create(&state.db, &state.redis, &auth, input).await?,
    }))
}
#[utoipa::path(
    method(patch),
    path = "/{id}",
    tag = common::openapi::EVENT_TAG,
    request_body(content_type = "application/json", content = UpdateEventRequestDTO),
    params(("id" = u64, Path, description = "Idendifier")),
    responses(
        (status = OK, body = UpdateEventResponseDTO, content_type = "application/json")
    )
)]
pub async fn update_event(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    auth: Auth,
    ValidatedBody(input): ValidatedBody<UpdateEventRequestDTO>,
) -> AppResult<Json<UpdateEventResponseDTO>> {
    Ok(Json(UpdateEventResponseDTO {
        data: events_service::update(&state.db, &state.redis, &auth, id, input).await?,
    }))
}
#[utoipa::path(
    method(delete),
    path = "/{id}",
    tag = common::openapi::EVENT_TAG,
    params(("id" = u64, Path, description = "Idendifier")),
    responses(
        (status = OK, body = DeleteEventsResponseDTO, content_type = "application/json")
    )
)]
pub async fn delete_event(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    auth: Auth,
) -> AppResult<Json<DeleteEventsResponseDTO>> {
    Ok(Json(DeleteEventsResponseDTO {
        data: events_service::delete(&state.db, &state.redis, &auth, id).await?,
    }))
}
