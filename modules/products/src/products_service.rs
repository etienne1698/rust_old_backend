use crate::products_dto::FilledProduct;

use super::products_dto::{CreateProductRequestDTO, UpdateProductRequestDTO};
use auth::Auth;
use common::{cache, AppResult};
use models::*;
use redis::aio::ConnectionManager;
use sea_orm::{prelude::Uuid, sea_query::OnConflict, *};

fn get_cache_key(id: i32) -> String {
    format!("{}_service::get_by_id{}", "product", id)
}

pub async fn get_all(
    db: &DatabaseConnection,
    _: &ConnectionManager,
    auth: &Auth,
) -> AppResult<Vec<products::Model>> {
    let products = products::Entity::find()
        .filter(products::Column::IdWorkspace.eq(auth.id_current_workspace))
        .all(db)
        .await?;
    Ok(products)
}
pub async fn get_by_id(
    db: &DatabaseConnection,
    redis_conn: &ConnectionManager,
    auth: &Auth,
    id: i32,
) -> AppResult<Option<FilledProduct>> {
    let cache_key = &get_cache_key(id);
    match cache::get(&redis_conn, cache_key).await {
        Some(cached_data) => Ok(cached_data),
        None => {
            let mut res = products::Entity::find_by_id(id)
                .filter(products::Column::IdWorkspace.eq(auth.id_current_workspace))
                .find_with_related(products_prices::Entity)
                .all(db)
                .await?;
            match res.pop() {
                Some(res) => {
                    let product = FilledProduct {
                        prices: res.1,
                        product: res.0,
                    };

                    cache::set(&redis_conn, cache_key, &product).await;
                    Ok(Some(product))
                }
                _ => Ok(None),
            }
        }
    }
}

pub async fn create(
    db: &DatabaseConnection,
    _: &ConnectionManager,
    auth: &Auth,
    data: CreateProductRequestDTO,
) -> AppResult<products::Model> {
    let txn = db.begin().await?;

    let mut prod = data.product.into_active_model();
    prod.id_workspace = Set(auth.id_current_workspace);
    prod.uuid = Set(Some(Uuid::new_v4().to_string()));
    let inserted = products::Entity::insert(prod)
        .exec_with_returning(&txn)
        .await?;
    products_prices::Entity::insert_many(data.prices.into_iter().map(|p| {
        let mut p = p.into_active_model();
        p.id_product = Set(Some(inserted.id));
        p
    }))
    .exec(&txn)
    .await?;

    txn.commit().await?;
    Ok(inserted)
}
pub async fn update(
    db: &DatabaseConnection,
    redis_conn: &ConnectionManager,
    auth: &Auth,
    id: i32,
    data: UpdateProductRequestDTO,
) -> AppResult<products::Model> {
    let product = get_by_id(db, redis_conn, auth, id).await?;
    let cache_key = &get_cache_key(id);
    match product {
        Some(_) => {
            let txn = db.begin().await?;
            let mut prod_update = data.product.into_active_model();
            prod_update.id = Set(id);
            prod_update.id_workspace = Set(auth.id_current_workspace);
            let updated = prod_update.update(&txn).await?;

            products_prices::Entity::delete_many()
                .filter(
                    products_prices::Column::Id.is_not_in::<i32, Vec<i32>>(
                        data.prices.iter().filter_map(|p| p.id).collect(),
                    ),
                )
                .filter(products_prices::Column::IdProduct.eq(id))
                .exec(&txn)
                .await?;

            products_prices::Entity::insert_many(data.prices.into_iter().map(|p| {
                let mut p = p.into_active_model();
                p.id_product = Set(Some(id));
                p
            }))
            .on_conflict(
                OnConflict::column(products_prices::Column::Id)
                    .update_columns([
                        products_prices::Column::Min,
                        products_prices::Column::Max,
                        products_prices::Column::Price,
                        products_prices::Column::Name,
                    ])
                    .to_owned(),
            )
            .exec(&txn)
            .await
            .ok();

            txn.commit().await?;
            cache::del(&redis_conn, cache_key).await;
            Ok(updated)
        }
        None => Err(common::error::AppError::NotFound),
    }
}
pub async fn delete(
    db: &DatabaseConnection,
    redis_conn: &ConnectionManager,
    auth: &Auth,
    id: i32,
) -> AppResult<bool> {
    let data = get_by_id(db, redis_conn, auth, id).await?;
    match data {
        Some(product) => {
            let deleted = product.product.into_active_model().delete(db).await?;
            Ok(deleted.rows_affected > 0)
        }
        None => Err(common::error::AppError::NotFound),
    }
}
