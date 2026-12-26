//! Схему регистрирует приложение. Маршрут `/schema` доступен и без модуля каталога.
use axum::Json;

use svod_kernel::domain::schema::ObjectSchema;

use svod_kernel::error::{ApiResult, AppError};

#[utoipa::path(
    get, path = "/api/v1/schema", tag = "schema",
    description = "Схема полей объекта продукта: типы объектов и дескрипторы полей \
                   версии (имя/тип/группа/обязательность/переводимость/метки). Фронт \
                   строит по ней форму карточки.",
    responses((status = 200, body = ObjectSchema), (status = 404))
)]
pub async fn get_schema(
    axum::extract::State(state): axum::extract::State<svod_kernel::AppState>,
) -> ApiResult<Json<ObjectSchema>> {
    // Читаем схему из реестра текущего приложения.
    state
        .get::<ObjectSchema>()
        .map(|s| Json((*s).clone()))
        .ok_or(AppError::NotFound)
}
