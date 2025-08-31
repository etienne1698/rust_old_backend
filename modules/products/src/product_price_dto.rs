use models::products_prices::{self};
use models::sea_orm_active_enums::Type;
use sea_orm::{ActiveValue, IntoActiveModel, IntoActiveValue};
use serde::Deserialize;
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct ProductPriceDTO {
    pub id: Option<i32>,
    pub name: Option<String>,
    pub min: Option<i32>,
    pub max: Option<i32>,
    pub r#type: Option<Type>,
    pub price: Option<i32>,
}

impl IntoActiveModel<products_prices::ActiveModel> for ProductPriceDTO {
    fn into_active_model(self) -> products_prices::ActiveModel {
        products_prices::ActiveModel {
            max: self.max.into_active_value(),
            min: self.min.into_active_value(),
            name: self.name.into_active_value(),
            r#type: self.r#type.into_active_value(),
            price: self.price.into_active_value(),
            id: if let Some(id) = self.id {
                id.into_active_value()
            } else {
                ActiveValue::not_set()
            },
            ..Default::default()
        }
    }
}
