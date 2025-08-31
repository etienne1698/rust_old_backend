use super::{
    products_dto::{
        CreateProductRequestDTO, CreateProductResponseDTO, GetProductResponseDTO,
        UpdateProductRequestDTO, UpdateProductResponseDTO,
    },
    products_service,
};
use super::products_dto::{DeleteProductsResponseDTO, GetAllProductsResponseDTO};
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
    tag = common::openapi::PRODUCT_TAG,
    responses(
        (
            status = OK,
            body = GetAllProductsResponseDTO,
            content_type = "application/json"
        )
    )
)]
pub async fn get_all_products(
    State(state): State<AppState>,
    auth: Auth,
) -> AppResult<Json<GetAllProductsResponseDTO>> {
    let data = products_service::get_all(&state.db, &state.redis, &auth).await?;
    Ok(Json(GetAllProductsResponseDTO { data }))
}
#[utoipa::path(
    method(get),
    path = "/{id}",
    tag = common::openapi::PRODUCT_TAG,
    params(("id" = u64, Path, description = "Idendifier")),
    responses(
        (status = OK, body = GetProductResponseDTO, content_type = "application/json")
    )
)]
pub async fn get_by_id_product(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    auth: Auth,
) -> AppResult<Json<GetProductResponseDTO>> {
    let product = products_service::get_by_id(&state.db, &state.redis, &auth, id).await?;
    match product {
        Some(product) => {
            Ok(
                Json(GetProductResponseDTO {
                    data: product,
                }),
            )
        }
        None => Err(AppError::NotFound),
    }
}
#[utoipa::path(
    method(post),
    path = "/",
    tag = common::openapi::PRODUCT_TAG,
    request_body(content_type = "application/json", content = CreateProductRequestDTO),
    responses(
        (status = OK, body = CreateProductResponseDTO, content_type = "application/json")
    )
)]
pub async fn create_product(
    State(state): State<AppState>,
    auth: Auth,
    ValidatedBody(input): ValidatedBody<CreateProductRequestDTO>,
) -> AppResult<Json<CreateProductResponseDTO>> {
    Ok(
        Json(CreateProductResponseDTO {
            data: products_service::create(&state.db, &state.redis, &auth, input).await?,
        }),
    )
}
#[utoipa::path(
    method(patch),
    path = "/{id}",
    tag = common::openapi::PRODUCT_TAG,
    request_body(content_type = "application/json", content = UpdateProductRequestDTO),
    params(("id" = u64, Path, description = "Idendifier")),
    responses(
        (status = OK, body = UpdateProductResponseDTO, content_type = "application/json")
    )
)]
pub async fn update_product(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    auth: Auth,
    ValidatedBody(input): ValidatedBody<UpdateProductRequestDTO>,
) -> AppResult<Json<UpdateProductResponseDTO>> {
    Ok(
        Json(UpdateProductResponseDTO {
            data: products_service::update(&state.db, &state.redis, &auth, id, input)
                .await?,
        }),
    )
}
#[utoipa::path(
    method(delete),
    path = "/{id}",
    tag = common::openapi::PRODUCT_TAG,
    params(("id" = u64, Path, description = "Idendifier")),
    responses(
        (
            status = OK,
            body = DeleteProductsResponseDTO,
            content_type = "application/json"
        )
    )
)]
pub async fn delete_product(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    auth: Auth,
) -> AppResult<Json<DeleteProductsResponseDTO>> {
    Ok(
        Json(DeleteProductsResponseDTO {
            data: products_service::delete(&state.db, &state.redis, &auth, id).await?,
        }),
    )
}
