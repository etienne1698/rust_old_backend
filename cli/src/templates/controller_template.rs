use quote::{format_ident, quote, ToTokens};
use ucfirst::ucfirst;

pub fn controller_template(entity_str: &str) -> impl ToTokens {
    let entity_str_ucfirst = ucfirst(&entity_str);
    let entity_str_ucfirst_pluarl = entity_str_ucfirst.to_string() + "s";

    let entity = format_ident!("{}", entity_str.to_string());
    let entity_plural = format_ident!("{}", entity_str.to_string() + "s");

    // DTO
    let entity_dto = format_ident!("{}_dto", entity_plural.to_string());
    let entity_service = format_ident!("{}_service", entity_plural.to_string());

    let create_dto_request = format_ident!("Create{}RequestDTO", entity_str_ucfirst.clone());
    let create_dto_response = format_ident!("Create{}ResponseDTO", entity_str_ucfirst.clone());

    let update_dto_request = format_ident!("Update{}RequestDTO", entity_str_ucfirst.clone());
    let update_dto_response = format_ident!("Update{}ResponseDTO", entity_str_ucfirst.clone());

    let get_dto_response = format_ident!("Get{}ResponseDTO", entity_str_ucfirst.clone());

    let get_all_dto_response = format_ident!("GetAll{}ResponseDTO", entity_str_ucfirst_pluarl);

    let delete_all_dto_response = format_ident!("Delete{}ResponseDTO", entity_str_ucfirst_pluarl);

    // CONTROLLERS
    let create_controller = format_ident!("create_{}", entity.to_string());
    let update_controller = format_ident!("update_{}", entity.to_string());
    let get_byid_controller = format_ident!("get_by_id_{}", entity.to_string());
    let get_all_controller = format_ident!("get_all_{}", entity_plural.to_string());
    let delete_controller = format_ident!("delete_{}", entity.to_string());

    // TAG
    let entity_openapi_tag = format_ident!("{}_TAG", entity_str.to_uppercase());

    quote! {
        use super::{
            #entity_dto::{
                #create_dto_request, #create_dto_response, #get_dto_response,
             #update_dto_request, #update_dto_response,
            },
            #entity_service,
        };
        use super::#entity_dto::{#delete_all_dto_response, #get_all_dto_response};
        use axum::{
            extract::{Path, State},
            Json,
        };

        use auth::Auth;
        use common::{
            error::AppError, extractor::validated_body::ValidatedBody, AppResult, AppState,
        };

        #[utoipa::path(
            method(get),
            path = "/",
            tag = common::openapi::#entity_openapi_tag,
            responses(
                (status = OK,  body = #get_all_dto_response, content_type = "application/json")
            )
        )]
        pub async fn #get_all_controller(
            State(state): State<AppState>,
            auth: Auth,
        ) -> AppResult<Json<#get_all_dto_response>> {
            let data = #entity_service::get_all(&state.db, &state.cache, &auth).await?;
            Ok(Json(#get_all_dto_response { data }))
        }

        #[utoipa::path(
            method(get),
            path = "/{id}",
            tag = common::openapi::#entity_openapi_tag,
            params(
                ("id" = u64, Path, description = "Idendifier")
            ),
            responses(
                (status = OK,  body = #get_dto_response, content_type = "application/json")
            )
        )]
        pub async fn #get_byid_controller(
            State(state): State<AppState>,
            Path(id): Path<i32>,
            auth: Auth,
        ) -> AppResult<Json<#get_dto_response>> {
            let #entity = #entity_service::get_by_id(&state.db, &state.cache, &auth, id).await?;
            match #entity {
                Some(#entity) => Ok(Json(#get_dto_response {
                    data: #entity,
                })),
                None => Err(AppError::NotFound),
            }
        }

        #[utoipa::path(
            method(post),
            path = "/",
            tag = common::openapi::#entity_openapi_tag,
            request_body(
                content_type = "application/json",
                content = #create_dto_request
            ),
            responses(
                (status = OK,  body = #create_dto_response, content_type = "application/json")
            )
        )]
        pub async fn #create_controller(
            State(state): State<AppState>,
            auth: Auth,
            ValidatedBody(input): ValidatedBody<#create_dto_request>,
        ) -> AppResult<Json<#create_dto_response>> {
            Ok(Json(#create_dto_response {
                data: #entity_service::create(&state.db, &state.cache, &auth, input).await?,
            }))
        }

        #[utoipa::path(
            method(patch),
            path = "/{id}",
            tag = common::openapi::#entity_openapi_tag,
            request_body(
                content_type = "application/json",
                content = #update_dto_request
            ),
            params(
                ("id" = u64, Path, description = "Idendifier")
            ),
            responses(
                (status = OK,  body = #update_dto_response, content_type = "application/json")
            )
        )]
        pub async fn #update_controller(
            State(state): State<AppState>,
            Path(id): Path<i32>,
            auth: Auth,
            ValidatedBody(input): ValidatedBody<#update_dto_request>,
        ) -> AppResult<Json<#update_dto_response>> {
            Ok(Json(#update_dto_response {
                data: #entity_service::update(&state.db, &state.cache, &auth, id, input).await?,
            }))
        }

        #[utoipa::path(
            method(delete),
            path = "/{id}",
            tag = common::openapi::#entity_openapi_tag,
            params(
                ("id" = u64, Path, description = "Idendifier")
            ),
            responses(
                (status = OK,  body = #delete_all_dto_response, content_type = "application/json")
            )
        )]
        pub async fn #delete_controller(
            State(state): State<AppState>,
            Path(id): Path<i32>,
            auth: Auth,
        ) -> AppResult<Json<#delete_all_dto_response>> {
            Ok(Json(#delete_all_dto_response {
                data: #entity_service::delete(&state.db, &state.cache, &auth, id).await?,
            }))
        }

    }
}
