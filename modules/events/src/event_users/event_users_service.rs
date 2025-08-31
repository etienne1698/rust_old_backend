use auth::Auth;
use common::{error::AppError, AppResult};
use models::events_users;
use redis::aio::ConnectionManager;
use sea_orm::{DatabaseConnection, EntityTrait, Set};

use crate::events_service;

pub async fn add_user_to_event(
    db: &DatabaseConnection,
    redis_conn: &ConnectionManager,
    auth: Auth,
    id_event: i32,
    id_user: i32,
) -> AppResult<events_users::Model> {
    let event = events_service::get_by_id(db, redis_conn, &auth, id_event).await?;
    match event {
        Some(_) => {
            let event_user = events_users::Entity::insert(events_users::ActiveModel {
                id_event: Set(id_event),
                id_user: Set(id_user),
                ..Default::default()
            })
            .exec_with_returning(db).await?;
            Ok(event_user)
        }
        None => Err(AppError::NotFound),
    }
}
