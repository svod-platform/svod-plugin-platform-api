//! Public client configuration: feature flags and display settings (no secrets).
use axum::Json;
use axum::extract::State;
use serde::Serialize;

use svod_kernel::AppState;

/// Public values for the frontend (flags and admin-editable link/contact details).
#[derive(Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ClientConfig {
    /// Whether link availability checks are enabled (the “Check links” button).
    pub link_check: bool,
    /// Demo mode: demo accounts are available (show demo login buttons). False in production.
    pub demo: bool,
    /// Platform version (from Cargo), shown in the admin UI.
    pub version: String,
    /// Link to instructions (footer and help page).
    pub instructions_url: String,
    /// Support email (help page).
    pub support_email: String,
    /// Support phone number (empty means do not show).
    pub support_phone: String,
    /// Internal support phone number (empty means do not show).
    pub support_ext: String,
    /// Identifiers of enabled platform plugins. The frontend registers routes and menus only for
    /// those listed (disabled sections are hidden).
    pub plugins: Vec<String>,
}

// Before initial configuration, the instructions URL and support email can be set through
// environment variables. There are no shared defaults.

/// Fallback value from the environment. Empty means there is nothing to show; the client displays
/// the item as unavailable instead of a dead link.
fn env_default(name: &str) -> String {
    svod_kernel::config::str_var(name).unwrap_or_default()
}

/// Client settings (public, no secrets).
#[utoipa::path(
    get, path = "/api/v1/config", tag = "setup",
    responses((status = 200, body = ClientConfig, description = "Client settings/feature flags"))
)]
pub async fn client_config(State(state): State<AppState>) -> Json<ClientConfig> {
    // Settings come from the registry snapshot, not from a call to another plugin.
    let s = svod_kernel::settings_snapshot::current(&state);
    let or = |v: &str, d: &str| {
        let t = v.trim();
        if t.is_empty() {
            d.to_string()
        } else {
            t.to_string()
        }
    };
    Json(ClientConfig {
        link_check: svod_kernel::linkcheck::enabled(&state),
        demo: state.demo_data(),
        // The PRODUCT version, not this plugin's version: it's easy to confuse them, causing the UI
        // to show the platform version instead of the application's version.
        version: state
            .get::<svod_kernel::product::ProductInfo>()
            .map(|p| p.version.to_string())
            .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string()),
        instructions_url: or(&s.instructions_url, &env_default("INSTRUCTIONS_URL")),
        support_email: or(&s.support_email, &env_default("SUPPORT_EMAIL")),
        support_phone: s.support_phone.trim().to_string(),
        support_ext: s.support_ext.trim().to_string(),
        plugins: state.enabled_plugins(),
    })
}
