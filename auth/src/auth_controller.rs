use axum::{
    extract::{Path, State},
    response::Redirect,
    Json,
};
use axum_extra::extract::{
    cookie::{Cookie, SameSite},
    PrivateCookieJar,
};
use rand::prelude::*;
use redis::aio::ConnectionManager;

use crate::{
    auth_dto::{
        CreateUserDTO, LoginRequestDTO, LoginResponseDTO, LoginResponseDataDTO, MeResponseDTO,
        RegisterResponseDTO,
    },
    auth_service,
    auth_session::Auth,
    ForgotPasswordDTO, LogoutResponseDTO, SendEmailInviteDTO, UpdateMeDTO,
    VerifyEmailRequestQueryDTO,
};
use common::{
    cache,
    env::ENV,
    extractor::{validated_body::ValidatedBody, validated_query::ValidatedQuery},
    AppResult, AppState,
};

async fn generate_session_cookie(user_id: &i32, redis: &ConnectionManager) -> Cookie<'static> {
    let sessid = rand::rng().random::<u128>();

    let cookie = Cookie::build(Cookie::new("sessid", sessid.to_string()))
        .same_site(SameSite::Lax)
        .http_only(true)
        .secure(ENV.prod)
        .path("/");

    cache::set_with_expiry(
        &redis,
        sessid.to_string(),
        user_id,
        1_209_600_000, /* two week */
    )
    .await;

    cookie.build()
}

#[utoipa::path(
    method(post),
    path = "/login",
    tag = common::openapi::AUTH_TAG,
    request_body(
        content_type = "application/json",
        content = LoginRequestDTO
    ),
    responses(
        (status = OK, description = "Success", body = LoginResponseDTO, content_type = "application/json")
    )
)]
pub async fn login(
    State(state): State<AppState>,
    jar: PrivateCookieJar,
    ValidatedBody(body): ValidatedBody<LoginRequestDTO>,
) -> AppResult<(PrivateCookieJar, Json<LoginResponseDTO>)> {
    let user = auth_service::login(&state.db, body).await?;

    let cookie = generate_session_cookie(&user.id, &state.redis).await;

    let cookie_jar = jar.add(cookie);

    Ok((
        cookie_jar,
        Json(LoginResponseDTO {
            data: LoginResponseDataDTO { user },
        }),
    ))
}

#[utoipa::path(
    method(post),
    path = "/register",
    tag = common::openapi::AUTH_TAG,
    request_body(
        content_type = "application/json",
        content = CreateUserDTO
    ),
    responses(
        (status = OK, description = "Success", body = RegisterResponseDTO, content_type = "application/json")
    )
)]
pub async fn register(
    State(state): State<AppState>,
    ValidatedBody(input): ValidatedBody<CreateUserDTO>,
) -> AppResult<Json<RegisterResponseDTO>> {
    let res = auth_service::register(&state.db, input).await?;
    Ok(Json(RegisterResponseDTO { data: res }))
}

#[utoipa::path(
    method(get),
    path = "/me",
    tag = common::openapi::AUTH_TAG,
    responses(
        (status = OK, description = "Success", body = MeResponseDTO, content_type = "application/json")
    )
)]
pub async fn me(State(state): State<AppState>, auth: Auth) -> AppResult<Json<MeResponseDTO>> {
    Ok(Json(MeResponseDTO {
        data: auth_service::me(&state.db, auth).await?,
    }))
}

#[utoipa::path(
    method(post),
    path = "/logout",
    tag = common::openapi::AUTH_TAG,
    responses(
        (status = OK, description = "Success", body = LogoutResponseDTO, content_type = "application/json")
    )
)]
pub async fn logout(
    State(state): State<AppState>,
    jar: PrivateCookieJar,
) -> AppResult<(PrivateCookieJar, Json<LogoutResponseDTO>)> {
    if let Some(sessid) = jar.get("sessid") {
        cache::del(&state.redis, sessid.value()).await;
    }
    let cookie_jar = jar.remove("sessid");
    Ok((cookie_jar, Json(LogoutResponseDTO { data: true })))
}

