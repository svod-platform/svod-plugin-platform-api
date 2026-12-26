//! Маршруты платформы:
//! - `/config` сообщает клиенту название установки и список включённых модулей;
//! - `/schema` возвращает описание полей для формы объекта;
//! - `/events` передаёт события по SSE.
pub mod config;
pub mod events;
pub mod openapi;
pub mod schema;

use axum::routing::get;

use svod_kernel::AppState;
use svod_kernel::plugin::{Plugin, PluginManifest};

/// Плагин платформенных эндпоинтов.
pub struct PlatformApiPlugin;

impl Plugin for PlatformApiPlugin {
    fn manifest(&self) -> PluginManifest {
        PluginManifest {
            id: "platform-api",
            version: env!("CARGO_PKG_VERSION"),
            kernel: "0.4",
            name: "Платформенные эндпоинты",
            deps: &[],
            default_enabled: true,
            requires: &[],
            provides: &[],
            features: &["config", "schema", "events"],
        }
    }

    fn openapi(&self) -> Option<utoipa::openapi::OpenApi> {
        Some(<openapi::PluginApi as utoipa::OpenApi>::openapi())
    }

    fn routes(&self) -> axum::Router<AppState> {
        axum::Router::new()
            .route("/config", get(config::client_config))
            .route("/schema", get(schema::get_schema))
            .route("/events", get(events::events_stream))
    }
}
