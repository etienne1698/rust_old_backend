pub use sea_orm_migration::prelude::*;

mod m20220101_000001_init_db;
mod m20250220_173740_bookings_participants_fields;
mod m20250222_143818_create_email_verification;
mod m20250222_144751_add_confirmed_to_user;
mod m20250222_231926_booking_created_at;
mod m20250306_222132_add_reset_pwd_id_to_user;
mod m20250307_161034_ad_workspace_fields;
mod m20250307_194410_create_email_invite;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20220101_000001_init_db::Migration),
            Box::new(m20250220_173740_bookings_participants_fields::Migration),
            Box::new(m20250222_143818_create_email_verification::Migration),
            Box::new(m20250222_144751_add_confirmed_to_user::Migration),
            Box::new(m20250222_231926_booking_created_at::Migration),
            Box::new(m20250306_222132_add_reset_pwd_id_to_user::Migration),
            Box::new(m20250307_161034_ad_workspace_fields::Migration),
            Box::new(m20250307_194410_create_email_invite::Migration),
        ]
    }
}
