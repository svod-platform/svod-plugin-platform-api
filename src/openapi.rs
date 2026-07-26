//! Описание поверхности платформенных эндпоинтов.
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    // Раздел спеки описывает тот, чьи это маршруты: хост не должен знать
    // названия чужих разделов.
    tags(
        (name = "schema", description = "Схема полей объекта продукта (для динамической формы)"),
    ),
    // Поток live-обновлений (SSE) в спеку не входит: у него нет тела ответа,
    // описываемого схемой, — как и раньше в оболочке.
    paths(
        crate::config::client_config,
        crate::schema::get_schema,
    ),
    components(schemas(airegistry_kernel::domain::schema::ObjectSchema))
)]
pub struct PluginApi;
