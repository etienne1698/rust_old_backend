use auth::Auth;
use common::{cache, error::AppError, AppResult};
use models::bookings_participants;
use redis::aio::ConnectionManager;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, IntoActiveModel, QueryFilter, Set};

use crate::{
    booking_participants_dto::BookingsParticipantsDTO,
    bookings_service::{self, get_cache_key},
};

pub async fn update(
    db: &DatabaseConnection,
    redis_conn: &ConnectionManager,
    auth: &Auth,
    id_booking: i32,
    id: i32,
    data: BookingsParticipantsDTO,
) -> AppResult<bookings_participants::Model> {
    let booking = bookings_service::get_by_id(db, redis_conn, auth, id_booking).await?;
    let participant = bookings_participants::Entity::find_by_id(id)
        .filter(bookings_participants::Column::IdBooking.eq(id_booking))
        .one(db)
        .await?;
    if participant.is_none() {
        return Err(AppError::NotFound);
    }
    match booking {
        Some(booking) => {
            let mut part = data.into_active_model();
            part.id_booking = Set(Some(booking.id));
            part.id = Set(id);
            let updated = bookings_participants::Entity::update(part).exec(db).await?;
            cache::del(redis_conn, &get_cache_key(id_booking)).await;
            Ok(updated)
        }
        None => Err(AppError::NotFound),
    }
}

pub async fn create(
    db: &DatabaseConnection,
    redis_conn: &ConnectionManager,
    auth: &Auth,
    id_booking: i32,
    data: BookingsParticipantsDTO,
) -> AppResult<bookings_participants::Model> {
    let booking = bookings_service::get_by_id(db, redis_conn, auth, id_booking).await?;
    match booking {
        Some(booking) => {
            let mut part = data.into_active_model();
            part.id_booking = Set(Some(booking.id));
            let inserted = bookings_participants::Entity::insert(part)
                .exec_with_returning(db)
                .await?;
            cache::del(redis_conn, &get_cache_key(id_booking)).await;
            Ok(inserted)
        }
        None => Err(AppError::NotFound),
    }
}

pub async fn delete(
    db: &DatabaseConnection,
    redis_conn: &ConnectionManager,
    auth: &Auth,
    id_booking: i32,
    id: i32,
) -> AppResult<bool> {
    let booking = bookings_service::get_by_id(db, redis_conn, auth, id_booking).await?;
    let participant = bookings_participants::Entity::find_by_id(id)
        .filter(bookings_participants::Column::IdBooking.eq(id_booking))
        .one(db)
        .await?;
    if participant.is_none() {
        return Err(AppError::NotFound);
    }
    match booking {
        Some(_) => {
            let deleted = bookings_participants::Entity::delete_by_id(id)
                .exec(db)
                .await?;
            cache::del(redis_conn, &get_cache_key(id_booking)).await;
            Ok(deleted.rows_affected > 0)
        }
        None => Err(common::error::AppError::NotFound),
    }
}
