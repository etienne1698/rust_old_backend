use models::{events, products};
use module_bookings::bookings_dto::FilledBooking;
use module_events::events_dto::FilledEvent;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
pub struct GetEventsByProductUUIDRequestDTO {
    #[validate(length(min = 1, message = "Can not be empty"))]
    pub start_start: String,
    #[validate(length(min = 1, message = "Can not be empty"))]
    pub start_end: String,
}

#[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
pub struct GetEventsByProductUUIDResponseDTO {
    pub data: Vec<FilledEvent>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct GetProductByUUIDResponseDTO {
    pub data: products::Model,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct GetBookingByUUIDResponseDataDTO {
    pub booking: FilledBooking,
    pub event: events::Model,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct GetBookingByUUIDResponseDTO {
    pub data: GetBookingByUUIDResponseDataDTO,
}
