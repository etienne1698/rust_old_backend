use utoipa::OpenApi;

pub const AUTH_TAG: &str = "Auth";
pub const PRODUCT_TAG: &str = "Products";
pub const EVENT_TAG: &str = "Events";
pub const BOOKING_TAG: &str = "Bookings";
pub const WORKSPACE_TAG: &str = "Workspaces";
pub const BOOKING_PROCESS_TAG: &str = "Booking Process";
pub const SUBSCRIPTION_TAG: &str = "Subscription";

#[derive(OpenApi)]
#[openapi(
    info(title = "GreenPlanner API", description = "GreenPlanner API documentation"),
    tags(
        (name = AUTH_TAG, description = "Auth API endpoints"),
        (name = PRODUCT_TAG, description = "Products API endpoints"),
        (name = EVENT_TAG, description = "Events API endpoints"),
        (name = BOOKING_TAG, description = "Bookings API endpoints"),
        (name = WORKSPACE_TAG, description = "Workspaces API endpoints"),
    )
)]
pub struct ApiDoc;
