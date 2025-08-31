use common::AppState;
use utoipa_axum::{router::OpenApiRouter, routes};

pub fn get_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(
        super::subscription_controller::create_checkout_session
    ))
}
