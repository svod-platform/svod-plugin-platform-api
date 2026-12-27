//! Platform Endpoints plugin.
//!
//! Shared product routes:
//! - `/config` — what is enabled and the installation name (the SPA uses it to build the menu);
//! - `/schema` — the product object field definitions (used to build the form).
pub mod config;
pub mod openapi;
pub mod schema;

use axum::routing::get;

use svod_kernel::AppState;
use svod_kernel::plugin::{Plugin, PluginManifest};

/// Platform Endpoints plugin.
pub struct PlatformApiPlugin;

impl Plugin for PlatformApiPlugin {
    fn manifest(&self) -> PluginManifest {
        PluginManifest {
            id: "platform-api",
            version: env!("CARGO_PKG_VERSION"),
            kernel: "0.4",
            name: "Platform endpoints",
            deps: &[],
            default_enabled: true,
            requires: &[],
            provides: &[],
            features: &["config", "schema"],
        }
    }

    fn openapi(&self) -> Option<utoipa::openapi::OpenApi> {
        Some(<openapi::PluginApi as utoipa::OpenApi>::openapi())
    }

    fn routes(&self) -> axum::Router<AppState> {
        axum::Router::new()
            .route("/config", get(config::client_config))
            .route("/schema", get(schema::get_schema))
    }
}
