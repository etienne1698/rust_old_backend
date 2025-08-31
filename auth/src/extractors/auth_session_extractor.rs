use axum::extract::{FromRef, FromRequestParts};
use axum_extra::extract::{cookie::Key, PrivateCookieJar};
use common::{cache, error::AppError, AppResult, AppState};
use http::request::Parts;
use models::user;
use sea_orm::EntityTrait;

use crate::{auth_session::AuthSession, Auth};

impl<S> FromRequestParts<S> for AuthSession
where
    AppState: FromRef<S>,
    Key: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> AppResult<Self> {
        let my_state: AppState = AppState::from_ref(state);
        let cookie_jar = PrivateCookieJar::<Key>::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::UndefinedError)?;

        let cookie = cookie_jar.get("sessid");
        match cookie {
            Some(cookie) => {
                let sessid = cookie.value();
                let user_id = cache::get::<i32>(&my_state.redis, sessid).await;
                match user_id {
                    Some(user_id) => {
                        let user = user::Entity::find_by_id(user_id)
                            .one(&my_state.db)
                            .await
                            .map_err(|_| AppError::Unauthorized)?;

                        match user {
                            Some(user) => Ok(AuthSession {
                                user: Some(Auth {
                                    id: user.id,
                                    password: user.password.unwrap_or_else(|| "".to_string()),
                                    id_current_workspace: user.id_current_workspace,
                                }),
                            }),
                            None => Ok(AuthSession::new()),
                        }
                    }
                    None => Ok(AuthSession::new()),
                }
            }
            None => Ok(AuthSession::new()),
        }
    }
}
