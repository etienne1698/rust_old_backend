use models::events_users;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct AddUserToEventResponseDTO {
    pub data: events_users::Model,
}
