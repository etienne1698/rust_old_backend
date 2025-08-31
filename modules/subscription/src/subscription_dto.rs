use serde::Deserialize;

#[derive(Deserialize)]
pub struct CheckoutForm {
    pub lookup_key: String,
}
