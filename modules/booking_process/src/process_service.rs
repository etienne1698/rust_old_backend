use common::{error::AppError, AppResult};
use models::{bookings, bookings_participants, events, products};
use module_bookings::{
    booking_repository,
    bookings_dto::{CreateBookingRequestDTO, FilledBooking},
    bookings_service::get_booking_status,
};
use module_events::{
    event_repository,
    events_dto::{FilledEvent, GetAllEventsRequestDTO},
};
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, IntoActiveModel, QueryFilter};

use crate::process_dto::GetEventsByProductUUIDRequestDTO;

pub async fn get_product_by_uuid(
    db: &DatabaseConnection,
    uuid: &str,
) -> AppResult<Option<products::Model>> {
    let product = products::Entity::find()
        .filter(products::Column::Uuid.eq(uuid))
        .one(db)
        .await?;
    Ok(product)
}

pub async fn get_events_by_product_uuid(
    db: &DatabaseConnection,
    uuid: &str,
    filters: GetEventsByProductUUIDRequestDTO,
) -> AppResult<Vec<FilledEvent>> {
    let product = get_product_by_uuid(db, uuid).await?;
    match product {
        Some(product) => {
            let events = event_repository::find_all(
                db,
                GetAllEventsRequestDTO {
                    id_product: Some(product.id),
                    start_start: filters.start_start,
                    start_end: filters.start_end,
                },
                None,
                true,
            )
            .await?;
            Ok(events)
        }
        None => Ok(vec![]),
    }
}

pub async fn get_booking_by_uuid(
    db: &DatabaseConnection,
    uuid: &str,
) -> AppResult<(FilledBooking, events::Model)> {
    let booking = bookings::Entity::find()
        .filter(bookings::Column::Uuid.eq(uuid))
        .into_model::<FilledBooking>()
        .one(db)
        .await?;
    match booking {
        Some(mut booking) => {
            booking.participants = bookings_participants::Entity::find()
                .filter(bookings_participants::Column::IdBooking.eq(booking.id))
                .all(db)
                .await?;
            booking.status = get_booking_status(&booking.participants);
            let event = events::Entity::find()
                .filter(events::Column::Id.eq(booking.id_event))
                .one(db)
                .await?;
            match event {
                Some(event) => Ok((booking, event)),
                None => Err(AppError::NotFound),
            }
        }
        None => Err(AppError::NotFound),
    }
}

pub async fn create_bookings(
    db: &DatabaseConnection,
    data: CreateBookingRequestDTO,
    date: Option<String>,
) -> AppResult<FilledBooking> {
    let res = booking_repository::create(
        db,
        None,
        data.booking.into_active_model(),
        data.participants
            .into_iter()
            .map(|p| p.into_active_model())
            .collect(),
        date,
    )
    .await?;

    Ok(res)
}
