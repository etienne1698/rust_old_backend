use utoipa_axum::{router::OpenApiRouter, routes};
use common::AppState;
pub fn get_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(super::products_controller::get_all_products))
        .routes(routes!(super::products_controller::get_by_id_product))
        .routes(routes!(super::products_controller::create_product))
        .routes(routes!(super::products_controller::update_product))
        .routes(routes!(super::products_controller::delete_product))
}
