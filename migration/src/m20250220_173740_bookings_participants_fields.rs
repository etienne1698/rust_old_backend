use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Products::Table)
                    .add_column(
                        ColumnDef::new(Products::FieldFirstname)
                            .enumeration(
                                Alias::new("firstname"),
                                [
                                    Alias::new("NotAsked"),
                                    Alias::new("Optional"),
                                    Alias::new("Required"),
                                ],
                            )
                            .not_null(),
                    )
                    .add_column(
                        ColumnDef::new(Products::FieldLastname)
                            .enumeration(
                                FieldStatus::Table,
                                [
                                    Alias::new("NotAsked"),
                                    Alias::new("Optional"),
                                    Alias::new("Required"),
                                ],
                            )
                            .not_null(),
                    )
                    .add_column(
                        ColumnDef::new(Products::FieldWeight)
                            .enumeration(
                                FieldStatus::Table,
                                [
                                    Alias::new("NotAsked"),
                                    Alias::new("Optional"),
                                    Alias::new("Required"),
                                ],
                            )
                            .not_null(),
                    )
                    .add_column(
                        ColumnDef::new(Products::FieldHeight)
                            .enumeration(
                                FieldStatus::Table,
                                [
                                    Alias::new("NotAsked"),
                                    Alias::new("Optional"),
                                    Alias::new("Required"),
                                ],
                            )
                            .not_null(),
                    )
                    .add_column(
                        ColumnDef::new(Products::FieldAge)
                            .enumeration(
                                FieldStatus::Table,
                                [
                                    Alias::new("NotAsked"),
                                    Alias::new("Optional"),
                                    Alias::new("Required"),
                                ],
                            )
                            .not_null(),
                    )
                    .add_column(
                        ColumnDef::new(Products::FieldEmail)
                            .enumeration(
                                FieldStatus::Table,
                                [
                                    Alias::new("NotAsked"),
                                    Alias::new("Optional"),
                                    Alias::new("Required"),
                                ],
                            )
                            .not_null(),
                    )
                    .add_column(
                        ColumnDef::new(Products::FieldPhone)
                            .enumeration(
                                FieldStatus::Table,
                                [
                                    Alias::new("NotAsked"),
                                    Alias::new("Optional"),
                                    Alias::new("Required"),
                                ],
                            )
                            .not_null(),
                    )
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Products::Table)
                    .drop_column(Products::FieldFirstname)
                    .drop_column(Products::FieldLastname)
                    .drop_column(Products::FieldWeight)
                    .drop_column(Products::FieldHeight)
                    .drop_column(Products::FieldAge)
                    .drop_column(Products::FieldEmail)
                    .drop_column(Products::FieldPhone)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }
}

#[derive(Iden)]
pub enum Products {
    Table,
    FieldFirstname,
    FieldLastname,
    FieldWeight,
    FieldHeight,
    FieldAge,
    FieldEmail,
    FieldPhone,
}

#[derive(Iden)]
pub enum FieldStatus {
    Table,
}
