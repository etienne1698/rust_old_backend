use models::workspaces::{self, ActiveModel};
use sea_orm::DeriveIntoActiveModel;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Deserialize, Validate, ToSchema, DeriveIntoActiveModel)]
pub struct UpdateWorkspaceRequestDTO {
    name: String,
    pub company_commercial_name: Option<String>,
    pub company_phone: Option<String>,
    pub company_email: Option<String>,
    pub company_website: Option<String>,
    pub company_legal_name: Option<String>,
    pub company_siren: Option<String>,
    pub company_address: Option<String>,
    pub company_zipcode: Option<String>,
    pub company_city: Option<String>,
}

#[derive(Debug, Validate, ToSchema, Serialize)]
pub struct UpdateWorkspaceResponseDTO {
    pub data: workspaces::Model,
}
