use chrono::NaiveDateTime;
use models::{
    events::{self, ActiveModel},
    sea_orm_active_enums::RecurrenceFreq,
    user,
};
use module_bookings::bookings_dto::FilledBooking;
use module_products::products_dto::FilledProduct2;
use sea_orm::{DeriveIntoActiveModel, FromQueryResult};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, ToSchema, PartialEq, Eq, FromQueryResult)]
pub struct FilledEvent {
    pub id: i32,

    #[sea_orm(skip)]
    pub users: Vec<user::Model>,
    #[sea_orm(skip)]
    pub bookings: Vec<FilledBooking>,
    #[sea_orm(skip)]
    pub product: Option<FilledProduct2>,

    pub id_workspace: Option<i32>,
    pub id_product: i32,
    pub commercial_name: Option<String>,
    pub calendar_name: Option<String>,
    pub desciption: Option<String>,
    pub short_desciption: Option<String>,
    pub max_place: Option<i32>,
    pub id_appointment_address: Option<i32>,
    pub id_start_address: Option<i32>,
    pub dtstamp: Option<NaiveDateTime>,
    pub dtstart: Option<NaiveDateTime>,
    pub dtend: Option<NaiveDateTime>,
    pub recurrence_freq: Option<RecurrenceFreq>,
    pub recurrence_interval: Option<i32>,
    pub recurrence_count: Option<i32>,
    pub recurrence_until: Option<NaiveDateTime>,
    pub recurrence_byday: Option<String>,
    pub recurrence_bymonthday: Option<String>,
    pub id_recurring_parent: Option<i32>,
    pub private: Option<i8>,
    pub infos_participants_before_payment: Option<i8>,
}

// ================================================
// ================================================
// ================================================

#[derive(Debug, Deserialize, Validate, DeriveIntoActiveModel, ToSchema)]
pub struct CreateEventRequestDTO {
    pub id_product: i32,
    pub commercial_name: Option<String>,
    pub calendar_name: Option<String>,
    pub desciption: Option<String>,
    pub short_desciption: Option<String>,
    pub max_place: Option<i32>,
    pub id_appointment_address: Option<i32>,
    pub id_start_address: Option<i32>,
    pub dtstart: NaiveDateTime,
    pub dtend: Option<NaiveDateTime>,
    pub recurrence_freq: Option<RecurrenceFreq>,
    pub recurrence_interval: Option<i32>,
    pub recurrence_count: Option<i32>,
    pub recurrence_until: Option<NaiveDateTime>,
    pub recurrence_byday: Option<String>,
    pub recurrence_bymonthday: Option<String>,
    pub private: Option<i8>,
    pub infos_participants_before_payment: Option<i8>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CreateEventResponseDTO {
    pub data: events::Model,
}
#[derive(Debug, Deserialize, Validate, DeriveIntoActiveModel, ToSchema)]
pub struct UpdateEventRequestDTO {}
#[derive(Debug, Serialize, ToSchema)]
pub struct UpdateEventResponseDTO {
    pub data: events::Model,
}

#[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
pub struct GetAllEventsRequestDTO {
    #[validate(length(min = 1, message = "Can not be empty"))]
    pub start_start: String,
    #[validate(length(min = 1, message = "Can not be empty"))]
    pub start_end: String,

    pub id_product: Option<i32>,
}

#[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
pub struct GetEventResponseDTO {
    pub data: FilledEvent,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DeleteEventsResponseDTO {
    pub data: bool,
}

#[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
pub struct GetAllEventsResponseDTO {
    pub data: Vec<FilledEvent>,
}
