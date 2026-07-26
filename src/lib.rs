//! Плагин «Платформенные эндпоинты».
//!
//! Три вещи, которые нужны интерфейсу ЛЮБОГО продукта:
//! - `/config` — что включено и как называется установка (по нему SPA строит меню);
//! - `/schema` — описание полей объекта продукта (по нему строится форма);
//! - `/events` — поток live-обновлений (SSE).
//!
//! Раньше они лежали в оболочке продукта (`src/api`), и второй продукт зависел
//! от чужой оболочки. Теперь это обычный плагин: включён всегда, но границу
//! видно.
pub mod config;
pub mod events;
pub mod openapi;
pub mod schema;

use axum::routing::get;

use airegistry_kernel::AppState;
use airegistry_kernel::plugin::{Plugin, PluginManifest};

/// Плагин платформенных эндпоинтов.
pub struct PlatformApiPlugin;

impl Plugin for PlatformApiPlugin {
    fn manifest(&self) -> PluginManifest {
        PluginManifest {
            id: "platform-api",
            version: env!("CARGO_PKG_VERSION"),
            kernel: ">=0.1, <0.2",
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
