use common::AppState;
use utoipa_axum::{router::OpenApiRouter, routes};

pub fn get_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(super::workspaces_controller::update_workspace))
        .routes(routes!(super::workspaces_controller::get_workspace_by_id))
        .routes(routes!(super::workspaces_controller::get_workspace_users))
        .routes(routes!(
            super::workspaces_controller::get_workspace_pending_invitations
        ))
}
