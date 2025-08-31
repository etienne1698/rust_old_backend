use reqwest::Client;
use serde_json::json;

use crate::env::ENV;

pub async fn send_email(
    to: &str,
    subject: &str,
    text: &str,
    html: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let url = "https://api.mailjet.com/v3.1/send";
    let client = Client::new();

    let payload = json!({
        "Messages": [
            {
                "From": {
                    "Email": "greenplanner@demoapp.fr",
                    "Name": "GreenPlanner"
                },
                "To": [
                    {
                        "Email": to,
                        // "Name": ""
                    }
                ],
                "Subject": subject,
                "TextPart": text,
                "HTMLPart": html
            }
        ]
    });

    if ENV.prod {
        let response = client
            .post(url)
            .basic_auth(
                ENV.mailjet_key_public.to_string(),
                Some(ENV.mailjet_key_private.to_string()),
            )
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .await?;

        println!("Response: {:?}", response.text().await?);
    } else {
        println!("{}", payload.to_string());
    }

    Ok(())
}
