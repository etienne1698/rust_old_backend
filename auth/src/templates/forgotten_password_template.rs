use maud::html;

pub fn get_forgotten_password_html(link: &str) -> String {
    html! {
        div style="font-family: Arial, sans-serif; background-color: #f4f4f4; text-align: center; padding: 40px;" {
            div style="max-width: 600px; background: #ffffff; padding: 20px; border-radius: 8px; box-shadow: 0 2px 4px rgba(0,0,0,0.1); margin: auto;" {
                h1 style="color: #333; font-size: 24px;" { "Réinitialisez votre mot de passe en suivant ce lien" }
                p style="color: #555; font-size: 16px;" { "Suivez le lien ci-dessous pour réinitialiser votre mot de passe :" }
                br;
                a href=(link) style="display: inline-block; background: #007bff; color: #fff; text-decoration: none; padding: 10px 20px; border-radius: 5px; font-size: 16px; margin-top: 10px;" {
                    "Réinitialiser votre mot de passe"
                }
            }
        }
    }.into_string()
}
