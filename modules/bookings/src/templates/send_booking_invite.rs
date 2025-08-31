use maud::html;

use crate::bookings_dto::FilledBooking;

pub fn send_booking_invite(_: &FilledBooking, url: String) -> String {
    

    html! {
        div style="font-family: Arial, sans-serif; background-color: #f4f4f4; text-align: center; padding: 40px;" {
            div style="max-width: 600px; background: #ffffff; padding: 30px; border-radius: 10px; box-shadow: 0 4px 8px rgba(0,0,0,0.1); margin: auto;" {
                
                h1 style="color: #333; font-size: 26px; margin-bottom: 10px;" { "Finalisez votre réservation dès maintenant !" }
                
                p style="color: #555; font-size: 16px; line-height: 1.5;" { 
                    "Nous sommes ravis de vous inviter à compléter votre réservation. Cliquez sur le bouton ci-dessous pour accéder à votre espace de réservation et finaliser les détails." 
                }
                
                br;
                
                a href=(url) style="display: inline-block; background: #007bff; color: #ffffff; text-decoration: none; padding: 12px 24px; border-radius: 6px; font-size: 16px; font-weight: bold; margin-top: 15px; transition: background 0.3s ease;" 
                    onmouseover="this.style.background='#0056b3';" onmouseout="this.style.background='#007bff';" {
                    "Accéder à ma réservation"
                }
                
                p style="color: #777; font-size: 14px; margin-top: 20px;" { 
                    "Si vous avez des questions, n’hésitez pas à nous contacter. À bientôt !"
                }
            }
        }
    }.into_string()
}