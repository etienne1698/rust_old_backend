use super::workspaces_dto::UpdateWorkspaceRequestDTO;
use auth::Auth;
use common::{error::AppError, AppResult};
use models::*;
use redis::aio::ConnectionManager;
use sea_orm::{prelude::Expr, sea_query::Query, *};

fn can_update_workspace(workspace: &workspaces::Model, auth: &Auth) -> bool {
    workspace
        .id_owner
        .is_some_and(|id_owner| auth.id == id_owner)
}

pub async fn update(
    db: &DatabaseConnection,
    _: &ConnectionManager,
    auth: &Auth,
    id: i32,
    data: UpdateWorkspaceRequestDTO,
) -> AppResult<workspaces::Model> {
    match workspaces::Entity::find_by_id(id).one(db).await? {
        Some(workspace) => {
            if !can_update_workspace(&workspace, auth) {
                return Err(AppError::Unauthorized);
            }
            let mut data = data.into_active_model();
            data.id = Set(id);
            Ok(workspaces::Entity::update(data).exec(db).await?)
        }
        None => Err(AppError::NotFound),
    }
}

pub async fn get_by_id(
    db: &DatabaseConnection,
    _: &ConnectionManager,
    auth: &Auth,
    id: i32,
) -> AppResult<Option<models::workspaces::Model>> {
    match auth.id_current_workspace {
        Some(id_current_workspace) => {
            if id != id_current_workspace {
                return Ok(None);
            }
        }
        None => return Ok(None),
    };
    Ok(workspaces::Entity::find_by_id(id).one(db).await?)
}

pub async fn get_users(
    db: &DatabaseConnection,
    redis_conn: &ConnectionManager,
    auth: &Auth,
    id: i32,
) -> AppResult<Vec<models::user::Model>> {
    let workspace = get_by_id(db, redis_conn, auth, id).await?;

    match workspace {
        Some(_) => {
            let users = user::Entity::find()
                .join(
                    sea_orm::JoinType::LeftJoin,
                    user::Relation::WorkspacesUsers.def(),
                )
                .filter(
                    Condition::any()
                        .add(workspaces_users::Column::IdWorkspace.eq(id))
                        .add(
                            user::Column::Id.in_subquery(
                                Query::select()
                                    .expr(Expr::col(workspaces::Column::IdOwner))
                                    .from(workspaces::Entity)
                                    .cond_where(workspaces::Column::Id.eq(id))
                                    .to_owned(),
                            ),
                        ),
                )
                .all(db)
                .await?;

            Ok(users)
        }
        None => Err(AppError::NotFound),
    }
}

pub async fn get_pending_invitations(
    db: &DatabaseConnection,
    redis_conn: &ConnectionManager,
    auth: &Auth,
    id: i32,
) -> AppResult<Vec<email_invitation::Model>> {
    let workspace = get_by_id(db, redis_conn, auth, id).await?;

    if workspace.is_none() {
        return Err(AppError::NotFound);
    }

    let invitations = email_invitation::Entity::find()
        .filter(email_invitation::Column::WorkspaceId.eq(id))
        .all(db)
        .await?
        .into_iter()
        .map(|mut i| {
            i.id = "".to_string();
            i
        })
        .collect();
    Ok(invitations)
}
