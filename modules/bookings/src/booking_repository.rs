use crate::bookings_dto::FilledBooking;

use auth::Auth;
use common::{error::AppError, AppResult};
use models::*;
use sea_orm::{
    ActiveValue::{self, Set},
    ColumnTrait, DatabaseConnection, EntityTrait, IntoActiveModel, QueryFilter, TransactionTrait,
};
use uuid::Uuid;

pub async fn get_by_id(
    db: &DatabaseConnection,
    id: i32,
    id_current_workspace: Option<i32>,
) -> AppResult<Option<FilledBooking>> {
    let mut booking = bookings::Entity::find_by_id(id)
        .filter(if let Some(id_current_workspace) = id_current_workspace {
            bookings::Column::IdWorkspace.eq(id_current_workspace)
        } else {
            bookings::Column::IdWorkspace.is_not_null()
        })
        .into_model::<FilledBooking>()
        .all(db)
        .await?;
    match booking.pop() {
        Some(mut booking) => {
            booking.participants = bookings_participants::Entity::find()
                .filter(bookings_participants::Column::IdBooking.eq(booking.id))
                .all(db)
                .await?;

            Ok(Some(booking))
        }
        _ => Ok(None),
    }
}

pub async fn create(
    db: &DatabaseConnection,
    auth: Option<&Auth>,
    data: impl IntoActiveModel<bookings::ActiveModel>,
    participants: Vec<impl IntoActiveModel<bookings_participants::ActiveModel>>,
    date: Option<String>,
) -> AppResult<FilledBooking> {
    let txn = db.begin().await?;

    let mut id_current_workspace = auth.map(|a| a.id_current_workspace).unwrap_or(None);

    let mut booking = data.into_active_model();

    let event = events::Entity::find()
        .filter(events::Column::Id.eq(booking.id_event.clone().take()))
        .one(&txn)
        .await?;
    if let Some(event) = event {
        if auth.is_some() {
            if event.id_workspace != id_current_workspace {
                return Err(AppError::Unauthorized);
            }
        }
        id_current_workspace = event.id_workspace;
        if event.recurrence_freq.is_some() {
            let id_recurring_parent = event.id;
            let event_duration =
                event.dtend.unwrap_or_default() - event.dtstart.unwrap_or_default();
            id_current_workspace = event.id_workspace;
            let mut new_event = event.into_active_model();
            new_event.id = ActiveValue::not_set();
            new_event.recurrence_freq = ActiveValue::not_set();
            new_event.recurrence_interval = ActiveValue::not_set();
            new_event.recurrence_count = ActiveValue::not_set();
            new_event.recurrence_until = ActiveValue::not_set();
            new_event.recurrence_byday = ActiveValue::not_set();
            new_event.recurrence_bymonthday = ActiveValue::not_set();

            // ISO FORMAT (ex: 2025-03-11T04:03:58.935Z)
            let iso_format = "%Y-%m-%dT%H:%M:%S%.fZ";

            if let Some(date) = date {
                match chrono::NaiveDateTime::parse_from_str(&date, iso_format) {
                    Ok(dtstart) => {
                        new_event.dtstart = ActiveValue::set(Some(dtstart));
                        new_event.dtend = ActiveValue::set(Some(dtstart + event_duration));
                    }
                    Err(_) => {
                        println!("Invalid date format");
                    }
                }
            }
            new_event.id_recurring_parent = Set(Some(id_recurring_parent));
            let new_event = events::Entity::insert(new_event)
                .exec_with_returning(&txn)
                .await?;
            booking.id_event = Set(new_event.id);
        }
    } else {
        return Err(AppError::NotFound);
    }

    booking.uuid = Set(Some(Uuid::new_v4().to_string()));
    booking.id_workspace = Set(id_current_workspace);
    let inserted = bookings::Entity::insert(booking)
        .exec_with_returning(&txn)
        .await?;

    bookings_participants::Entity::insert_many(participants.into_iter().map(|p| {
        let mut p = p.into_active_model();
        p.id_booking = Set(Some(inserted.id));
        p
    }))
    .exec(&txn)
    .await?;

    txn.commit().await?;

    let res = get_by_id(db, inserted.id, id_current_workspace).await?;
    match res {
        Some(res) => Ok(res),
        None => Err(AppError::UndefinedError),
    }
}
