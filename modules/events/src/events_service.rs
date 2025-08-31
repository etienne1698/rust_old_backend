use crate::{
    event_repository,
    events_dto::{FilledEvent, GetAllEventsRequestDTO},
};

use super::events_dto::{CreateEventRequestDTO, UpdateEventRequestDTO};
use auth::Auth;
use common::{cache, copy_if_not_present, error::AppError, AppResult};
use models::*;

use chrono::Duration;
use redis::aio::ConnectionManager;
use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, IntoActiveModel, Set};

fn get_cache_key(id: i32) -> String {
    format!("{}_service::get_by_id{}", "event", id)
}

pub async fn get_all(
    db: &DatabaseConnection,
    _: &ConnectionManager,
    auth: &Auth,
    filters: GetAllEventsRequestDTO,
) -> AppResult<Vec<FilledEvent>> {
    let mut events = event_repository::find_all(
        db,
        filters,
        Some(auth.id_current_workspace.unwrap_or_else(|| 0i32)),
        false,
    )
    .await?;
    events.iter_mut().for_each(|event| {
        event.bookings.iter_mut().for_each(|booking| {
            booking.status =
                module_bookings::bookings_service::get_booking_status(&booking.participants)
        })
    });
    Ok(events)
}

pub async fn get_by_id(
    db: &DatabaseConnection,
    redis_conn: &ConnectionManager,
    auth: &Auth,
    id: i32,
) -> AppResult<Option<FilledEvent>> {
    let cache_key = &get_cache_key(id);
    match cache::get::<FilledEvent>(&redis_conn, cache_key).await {
        Some(cached_data) => {
            let id_workspace = cached_data.id_workspace.unwrap_or_else(|| 0i32);
            return if id_workspace == auth.id_current_workspace.unwrap_or_else(|| 1i32) {
                Ok(Some(cached_data))
            } else {
                Ok(None)
            };
        }
        None => {
            let event = event_repository::get_by_id(
                db,
                auth.id_current_workspace.unwrap_or_else(|| 0i32),
                id,
            )
            .await?;
            match event {
                Some(mut event) => {
                    event.bookings.iter_mut().for_each(|booking| {
                        booking.status = module_bookings::bookings_service::get_booking_status(
                            &booking.participants,
                        )
                    });
                    cache::set(&redis_conn, cache_key, &event).await;
                    Ok(Some(event))
                }
                None => Ok(None),
            }
        }
    }
}

pub async fn create(
    db: &DatabaseConnection,
    _: &ConnectionManager,
    auth: &Auth,
    data: CreateEventRequestDTO,
) -> AppResult<events::Model> {
    let product = products::Entity::find_by_id(data.id_product)
        .one(db)
        .await?;
    if let Some(product) = product {
        let dtend = Set(Some(
            data.dtstart + Duration::minutes(product.duration.unwrap_or(0i32).into()),
        ));
        let mut model = data.into_active_model();
        model.id_workspace = Set(auth.id_current_workspace);
        copy_if_not_present!(
            model,
            product,
            calendar_name,
            commercial_name,
            max_place,
            infos_participants_before_payment,
            private
        );
        model.dtend = dtend;
        let inserted = events::Entity::insert(model)
            .exec_with_returning(db)
            .await?;
        Ok(inserted)
    } else {
        Err(AppError::UndefinedError)
    }
}
pub async fn update(
    db: &DatabaseConnection,
    redis_conn: &ConnectionManager,
    auth: &Auth,
    id: i32,
    data: UpdateEventRequestDTO,
) -> AppResult<events::Model> {
    let cache_key = &get_cache_key(id);
    let event = get_by_id(db, redis_conn, auth, id).await?;

    match event {
        Some(_) => {
            let mut data = data.into_active_model();
            data.id = Set(id);
            data.id_workspace = Set(auth.id_current_workspace);
            let updated = data.update(db).await?;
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
        Some(_) => {
            let deleted = events::Entity::delete_by_id(id).exec(db).await?;
            Ok(deleted.rows_affected > 0)
        }
        None => Err(common::error::AppError::NotFound),
    }
}
