use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Workspaces::Table)
                    .add_column(
                        ColumnDef::new(Workspaces::CompanyCommercialName)
                            .string()
                            .null(),
                    )
                    .add_column(ColumnDef::new(Workspaces::CompanyPhone).string().null())
                    .add_column(ColumnDef::new(Workspaces::CompanyEmail).string().null())
                    .add_column(ColumnDef::new(Workspaces::CompanyWebsite).string().null())
                    .add_column(ColumnDef::new(Workspaces::CompanyLegalName).string().null())
                    .add_column(ColumnDef::new(Workspaces::CompanySiren).string().null())
                    .add_column(ColumnDef::new(Workspaces::CompanyAddress).string().null())
                    .add_column(ColumnDef::new(Workspaces::CompanyZipcode).string().null())
                    .add_column(ColumnDef::new(Workspaces::CompanyCity).string().null())
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Workspaces::Table)
                    .drop_column(Workspaces::CompanyCommercialName)
                    .drop_column(Workspaces::CompanyPhone)
                    .drop_column(Workspaces::CompanyEmail)
                    .drop_column(Workspaces::CompanyWebsite)
                    .drop_column(Workspaces::CompanyLegalName)
                    .drop_column(Workspaces::CompanySiren)
                    .drop_column(Workspaces::CompanyAddress)
                    .drop_column(Workspaces::CompanyZipcode)
                    .drop_column(Workspaces::CompanyCity)
                    .to_owned(),
            )
            .await
    }
}

#[derive(Iden)]
enum Workspaces {
    Table,
    CompanyCommercialName,
    CompanyPhone,
    CompanyEmail,
    CompanyWebsite,
    CompanyLegalName,
    CompanySiren,
    CompanyAddress,
    CompanyZipcode,
    CompanyCity,
}
