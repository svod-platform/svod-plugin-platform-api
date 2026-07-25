//! Описание поверхности платформенных эндпоинтов.
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    // Поток live-обновлений (SSE) в спеку не входит: у него нет тела ответа,
    // описываемого схемой, — как и раньше в оболочке.
    paths(
        crate::config::client_config,
        crate::schema::get_schema,
    ),
    components(schemas(airegistry_kernel::domain::schema::ObjectSchema))
)]
pub struct PluginApi;
