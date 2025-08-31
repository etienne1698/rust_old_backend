use models::bookings_participants;
use sea_orm::{ActiveValue, IntoActiveModel, IntoActiveValue};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct BookingsParticipantsDTO {
    pub id: Option<i32>,
    pub email: Option<String>,
    pub firstname: Option<String>,
    pub lastname: Option<String>,
    pub age: Option<i32>,
    pub weight: Option<i32>,
    pub height: Option<i32>,
    pub phone: Option<String>,
}

impl IntoActiveModel<bookings_participants::ActiveModel> for BookingsParticipantsDTO {
    fn into_active_model(self) -> bookings_participants::ActiveModel {
        bookings_participants::ActiveModel {
            id: if let Some(id) = self.id {
                id.into_active_value()
            } else {
                ActiveValue::not_set()
            },
            email: self.email.into_active_value(),
            firstname: self.firstname.into_active_value(),
            lastname: self.lastname.into_active_value(),
            age: self.age.into_active_value(),
            weight: self.weight.into_active_value(),
            height: self.height.into_active_value(),
            phone: self.phone.into_active_value(),
            ..Default::default()
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UpdateBookingParticipantResponseDTO {
    pub data: bookings_participants::Model,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CreateBookingParticipantResponseDTO {
    pub data: bookings_participants::Model,
}


#[derive(Debug, Serialize, ToSchema)]
pub struct DeleteBookingParticipantResponseDTO {
    pub data: bool,
}
