use models::{
    products::{self, ActiveModel},
    products_prices,
    sea_orm_active_enums::{
        FieldAge, FieldEmail, FieldFirstname, FieldHeight, FieldLastname, FieldPhone, FieldWeight,
    },
};
use sea_orm::{DeriveIntoActiveModel, FromQueryResult};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use crate::product_price_dto::ProductPriceDTO;

#[derive(Debug, Deserialize, Validate, DeriveIntoActiveModel, ToSchema)]
pub struct ProductDTO {
    pub commercial_name: Option<String>,
    pub calendar_name: Option<String>,
    pub description: Option<String>,
    pub short_desciption: Option<String>,
    pub max_place: Option<i32>,
    pub id_appointment_address: Option<i32>,
    pub id_start_address: Option<i32>,
    pub duration: Option<i32>,
    pub reservable: Option<i8>,
    pub private: Option<i8>,
    pub infos_participants_before_payment: Option<i8>,
    pub default_price: Option<i32>,
    pub field_firstname: FieldFirstname,
    pub field_lastname: FieldLastname,
    pub field_weight: FieldWeight,
    pub field_height: FieldHeight,
    pub field_age: FieldAge,
    pub field_email: FieldEmail,
    pub field_phone: FieldPhone,
}

#[derive(Debug, Deserialize, PartialEq, Eq, Serialize, Validate, FromQueryResult, ToSchema)]
pub struct FilledProduct2 {
    pub id: i32,
    pub commercial_name: Option<String>,
    pub calendar_name: Option<String>,
    pub description: Option<String>,
    pub short_desciption: Option<String>,
    pub max_place: Option<i32>,
    pub id_appointment_address: Option<i32>,
    pub id_start_address: Option<i32>,
    pub duration: Option<i32>,
    pub reservable: Option<i8>,
    pub private: Option<i8>,
    pub infos_participants_before_payment: Option<i8>,
    pub default_price: Option<i32>,
    pub field_firstname: FieldFirstname,
    pub field_lastname: FieldLastname,
    pub field_weight: FieldWeight,
    pub field_height: FieldHeight,
    pub field_age: FieldAge,
    pub field_email: FieldEmail,
    pub field_phone: FieldPhone,

    #[sea_orm(skip)]
    pub prices: Vec<products_prices::Model>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema, PartialEq, Eq)]
pub struct FilledProduct {
    #[serde(flatten)]
    pub product: products::Model,
    pub prices: Vec<products_prices::Model>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateProductRequestDTO {
    pub product: ProductDTO,
    pub prices: Vec<ProductPriceDTO>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CreateProductResponseDTO {
    pub data: products::Model,
}
#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateProductRequestDTO {
    pub product: ProductDTO,
    pub prices: Vec<ProductPriceDTO>,
}
#[derive(Debug, Serialize, ToSchema)]
pub struct UpdateProductResponseDTO {
    pub data: products::Model,
}
#[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
pub struct GetAllProductsResponseDTO {
    pub data: Vec<products::Model>,
}
#[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
pub struct GetProductResponseDTO {
    pub data: FilledProduct,
}
#[derive(Debug, Serialize, ToSchema)]
pub struct DeleteProductsResponseDTO {
    pub data: bool,
}
