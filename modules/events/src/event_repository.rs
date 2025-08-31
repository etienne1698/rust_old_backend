use std::collections::HashMap;

use common::AppResult;
use models::*;

use module_bookings::bookings_dto::FilledBooking;
use module_products::products_dto::FilledProduct2;
use sea_orm::{ColumnTrait, Condition, DatabaseConnection, EntityTrait, QueryFilter};

use crate::events_dto::{FilledEvent, GetAllEventsRequestDTO};

pub fn associate<P, C, K, F, G>(
    mut parents: Vec<P>,
    children: Vec<C>,
    parent_key: F,
    child_key: G,
    mut associate_child: impl FnMut(&mut P, C),
) -> Vec<P>
where
    K: Eq + std::hash::Hash,
    F: Fn(&P) -> K,
    G: Fn(&C) -> K,
{
    let parent_id_map: HashMap<K, usize> = parents
        .iter()
        .enumerate()
        .map(|(i, p)| (parent_key(p), i))
        .collect();

    for child in children {
        if let Some(&index) = parent_id_map.get(&child_key(&child)) {
            associate_child(&mut parents[index], child);
        }
    }

    parents
}

pub async fn find_all(
    db: &DatabaseConnection,
    filters: GetAllEventsRequestDTO,
    id_current_workspace: Option<i32>,
    with_product: bool,
) -> AppResult<Vec<FilledEvent>> {
    let query = events::Entity::find()
        .filter(if let Some(id_current_workspace) = id_current_workspace {
            events::Column::IdWorkspace.eq(id_current_workspace)
        } else {
            events::Column::IdWorkspace.is_not_null()
        })
        .filter(if let Some(id_product) = filters.id_product {
            events::Column::IdProduct.eq(id_product)
        } else {
            events::Column::IdProduct.is_not_null()
        })
        .filter(
            Condition::any()
                .add(events::Column::Dtstart.between(&filters.start_start, &filters.start_end))
                .add(events::Column::RecurrenceFreq.is_not_null()),
        );

    let mut event = query.into_model::<FilledEvent>().all(db).await?;

    let event_ids = event.iter().map(|s| s.id).collect::<Vec<_>>();
    let u = events_users::Entity::find()
        .find_also_related(user::Entity)
        .filter(events_users::Column::IdEvent.is_in(event_ids.clone()))
        .all(db)
        .await?;

    if with_product {
        let mut p = products::Entity::find()
            .filter(
                products::Column::Id.is_in(event.iter().map(|s| s.id_product).collect::<Vec<_>>()),
            )
            .into_model::<FilledProduct2>()
            .all(db)
            .await?;
        let t = products_prices::Entity::find()
            .filter(
                products_prices::Column::IdProduct
                    .is_in(p.iter().map(|s| s.id).collect::<Vec<_>>()),
            )
            .all(db)
            .await?;
        p = associate(
            p,
            t,
            |parent| parent.id,
            |child| child.id_product.unwrap_or(0),
            |p, c| p.prices.push(c),
        );
        event = associate(
            event,
            p,
            |parent| parent.id_product,
            |child| child.id,
            |p, c| p.product = Some(c),
        );
    }
    let mut b = bookings::Entity::find()
        .filter(bookings::Column::IdEvent.is_in(event_ids))
        .into_model::<FilledBooking>()
        .all(db)
        .await?;

    let b_p = bookings_participants::Entity::find()
        .filter(
            bookings_participants::Column::IdBooking
                .is_in(b.iter().map(|s| s.id).collect::<Vec<_>>()),
        )
        .all(db)
        .await?;

    b = associate(
        b,
        b_p,
        |parent| parent.id,
        |child| child.id_booking.unwrap_or_else(|| 0),
        |p, c| p.participants.push(c),
    );

    event = associate(
        event,
        b,
        |parent| parent.id,
        |child| child.id_event,
        |p, c| p.bookings.push(c),
    );
    Ok(associate(
        event,
        u,
        |p| p.id,
        |c| c.0.id_event,
        |p, c| {
            if let Some(user) = c.1 {
                p.users.push(user);
            }
        },
    ))
}

pub async fn get_by_id(
    db: &DatabaseConnection,
    id_current_workspace: i32,
    id: i32,
) -> AppResult<Option<FilledEvent>> {
    let event = events::Entity::find_by_id(id)
        .filter(events::Column::IdWorkspace.eq(id_current_workspace))
        .into_model::<FilledEvent>()
        .one(db)
        .await?;

    match event {
        None => Ok(None),
        Some(mut event) => {
            let u = events_users::Entity::find()
                .find_also_related(user::Entity)
                .filter(events_users::Column::IdEvent.eq(event.id.clone()))
                .all(db)
                .await?;
            let mut b = bookings::Entity::find()
                .filter(bookings::Column::IdEvent.eq(event.id))
                .into_model::<FilledBooking>()
                .all(db)
                .await?;

            let b_p = bookings_participants::Entity::find()
                .filter(
                    bookings_participants::Column::IdBooking
                        .is_in(b.iter().map(|s| s.id).collect::<Vec<_>>()),
                )
                .all(db)
                .await?;

            b = associate(
                b,
                b_p,
                |parent| parent.id,
                |child| child.id_booking.unwrap_or_else(|| 0),
                |p, c| p.participants.push(c),
            );
            event.bookings = b;
            event.users = u.into_iter().filter_map(|u| u.1).collect();
            Ok(Some(event))
        }
    }
}
