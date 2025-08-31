use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(EmailInvitation::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(EmailInvitation::Id)
                            .string_len(255)
                            .not_null()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(EmailInvitation::Email)
                            .string_len(255)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(EmailInvitation::WorkspaceId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(EmailInvitation::WorkspaceRoleId)
                            .integer()
                            .null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_email_invitation_workspace")
                            .from(EmailInvitation::Table, EmailInvitation::WorkspaceId)
                            .to(Workspaces::Table, Workspaces::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_email_invitation_workspace_role")
                            .from(EmailInvitation::Table, EmailInvitation::WorkspaceRoleId)
                            .to(WorkspacesRoles::Table, WorkspacesRoles::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(EmailInvitation::Table).to_owned())
            .await
    }
}

#[derive(Iden)]
enum EmailInvitation {
    Table,
    Id,
    Email,
    WorkspaceId,
    WorkspaceRoleId,
}

#[derive(Iden)]
enum Workspaces {
    Table,
    Id,
}

#[derive(Iden)]
enum WorkspacesRoles {
    Table,
    Id,
}
