use models::workspaces;
use maud::html;

pub fn get_invitation_by_email_html(link: &str, workspace: &workspaces::Model) -> String {
    let name = match &workspace.name {
        Some(name) => name,
        None => match &workspace.company_commercial_name {
            Some(name) => name,
            None => match &workspace.company_legal_name {
                Some(name) => name,
                None => "",
            },
        },
    };

    html! {
        div style="font-family: Arial, sans-serif; background-color: #f4f4f4; text-align: center; padding: 40px;" {
            div style="max-width: 600px; background: #ffffff; padding: 20px; border-radius: 8px; box-shadow: 0 2px 4px rgba(0,0,0,0.1); margin: auto;" {
                h1 style="color: #333; font-size: 24px;" { "Vous avez été invité à rejoindre le workspace \"" (name) "\"" }
                p style="color: #555; font-size: 16px;" { "Suivez le lien ci-dessous pour rejoindre : \"" (name) "\""}
                br;
                a href=(link) style="display: inline-block; background: #007bff; color: #fff; text-decoration: none; padding: 10px 20px; border-radius: 5px; font-size: 16px; margin-top: 10px;" {
                    "Accepter l'invitation"
                }
            }
        }
    }.into_string()
}
