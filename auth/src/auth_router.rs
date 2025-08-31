use utoipa_axum::{router::OpenApiRouter, routes};

use common::AppState;

pub fn get_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(super::auth_controller::login))
        .routes(routes!(super::auth_controller::register))
        .routes(routes!(super::auth_controller::me))
        .routes(routes!(super::auth_controller::logout))
        .routes(routes!(super::auth_controller::verify_email))
        .routes(routes!(super::auth_controller::reset_password))
        .routes(routes!(super::auth_controller::forgot_password))
        .routes(routes!(super::auth_controller::update_me))
        .routes(routes!(super::auth_controller::send_email_invite))
        .routes(routes!(super::auth_controller::accept_invite_by_email))
}
