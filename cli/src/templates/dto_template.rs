use quote::{format_ident, quote, ToTokens};
use ucfirst::ucfirst;

pub fn dto_template(entity_str: &str) -> impl ToTokens {

    let entity_str_ucfirst =  ucfirst(&entity_str);
    let entity_str_ucfirst_pluarl = entity_str_ucfirst.to_string() + "s";
    
    let entity_plural = format_ident!("{}", entity_str.to_string() + "s");

    let create_dto_request = format_ident!("Create{}RequestDTO", entity_str_ucfirst.clone());
    let create_dto_response = format_ident!("Create{}ResponseDTO", entity_str_ucfirst.clone());

    let update_dto_request = format_ident!("Update{}RequestDTO", entity_str_ucfirst.clone());
    let update_dto_response = format_ident!("Update{}ResponseDTO", entity_str_ucfirst.clone());

    let get_dto_response= format_ident!("Get{}ResponseDTO", entity_str_ucfirst.clone());

    let get_all_dto_response= format_ident!("GetAll{}ResponseDTO", entity_str_ucfirst_pluarl);

    let delete_all_dto_response= format_ident!("Delete{}ResponseDTO", entity_str_ucfirst_pluarl);

    quote! {
        use sea_orm::DeriveIntoActiveModel;
        use serde::{Deserialize, Serialize};
        use utoipa::ToSchema;
        use validator::Validate;

        use models::{
            #entity_plural::{self, ActiveModel},
        };

        // --------------------------
        // --------- CREATE ---------
        // --------------------------

        #[derive(Debug, Deserialize, Validate, DeriveIntoActiveModel, ToSchema)]
        pub struct #create_dto_request {

        }

        #[derive(Debug, Serialize, ToSchema)]
        pub struct #create_dto_response {
            pub data: #entity_plural::Model,
        }

        // --------------------------
        // --------- UPDATE ---------
        // --------------------------

        #[derive(Debug, Deserialize, Validate, DeriveIntoActiveModel, ToSchema)]
        pub struct #update_dto_request {

        }

        #[derive(Debug, Serialize, ToSchema)]
        pub struct #update_dto_response {
            pub data: #entity_plural::Model,
        }

        // ---------------------------
        // --------- GET ALL ---------
        // ---------------------------

        #[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
        pub struct #get_all_dto_response {
            pub data: Vec<#entity_plural::Model>,
        }

        // -----------------------------
        // --------- GET BY ID ---------
        // -----------------------------



        #[derive(Debug, Deserialize, Serialize, Validate, ToSchema)]
        pub struct #get_dto_response {
            pub data: #entity_plural::Model,
        }

        // --------------------------
        // --------- DELETE ---------
        // --------------------------

        #[derive(Debug, Serialize, ToSchema)]
        pub struct #delete_all_dto_response {
            pub data: bool,
        }

    }
}
