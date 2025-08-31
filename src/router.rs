use common::AppState;
use utoipa_axum::router::OpenApiRouter;

pub fn get_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .nest("/auth", auth::auth_router::get_router())
        .nest(
            "/products",
            module_products::products_router::get_router(),
        )
        .nest(
            "/bookings",
            module_bookings::bookings_router::get_router(),
        )
        .nest(
            "/events",
            module_events::events_router::get_router(),
        )
        .nest(
            "/workspaces",
            module_workspaces::workspaces_router::get_router(),
        )
        .nest(
            "/booking-process",
            module_booking_process::process_router::get_router(),
        )
        .nest(
            "/subscription",
            module_subscription::subscription_router::get_router(),
        )
}
