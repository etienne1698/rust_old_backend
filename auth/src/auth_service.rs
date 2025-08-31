use bcrypt::{verify, DEFAULT_COST};
use common::{email, env::ENV, error::AppError, AppResult};
use models::{email_invitation, email_verifications, user, workspaces, workspaces_users};
use rand::prelude::*;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, IntoActiveModel, QueryFilter,
    Set, TransactionTrait, TryIntoModel,
};

use crate::{templates::invitation_by_email_template, Auth, UpdateMeDTO};

use super::auth_dto::{CreateUserDTO, LoginRequestDTO};

pub async fn login(
    db: &DatabaseConnection,
    creds: LoginRequestDTO,
) -> AppResult<models::user::Model> {
    let user = models::user::Entity::find()
        .filter(models::user::Column::Email.eq(creds.email))
        .one(db)
        .await?
        .ok_or(AppError::NotFound)?;

    if user.confirmed == 0 {
        return Err(AppError::NotFound);
    }

    let password_checked = verify(
        creds.password,
        &user
            .password
            .clone()
            .unwrap_or(String::from(""))
            .to_string(),
    )
    .map_err(|_| AppError::PasswordError)?;

    if !password_checked {
        return Err(AppError::PasswordError);
    }
    Ok(user)
}

pub async fn register(db: &DatabaseConnection, mut data: CreateUserDTO) -> AppResult<bool> {
    let txn = db.begin().await?;

    let hash = bcrypt::hash(data.password, DEFAULT_COST).map_err(|_| AppError::PasswordError)?;
    data.password = hash;
    let user = data.into_active_model().insert(&txn).await?;

    let workspace = workspaces::ActiveModel {
        id_owner: Set(Some(user.id)),
        ..Default::default()
    };
    let workspace = workspace.insert(&txn).await?;

    let mut user = user.into_active_model();
    user.id_current_workspace = Set(Some(workspace.id));
    let user = user.update(&txn).await?;

    let token = rand::rng().random::<u128>().to_string();
    let email_check = email_verifications::ActiveModel {
        user_id: Set(user.id),
        token: Set(token.clone()),
        expires_at: Set(chrono::offset::Utc::now() + chrono::Duration::days(1)),
        ..Default::default()
    };
    email_check.insert(&txn).await?;

    // TODO: create a beautify email (+i18n)
    let link = ENV.url.to_string() + "/auth/verify_email?token=" + &token;
    let html = crate::templates::verify_email_template::get_verify_email_html(&link);
    let _ = email::send_email(
        &user.email.unwrap_or("".to_string()),
        "Confirme email",
        &("Confirmez votre email en suivant ce lien : ".to_string() + &link),
        &html,
    )
    .await;

    txn.commit().await?;

    Ok(true)
}

pub async fn me(db: &DatabaseConnection, auth: Auth) -> AppResult<models::user::Model> {
    let user = models::user::Entity::find_by_id(auth.id)
        .one(db)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(user)
}

pub async fn update_me(
    db: &DatabaseConnection,
    auth: Auth,
    data: UpdateMeDTO,
) -> AppResult<models::user::Model> {
    let mut data = data.into_active_model();
    data.id = Set(auth.id);
    let user = data.update(db).await?;
    Ok(user)
}

pub async fn send_email_invite(
    db: &DatabaseConnection,
    auth: Auth,
    email: String,
) -> AppResult<()> {
    match auth.id_current_workspace {
        Some(id_workspace) => {
            let id = rand::rng().random::<u128>().to_string();
            let invitation = email_invitation::ActiveModel {
                email: Set(email.clone()),
                id: Set(id),
                workspace_id: Set(id_workspace),
                ..Default::default()
            };
            let workspace = workspaces::Entity::find_by_id(id_workspace).one(db).await?;
            match workspace {
                Some(workspace) => {
                    let res = invitation.insert(db).await?;
                    let link = ENV.url.to_string()
                        + "/auth/accept-invite-by-email/"
                        + res.id.parse::<String>().unwrap_or("".to_string()).as_str();
                    let html = invitation_by_email_template::get_invitation_by_email_html(
                        &link, &workspace,
                    );
                    let _ =
                        email::send_email(&email, "Invitation à rejoindre un workspace", "", &html)
                            .await;
                    Ok(())
                }
                None => Err(AppError::Unauthorized),
            }
        }
        None => Err(AppError::Unauthorized),
    }
}

pub async fn verify_email(db: &DatabaseConnection, token: String) -> AppResult<user::Model> {
    let email_check = email_verifications::Entity::find()
        .filter(email_verifications::Column::Token.eq(token))
        .find_also_related(user::Entity)
        .one(db)
        .await?;

    match email_check {
        Some((email_check, u)) => {
            if email_check.expires_at < chrono::offset::Utc::now() {
                return Err(AppError::NotFound);
            }
            match u {
                Some(u_model) => {
                    let mut u = u_model.clone().into_active_model();
                    u.confirmed = Set(1);
                    u.update(db).await?;
                    Ok(u_model)
                }
                None => Err(AppError::NotFound),
            }
        }
        None => Err(AppError::NotFound),
    }
}

pub async fn forgot_password(db: &DatabaseConnection, email: String) -> AppResult<bool> {
    let user = models::user::Entity::find()
        .filter(models::user::Column::Email.eq(email))
        .one(db)
        .await?
        .ok_or(AppError::NotFound)?;
    let token = rand::rng().random::<u128>();
    let email = user.email.clone();
    let mut user = user.into_active_model();
    user.reset_pwd_id = Set(Some(token.to_string()));
    models::user::Entity::update(user).exec(db).await?;
    // TODO:create a beautify email (+i18n)
    let link = ENV.url.to_string() + "/auth/reset_password/" + token.to_string().as_str();
    let html = crate::templates::forgotten_password_template::get_forgotten_password_html(&link);
    let _ = email::send_email(
        &email.unwrap_or("".to_string()),
        "Reinitialisez votre mot de passe",
        &("Reinitialisez votre mot de passe en suivant ce lien  : ".to_string() + &link),
        &html,
    )
    .await;
    Ok(true)
}

pub async fn reset_password(
    db: &DatabaseConnection,
    token: String,
) -> AppResult<models::user::Model> {
    let user = models::user::Entity::find()
        .filter(models::user::Column::ResetPwdId.eq(token))
        .one(db)
        .await?
        .ok_or(AppError::NotFound)?;
    let mut user = user.into_active_model();
    user.reset_pwd_id = Set(None);
    models::user::Entity::update(user.clone()).exec(db).await?;

    Ok(user.try_into_model()?)
}

pub async fn accept_invite(db: &DatabaseConnection, id: String) -> AppResult<models::user::Model> {
    let invitation = email_invitation::Entity::find_by_id(id).one(db).await?;
    match invitation {
        Some(invitation) => {
            let user = user::Entity::find()
                .filter(user::Column::Email.eq(&invitation.email))
                .one(db)
                .await?;

            match user {
                Some(user) => {
                    let workspace_user = workspaces_users::ActiveModel {
                        id_user: Set(user.id),
                        id_workspace: Set(invitation.workspace_id),
                        id_role: Set(invitation.workspace_role_id),
                        ..Default::default()
                    };
                    workspace_user.insert(db).await?;
                    let mut user = user.into_active_model();
                    user.id_current_workspace = Set(Some(invitation.workspace_id));
                    let user = user.update(db).await?;
                    let _ = invitation.into_active_model().delete(db).await;
                    Ok(user)
                }
                None => Err(AppError::Unauthorized),
            }
        }
        None => Err(AppError::Unauthorized),
    }
}
