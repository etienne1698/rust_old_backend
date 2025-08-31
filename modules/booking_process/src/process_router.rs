use common::AppState;
use utoipa_axum::{router::OpenApiRouter, routes};

pub fn get_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            super::process_controller::get_all_events_by_product_uuid
        ))
        .routes(routes!(super::process_controller::get_product_by_uuid))
        .routes(routes!(super::process_controller::get_booking_by_uuid))
        .routes(routes!(
            super::process_controller::create_booking_from_process
        ))
}
