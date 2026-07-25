//! Схема объекта продукта — ПЛАТФОРМЕННЫЙ эндпоинт.
//!
//! Раньше жил в плагине каталога, из-за чего у продукта без каталога (Репозиторий)
//! отдавал 404, хотя схему регистрирует любой продукт. Схема — дело платформы,
//! поэтому эндпоинт в оболочке.
use axum::Json;

use airegistry_kernel::domain::schema::ObjectSchema;

use airegistry_kernel::error::{ApiResult, AppError};

#[utoipa::path(
    get, path = "/api/v1/schema", tag = "schema",
    description = "Схема полей объекта продукта: типы объектов и дескрипторы полей \
                   версии (имя/тип/группа/обязательность/переводимость/метки). Фронт \
                   строит по ней форму карточки.",
    responses((status = 200, body = ObjectSchema), (status = 404))
)]
pub async fn get_schema() -> ApiResult<Json<ObjectSchema>> {
    airegistry_kernel::domain::schema::schema()
        .cloned()
        .map(Json)
        .ok_or(AppError::NotFound)
}
