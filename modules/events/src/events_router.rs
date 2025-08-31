use common::AppState;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::event_users::event_users_controller;

pub fn get_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(super::events_controller::get_all_events))
        .routes(routes!(super::events_controller::get_by_id_event))
        .routes(routes!(super::events_controller::create_event))
        .routes(routes!(super::events_controller::update_event))
        .routes(routes!(super::events_controller::delete_event))
        .routes(routes!(event_users_controller::add_user_to_event_event))
}