#[utoipa::path(
    method(get),
    path = "/verify_email",
    tag = common::openapi::AUTH_TAG,
    params(
        ("token" = String, Query, description = "token"),
    ),
)]
pub async fn verify_email(
    State(state): State<AppState>,
    ValidatedQuery(query): ValidatedQuery<VerifyEmailRequestQueryDTO>,
    jar: PrivateCookieJar,
) -> AppResult<(PrivateCookieJar, Redirect)> {
    let user = auth_service::verify_email(&state.db, query.token).await?;
    let cookie = generate_session_cookie(&user.id, &state.redis).await;
    let cookie_jar = jar.add(cookie);
    Ok((
        cookie_jar,
        Redirect::to((ENV.frontend_url.to_string() + "/fr/calendar").as_str()),
    ))
}

#[utoipa::path(
    method(post),
    path = "/forgot_password",
    tag = common::openapi::AUTH_TAG,
    request_body(
        content_type = "application/json",
        content = ForgotPasswordDTO
    ),
    responses(
        (status = OK, description = "Success", body = RegisterResponseDTO, content_type = "application/json")
    )
)]
pub async fn forgot_password(
    State(state): State<AppState>,
    ValidatedBody(input): ValidatedBody<ForgotPasswordDTO>,
) -> AppResult<Json<RegisterResponseDTO>> {
    let res = auth_service::forgot_password(&state.db, input.email).await?;
    Ok(Json(RegisterResponseDTO { data: res }))
}

#[utoipa::path(
    method(get),
    path = "/reset_password/{token}",
    params(
        ("token" = String, Path, description = "Token"),
    ),
    tag = common::openapi::AUTH_TAG,
)]
pub async fn reset_password(
    State(state): State<AppState>,
    Path(token): Path<String>,
    jar: PrivateCookieJar,
) -> AppResult<(PrivateCookieJar, Redirect)> {
    let user = auth_service::reset_password(&state.db, token).await?;
    let cookie = generate_session_cookie(&user.id, &state.redis).await;
    let cookie_jar = jar.add(cookie);
    Ok((
        cookie_jar,
        Redirect::to((ENV.frontend_url.to_string() + "/fr/calendar").as_str()),
    ))
}

#[utoipa::path(
    method(patch),
    path = "/me",
    tag = common::openapi::AUTH_TAG,
    request_body(
        content_type = "application/json",
        content = UpdateMeDTO
    ),
    responses(
        (status = OK, description = "Success", body = MeResponseDTO, content_type = "application/json")
    )
)]
pub async fn update_me(
    State(state): State<AppState>,
    auth: Auth,
    ValidatedBody(body): ValidatedBody<UpdateMeDTO>,
) -> AppResult<Json<MeResponseDTO>> {
    Ok(Json(MeResponseDTO {
        data: auth_service::update_me(&state.db, auth, body).await?,
    }))
}

#[utoipa::path(
    method(post),
    path = "/send-email-invite",
    tag = common::openapi::AUTH_TAG,
    request_body(
        content_type = "application/json",
        content = SendEmailInviteDTO
    ),
)]
pub async fn send_email_invite(
    State(state): State<AppState>,
    auth: Auth,
    ValidatedBody(input): ValidatedBody<SendEmailInviteDTO>,
) -> AppResult<()> {
    Ok(auth_service::send_email_invite(&state.db, auth, input.email).await?)
}

#[utoipa::path(
    method(get),
    path = "/accept-invite-by-email/{id}",
    params(
        ("id" = String, Path),
    ),
    tag = common::openapi::AUTH_TAG,
)]
pub async fn accept_invite_by_email(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: PrivateCookieJar,
) -> AppResult<(PrivateCookieJar, Redirect)> {
    let user = auth_service::accept_invite(&state.db, id).await;
    match user {
        Ok(user) => {
            let cookie = generate_session_cookie(&user.id, &state.redis).await;
            let cookie_jar = jar.add(cookie);
            Ok((
                cookie_jar,
                Redirect::to((ENV.frontend_url.to_string() + "/fr/calendar").as_str()),
            ))
        },
        Err(_) => {
            Ok((
                jar,
                Redirect::to((ENV.frontend_url.to_string() + "/fr/register").as_str()),
            ))
        }
        
    }
   
}
