use quote::{format_ident, quote, ToTokens};
use ucfirst::ucfirst;

pub fn service_template(entity_str: &str) -> impl ToTokens {
    let entity_str_ucfirst = ucfirst(&entity_str);

    let entity = format_ident!("{}", entity_str.to_string());
    let entity_plural = format_ident!("{}", entity_str.to_string() + "s");
    let create_dto_request = format_ident!("Create{}RequestDTO", entity_str_ucfirst.clone());
    let update_dto_request = format_ident!("Update{}RequestDTO", entity_str_ucfirst.clone());

    let entity_dto = format_ident!("{}_dto", entity_plural.to_string());

    quote! {
        use super::#entity_dto::{#create_dto_request, #update_dto_request};

        use sea_orm::{ActiveModelTrait, ColumnTrait, QueryFilter, DatabaseConnection, EntityTrait, IntoActiveModel, Set};

        use auth::Auth;
        use common::{cache::Cache, AppResult};
        use models::*;

        pub async fn get_all(
            db: &DatabaseConnection,
            cache: &Cache,
            auth: &Auth,
        ) -> AppResult<Vec<#entity_plural::Model>> {
            let cache_key = &format!("{}_service::get_all", #entity_str);

            match cache::get(&redis_conn, cache_key).await {
                Some(cached_data) => Ok(cached_data),
                None => {
                    let #entity_plural = #entity_plural::Entity::find()
                        .filter(#entity_plural::Column::IdWorkspace.eq(auth.id_current_workspace))
                        .all(db)
                        .await?;
                    cache.set(cache_key, &#entity_plural).await;
                    Ok(#entity_plural)
                }
            }
        }

        pub async fn get_by_id(
            db: &DatabaseConnection,
            cache: &Cache,
            auth: &Auth,
            id: i32,
        ) -> AppResult<Option<#entity_plural::Model>> {
            let cache_key = &format!("{}_service::get_by_id{}", #entity_str, id);

            match cache::get(&redis_conn, cache_key).await {
                Some(cached_data) => Ok(cached_data),
                None => {
                    let mut #entity = #entity_plural::Entity::find_by_id(id)
                        .filter(#entity_plural::Column::IdWorkspace.eq(auth.id_current_workspace))
                        .all(db)
                        .await?;

                    match #entity.pop() {
                        Some(#entity) => {
                            cache.set(cache_key, &#entity).await;
                            Ok(Some(#entity))
                        },
                        _ => Ok(None),
                    }
                }
            }
        }

        pub async fn create(
            db: &DatabaseConnection,
            cache: &Cache,
            auth: &Auth,
            data: #create_dto_request,
        ) -> AppResult<#entity_plural::Model> {
            let mut data = data.into_active_model();
            data.id_workspace = Set(auth.id_current_workspace);
            let inserted = #entity_plural::Entity::insert(data)
                .exec_with_returning(db)
                .await?;
            Ok(inserted)
        }

        pub async fn update(
            db: &DatabaseConnection,
            cache: &Cache,
            auth: &Auth,
            id: i32,
            data: #update_dto_request,
        ) -> AppResult<#entity_plural::Model> {

            let data = get_by_id(db, redis_conn, auth, id).await?;
            match data {
                Some(#entity) => {
                    let mut data = #entity.into_active_model();
                    data.id = Set(id);
                    data.id_workspace = Set(auth.id_current_workspace);
                    let updated = data.update(db).await?;
                    Ok(updated)
                }
                None => Err(common::error::AppError::NotFound),
            }

        }

        pub async fn delete(
            db: &DatabaseConnection,
            cache: &Cache,
            auth: &Auth,
            id: i32,
        ) -> AppResult<bool> {
            let data = get_by_id(db, redis_conn, auth, id).await?;
            match data {
                Some(#entity) => {
                    let deleted = #entity.into_active_model().delete(db).await?;
                    Ok(deleted.rows_affected > 0)
                }
                None => Err(common::error::AppError::NotFound),
            }
        }
    }
}
