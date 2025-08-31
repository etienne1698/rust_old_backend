use std::{env, sync::LazyLock};

pub struct Env {
    pub mailjet_key_private: String,
    pub mailjet_key_public: String,
    pub frontend_url: String,
    pub url: String,
    pub topmessage_api_key: String,
    pub prod: bool,
    pub stripe_api_key: String,
    pub redis_url: String,
    pub database_url: String,
    pub cookie_key: String,
    pub port: String,
}

impl Env {
    fn required_key(key: &str) -> String {
        env::var(key).expect(&format!("{} not found in env", key))
    }

    fn required_key_bool(key: &str) -> bool {
        Self::required_key(key)
            .parse::<bool>()
            .expect(&format!("{} env var not a boolean", key))
    }

    fn new() -> Self {
        let _ = dotenvy::dotenv();

        Self {
            mailjet_key_private: Self::required_key("MAILJET_KEY_PRIVATE"),
            mailjet_key_public: Self::required_key("MAILJET_KEY_PUBLIC"),
            frontend_url: Self::required_key("FRONTEND_URL"),
            url: Self::required_key("URL"),
            topmessage_api_key: Self::required_key("TOPMESSAGE_API_KEY"),
            prod: Self::required_key_bool("PROD"),
            stripe_api_key: Self::required_key("STRIPE_API_KEY"),
            database_url: Self::required_key("DATABASE_URL"),
            cookie_key: Self::required_key("COOKIE_KEY"),
            redis_url: Self::required_key("REDIS_URL"),
            port: Self::required_key("PORT"),
        }
    }
}

pub static ENV: LazyLock<Env> = LazyLock::new(Env::new);
