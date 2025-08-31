use common::AppState;
use utoipa_axum::{router::OpenApiRouter, routes};

pub fn get_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(super::bookings_controller::get_by_id_booking))
        .routes(routes!(super::bookings_controller::create_booking))
        .routes(routes!(super::bookings_controller::update_booking))
        .routes(routes!(super::bookings_controller::delete_booking))
        .routes(routes!(
            super::booking_participants_controller::update_booking_participant
        ))
        .routes(routes!(
            super::booking_participants_controller::create_booking_participant
        ))
        .routes(routes!(
            super::booking_participants_controller::delete_booking_participant
        ))
}
