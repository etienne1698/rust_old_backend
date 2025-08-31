use quote::{format_ident, quote, ToTokens};

pub fn router_template(entity_str: &str) -> impl ToTokens {
    let entity_controller = format_ident!("{}_controller", entity_str.to_string() + "s");

    let entity = format_ident!("{}", entity_str.to_string());
    let entity_plural = format_ident!("{}", entity_str.to_string() + "s");

    // CONTROLLERS
    let create_controller = format_ident!("create_{}", entity.to_string());
    let update_controller = format_ident!("update_{}", entity.to_string());
    let get_byid_controller = format_ident!("get_by_id_{}", entity.to_string());
    let get_all_controller = format_ident!("get_all_{}", entity_plural.to_string());
    let delete_controller = format_ident!("delete_{}", entity.to_string());

    quote! {
        use utoipa_axum::{router::OpenApiRouter, routes};

        use common::AppState;

        pub fn get_router() -> OpenApiRouter<AppState> {
            OpenApiRouter::new()
                .routes(routes!(super::#entity_controller::#get_all_controller))
                .routes(routes!(super::#entity_controller::#get_byid_controller))
                .routes(routes!(super::#entity_controller::#create_controller))
                .routes(routes!(super::#entity_controller::#update_controller))
                .routes(routes!(super::#entity_controller::#delete_controller))
        }

    }
}
