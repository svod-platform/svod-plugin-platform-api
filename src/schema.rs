//! The application registers the schema. The `/schema` route is available even without the catalog
//! module.
use axum::Json;

use svod_kernel::domain::schema::ObjectSchema;

use svod_kernel::error::{ApiResult, AppError};

#[utoipa::path(
    get, path = "/api/v1/schema", tag = "schema",
    description = "Object types and field descriptors for version forms: names, types, groups, required fields, translation rules and labels.",
    responses((status = 200, body = ObjectSchema), (status = 404))
)]
pub async fn get_schema(
    axum::extract::State(state): axum::extract::State<svod_kernel::AppState>,
) -> ApiResult<Json<ObjectSchema>> {
    // Read the schema from the current application's registry.
    state
        .get::<ObjectSchema>()
        .map(|s| Json((*s).clone()))
        .ok_or(AppError::NotFound)
}
