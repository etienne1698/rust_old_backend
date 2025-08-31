use models::{
    bookings::{self, ActiveModel},
    bookings_participants,
};
use sea_orm::{DeriveIntoActiveModel, FromQueryResult};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use crate::booking_participants_dto::BookingsParticipantsDTO;

#[derive(Debug, Deserialize, Serialize, ToSchema, PartialEq, Eq, Default)]
pub enum BookingStatus {
    #[default]
    INCOMPLETE,
    COMPLETE,
}

#[derive(Debug, Deserialize, Serialize, ToSchema, PartialEq, Eq, FromQueryResult)]
pub struct FilledBooking {
    pub id: i32,
    pub id_event: i32,
    pub id_workspace: Option<i32>,
    pub firstname: Option<String>,
    pub lastname: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub client_note: Option<String>,
    pub staff_note: Option<String>,
    pub uuid: Option<String>,

    #[sea_orm(skip)]
    pub status: crate::bookings_dto::BookingStatus,

    #[sea_orm(skip)]
    pub participants: Vec<bookings_participants::Model>,
}

#[derive(Debug, Deserialize, Validate, DeriveIntoActiveModel, ToSchema)]
pub struct BookingDTO {
    pub id_event: i32,
    pub firstname: Option<String>,
    pub lastname: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub client_note: Option<String>,
    pub staff_note: Option<String>,
}

#[derive(Debug, Deserialize, Validate, DeriveIntoActiveModel, ToSchema)]
pub struct BookingDTOUpdate {
    pub firstname: Option<String>,
    pub lastname: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub client_note: Option<String>,
    pub staff_note: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateBookingRequestDTO {
    pub booking: BookingDTO,
    pub participants: Vec<BookingsParticipantsDTO>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateBookingRequestQueryDTO {
    pub send: bool,
    pub sms: bool,
    pub date: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateBookingRequestDTO {
    pub booking: BookingDTOUpdate,
    pub participants: Option<Vec<BookingsParticipantsDTO>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CreateBookingResponseDTO {
    pub data: FilledBooking,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UpdateBookingResponseDTO {
    pub data: bookings::Model,
}

#[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
pub struct GetBookingResponseDTO {
    pub data: FilledBooking,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DeleteBookingsResponseDTO {
    pub data: bool,
}
