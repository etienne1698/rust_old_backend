use auth::Auth;
use axum::{
    extract::{Path, State},
    Json,
};
use common::{AppResult, AppState};

use crate::event_users::event_users_dto::AddUserToEventResponseDTO;

#[utoipa::path(
    method(post),
    path = "/{id_event}/users/{id_user}",
    params(
        ("id_event" = u64, Path, description = "Event Idendifier"),
        ("id_user" = u64, Path, description = "User Idendifier")
    ),
    tag = common::openapi::EVENT_TAG,
    responses(
        (status = OK, body = AddUserToEventResponseDTO, content_type = "application/json")
    )
)]
pub async fn add_user_to_event_event(
    State(state): State<AppState>,
    auth: Auth,
    Path((id_event, id_user)): Path<(i32, i32)>,
) -> AppResult<Json<AddUserToEventResponseDTO>> {
    Ok(Json(AddUserToEventResponseDTO {
        data: super::event_users_service::add_user_to_event(
            &state.db,
            &state.redis,
            auth,
            id_event,
            id_user,
        )
        .await?,
    }))
}
