use reqwest::Client;
use serde_json::json;

use crate::env::ENV;

pub async fn send_sms(to: &str, text: &str) -> Result<(), Box<dyn std::error::Error>> {
    let url = "https://api.topmessage.fr/v1/messages";
    let client = Client::new();

    let payload = json!({
        "data": {
            "from": "GPlanner",
            "to": [
                to
            ],
            "text": text,
        }
    });

    if ENV.prod {
        let response = client
            .post(url)
            .header("Content-Type", "application/json")
            .header("X-TopMessage-Key", ENV.topmessage_api_key.to_string())
            .json(&payload)
            .send()
            .await?;

        println!("Response: {:?}", response.text().await?);
    } else {
        println!("{}", payload.to_string());
    }

    Ok(())
}
