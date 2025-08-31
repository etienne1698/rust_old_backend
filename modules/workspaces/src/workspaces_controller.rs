use super::{
    workspaces_dto::{UpdateWorkspaceRequestDTO, UpdateWorkspaceResponseDTO},
    workspaces_service,
};
use axum::{
    extract::{Path, State},
    Json,
};
use auth::Auth;
use common::{
    error::AppError, extractor::validated_body::ValidatedBody, AppResult, AppState,
};

#[utoipa::path(
    method(patch),
    path = "/{id}",
    tag = common::openapi::WORKSPACE_TAG,
    request_body(content_type = "application/json", content = UpdateWorkspaceRequestDTO),
    params(("id" = u64, Path, description = "Idendifier")),
    responses(
        (status = OK, body = UpdateWorkspaceResponseDTO, content_type = "application/json")
    )
)]
pub async fn update_workspace(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    auth: Auth,
    ValidatedBody(input): ValidatedBody<UpdateWorkspaceRequestDTO>,
) -> AppResult<Json<UpdateWorkspaceResponseDTO>> {
    Ok(Json(UpdateWorkspaceResponseDTO {
        data: workspaces_service::update(&state.db, &state.redis, &auth, id, input).await?,
    }))
}

#[utoipa::path(
    method(get),
    path = "/{id}/users",
    tag = common::openapi::WORKSPACE_TAG,
    params(("id" = u64, Path, description = "Idendifier")),
    responses(
        (status = OK, body = Vec<models::user::Model>, content_type = "application/json")
    )
)]
pub async fn get_workspace_users(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    auth: Auth,
) -> AppResult<Json<Vec<models::user::Model>>> {
    Ok(Json(
        workspaces_service::get_users(&state.db, &state.redis, &auth, id).await?,
    ))
}

#[utoipa::path(
    method(get),
    path = "/{id}/pending-invitations",
    tag = common::openapi::WORKSPACE_TAG,
    params(("id" = u64, Path, description = "Idendifier")),
    responses(
        (status = OK, body = Vec<models::email_invitation::Model>, content_type = "application/json")
    )
)]
pub async fn get_workspace_pending_invitations(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    auth: Auth,
) -> AppResult<Json<Vec<models::email_invitation::Model>>> {
    Ok(Json(
        workspaces_service::get_pending_invitations(&state.db, &state.redis, &auth, id).await?,
    ))
}

#[utoipa::path(
    method(get),
    path = "/{id}",
    tag = common::openapi::WORKSPACE_TAG,
    params(("id" = u64, Path, description = "Idendifier")),
    responses(
        (status = OK, body = models::workspaces::Model, content_type = "application/json")
    )
)]
pub async fn get_workspace_by_id(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    auth: Auth,
) -> AppResult<Json<models::workspaces::Model>> {
    let workspace = workspaces_service::get_by_id(&state.db, &state.redis, &auth, id).await?;
    match workspace {
        Some(workspace) => Ok(Json(workspace)),
        None => Err(AppError::NotFound),
    }
}
