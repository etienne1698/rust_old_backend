use quote::{format_ident, quote, ToTokens};

pub fn lib_template(entity_str: &str) -> impl ToTokens {
    let entity_str_plural = entity_str.to_string() + "s";

    let entity_dto = format_ident!("{}_dto", &entity_str_plural);
    let entity_controller = format_ident!("{}_controller", &entity_str_plural);
    let entity_service = format_ident!("{}_service", &entity_str_plural);
    let entity_router = format_ident!("{}_router", &entity_str_plural);

    quote! {
        pub mod #entity_dto;
        pub mod #entity_controller;
        pub mod #entity_service;
        pub mod #entity_router;

    }
}
