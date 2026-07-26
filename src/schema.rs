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
pub async fn get_schema(
    axum::extract::State(state): axum::extract::State<airegistry_kernel::AppState>,
) -> ApiResult<Json<ObjectSchema>> {
    // Схема — служба реестра: её кладёт туда продукт. Раньше бралась из
    // глобала, из-за чего в одном процессе мог жить только один продукт.
    state
        .get::<ObjectSchema>()
        .map(|s| Json((*s).clone()))
        .ok_or(AppError::NotFound)
}
