//! Description of the platform endpoints surface.
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    // A spec section describes whose routes they are; the host should not need to know the names of
    // other sections.
    tags(
        (name = "schema", description = "Product object field schema (for the dynamic form)"),
    ),
    paths(
        crate::config::client_config,
        crate::schema::get_schema,
    ),
    components(schemas(svod_kernel::domain::schema::ObjectSchema))
)]
pub struct PluginApi;
