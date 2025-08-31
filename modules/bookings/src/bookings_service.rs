use crate::{
    booking_repository,
    bookings_dto::{BookingStatus, FilledBooking},
};

use super::bookings_dto::{CreateBookingRequestDTO, UpdateBookingRequestDTO};
use auth::Auth;
use common::{cache, email, AppResult};
use models::*;
use redis::aio::ConnectionManager;
use sea_orm::{sea_query::OnConflict, *};

pub fn get_cache_key(id: i32) -> String {
    format!("{}_service::get_by_id{}", "bookin", id)
}

pub async fn send_booking_invite(booking: &FilledBooking, has_sms: bool) {
    let url = "http://localhost:3003/fr/booking/".to_owned()
        + &booking.uuid.clone().unwrap_or(String::new());
    if has_sms || booking.email.is_none() || booking.email.as_ref().is_some_and(|b| b.len() == 0) {
        if let Some(phone) = &booking.phone {
            let _ = common::sms::send_sms(
                phone,
                &("Invitation à reserver, suivez le lien si dessous:\n".to_string() + &url),
            )
            .await;
        }
    } else {
        if let Some(email) = &booking.email {
            let html = &crate::templates::send_booking_invite::send_booking_invite(booking, url);
            let text = html;
            let _ = email::send_email(email, "Invitation a réserver", text, html).await;
        }
    }
}

pub async fn get_by_id(
    db: &DatabaseConnection,
    redis_conn: &ConnectionManager,
    auth: &Auth,
    id: i32,
) -> AppResult<Option<FilledBooking>> {
    let cache_key = &get_cache_key(id);
    match cache::get(&redis_conn, cache_key).await {
        Some(cached_data) => Ok(cached_data),
        None => {
            let booking = booking_repository::get_by_id(db, id, auth.id_current_workspace).await?;

            match booking {
                Some(booking) => {
                    cache::set(&redis_conn, cache_key, &booking).await;
                    Ok(Some(booking))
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
    data: CreateBookingRequestDTO,
    send: bool,
    has_sms: bool,
    date: Option<String>,
) -> AppResult<FilledBooking> {
    let res = booking_repository::create(
        db,
        Some(auth),
        data.booking.into_active_model(),
        data.participants
            .into_iter()
            .map(|p| p.into_active_model())
            .collect(),
        date,
    )
    .await?;

    if send {
        send_booking_invite(&res, has_sms).await;
    }
    Ok(res)
}

pub async fn update(
    db: &DatabaseConnection,
    redis_conn: &ConnectionManager,
    auth: &Auth,
    id: i32,
    data: UpdateBookingRequestDTO,
) -> AppResult<bookings::Model> {
    let txn = db.begin().await?;
    let booking_by_id = get_by_id(db, redis_conn, auth, id).await?;
    let mut booking = data.booking.into_active_model();
    match booking_by_id {
        Some(_) => {
            booking.id = Set(id);
            booking.id_workspace = Set(auth.id_current_workspace);
            let updated = booking.update(&txn).await?;

            if let Some(participants) = data.participants {
                bookings_participants::Entity::delete_many()
                    .filter(
                        bookings_participants::Column::Id.is_not_in::<i32, Vec<i32>>(
                            participants.iter().filter_map(|p| p.id).collect(),
                        ),
                    )
                    .filter(bookings_participants::Column::IdBooking.eq(id))
                    .exec(&txn)
                    .await?;

                bookings_participants::Entity::insert_many(participants.into_iter().map(|p| {
                    let mut p = p.into_active_model();
                    p.id_booking = Set(Some(id));
                    p
                }))
                .on_conflict(
                    OnConflict::column(bookings_participants::Column::Id)
                        .update_columns([
                            bookings_participants::Column::Age,
                            bookings_participants::Column::Email,
                            bookings_participants::Column::Firstname,
                            bookings_participants::Column::Height,
                            bookings_participants::Column::Lastname,
                            bookings_participants::Column::Phone,
                            bookings_participants::Column::Weight,
                        ])
                        .to_owned(),
                )
                .exec(&txn)
                .await
                .ok();
            }

            let cache_key = &get_cache_key(id);
            cache::del(redis_conn, cache_key).await;

            txn.commit().await?;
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
        Some(booking) => {
            let txn = db.begin().await?;
            bookings_participants::Entity::delete_many()
                .filter(bookings_participants::Column::IdBooking.eq(booking.id))
                .exec(&txn)
                .await?;
            let deleted = bookings::Entity::delete_by_id(id).exec(&txn).await?;
            txn.commit().await?;
            Ok(deleted.rows_affected > 0)
        }
        None => Err(common::error::AppError::NotFound),
    }
}

pub fn get_booking_status(participants: &Vec<bookings_participants::Model>) -> BookingStatus {
    let has_part_incomplete = participants.iter().any(|p| {
        p.age.is_none()
            || p.firstname.is_none()
            || p.lastname.is_none()
            || p.weight.is_none()
            || p.height.is_none()
    });

    match has_part_incomplete {
        true => BookingStatus::INCOMPLETE,
        false => BookingStatus::COMPLETE,
    }
}
