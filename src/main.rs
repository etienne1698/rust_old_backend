pub mod router;

use axum_extra::extract::cookie::Key;
use base64::prelude::*;
use redis::aio::ConnectionManager;
use sea_orm::Database;
use tower::ServiceBuilder;
use tower_http::cors::{Any, CorsLayer};
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;

use common::{env::ENV, openapi::ApiDoc, AppState};

fn get_cookie_key() -> Key {
    /* let base64_encoded_key = BASE64_STANDARD.encode(Key::generate().master());
    println!("{base64_encoded_key}"); */
    let base64_encoded_key = dotenvy::var("COOKIE_KEY").unwrap();
    let cookie_key_master = BASE64_STANDARD.decode(base64_encoded_key).unwrap();
    Key::from(&cookie_key_master)
}

#[tokio::main]
async fn main() {
    let db = Database::connect(ENV.database_url.clone())
        .await
        .expect("Cannot connect to SQL Database");

    let redis_client =
        redis::Client::open(ENV.redis_url.clone()).expect("Cannot open start redis Client");
    let redis_connection_manager = ConnectionManager::new(redis_client)
        .await
        .expect("Cannot open start redis ConnectionManager");

    let key = get_cookie_key();

    let shared_state = AppState {
        db: db.clone(),
        redis: redis_connection_manager,
        key,
    };

    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(router::get_router())
        .split_for_parts();

    let router = router
        .merge(SwaggerUi::new("/swagger-ui").url("/apidoc/openapi.json", api))
        .with_state(shared_state)
        .layer(
            ServiceBuilder::new().layer(
                CorsLayer::new()
                    .allow_methods(Any)
                    .allow_headers(Any)
                    .allow_origin(Any)
                    .allow_credentials(false),
            ),
        );

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", ENV.port))
        .await
        .unwrap();
    axum::serve(listener, router).await.unwrap();
}
