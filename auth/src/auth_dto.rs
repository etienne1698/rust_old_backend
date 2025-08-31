use sea_orm::DeriveIntoActiveModel;
use serde::Deserialize;
use utoipa::ToSchema;
use validator::Validate;

use models::user::ActiveModel;

#[derive(Debug, Deserialize, Validate, DeriveIntoActiveModel, ToSchema)]
pub struct UpdateMeDTO {
    pub firstname: Option<String>,
    pub lastname: Option<String>,
    pub hex_color: Option<String>,
}

#[derive(Debug, Deserialize, Validate, DeriveIntoActiveModel, ToSchema)]
pub struct CreateUserDTO {
    pub firstname: Option<String>,
    pub lastname: Option<String>,

    #[validate(length(min = 1, message = "Can not be empty"))]
    pub email: String,

    #[validate(length(min = 1, message = "Can not be empty"))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate, DeriveIntoActiveModel, ToSchema)]
pub struct ForgotPasswordDTO {
    #[validate(length(min = 1, message = "Can not be empty"))]
    pub email: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct LoginRequestDTO {
    #[validate(length(min = 1, message = "Can not be empty"))]
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize, serde::Serialize, ToSchema)]
pub struct LoginResponseDataDTO {
    pub user: models::user::Model,
}

#[derive(Debug, Deserialize, serde::Serialize, ToSchema)]
pub struct LoginResponseDTO {
    pub data: LoginResponseDataDTO,
}

#[derive(Debug, Deserialize, serde::Serialize, ToSchema)]
pub struct RegisterResponseDTO {
    pub data: bool,
}

#[derive(Debug, Deserialize, serde::Serialize, ToSchema)]
pub struct MeResponseDTO {
    pub data: models::user::Model,
}

#[derive(Debug, Deserialize, serde::Serialize, ToSchema)]
pub struct LogoutResponseDTO {
    pub data: bool,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct VerifyEmailRequestQueryDTO {
    pub token: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct SendEmailInviteDTO {
    pub email: String,
}
