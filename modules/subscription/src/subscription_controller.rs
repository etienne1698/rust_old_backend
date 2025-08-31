use axum::{response::Redirect, Form};
use common::{env::ENV, AppResult};
use stripe::{
    CheckoutSession, CheckoutSessionBillingAddressCollection, CheckoutSessionMode,
    CreateCheckoutSession, CreateCheckoutSessionLineItems, ListPrices, Price,
};

use crate::subscription_dto::CheckoutForm;

#[utoipa::path(
    method(post),
    path = "/create-checkout-session",
    tag = common::openapi::SUBSCRIPTION_TAG,
    params(),
    responses()
)]
pub async fn create_checkout_session(Form(form): Form<CheckoutForm>) -> AppResult<Redirect> {
    let client: stripe::Client = stripe::Client::new(ENV.stripe_api_key.clone());

    let mut prices = Price::list(
        &client,
        &ListPrices {
            lookup_keys: Some(vec![form.lookup_key.clone()]),
            expand: &vec!["data.product"],
            ..Default::default()
        },
    )
    .await?;

    let price = prices.data.pop();

    match price {
        Some(price) => {
            let checkout_session = {
                let mut params = CreateCheckoutSession::new();
                params.cancel_url = Some("http://test.com/cancel");
                params.success_url = Some("http://test.com/cancel");
                params.mode = Some(CheckoutSessionMode::Subscription);
                params.line_items = Some(vec![CreateCheckoutSessionLineItems {
                    quantity: Some(1),
                    price: Some(price.id.to_string()),
                    ..Default::default()
                }]);
                params.billing_address_collection =
                    Some(CheckoutSessionBillingAddressCollection::Auto);

                CheckoutSession::create(&client, params)
                    .await?
            };

            Ok(Redirect::to(&checkout_session.url.unwrap_or("".to_string())))
        }
        None => return Err(common::error::AppError::UndefinedError),
    }
}
