//! Публичная клиентская конфигурация: фиче-флаги + настройки отображения (без секретов).
use axum::Json;
use axum::extract::State;
use serde::Serialize;

use airegistry_kernel::AppState;

/// Публичные значения для фронта (флаги + редактируемые в админке ссылка/контакты).
#[derive(Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ClientConfig {
    /// Включена ли проверка доступности ссылок (кнопка «Проверить ссылки»).
    pub link_check: bool,
    /// Демо-режим: есть демо-аккаунты (показывать кнопки демо-входа). В проде false.
    pub demo: bool,
    /// Версия платформы (из Cargo) — показывается в админке.
    pub version: String,
    /// Ссылка на инструкции (footer + страница помощи).
    pub instructions_url: String,
    /// Почта поддержки (страница помощи).
    pub support_email: String,
    /// Телефон поддержки (пусто — не показывать).
    pub support_phone: String,
    /// Внутренний телефон поддержки (пусто — не показывать).
    pub support_ext: String,
    /// Идентификаторы включённых плагинов платформы. Фронт регистрирует
    /// маршруты/меню только для перечисленных (выключенные разделы скрыты).
    pub plugins: Vec<String>,
}

const DEFAULT_INSTRUCTIONS_URL: &str = "https://disk.360.yandex.ru/d/VXVmLni4PJvEZw";
const DEFAULT_SUPPORT_EMAIL: &str = "sraskutin@hse.ru";

/// Клиентские настройки (публично, без секретов).
#[utoipa::path(
    get, path = "/api/v1/config", tag = "setup",
    responses((status = 200, body = ClientConfig, description = "Клиентские настройки/фиче-флаги"))
)]
pub async fn client_config(State(state): State<AppState>) -> Json<ClientConfig> {
    let s = airegistry_plugin_settings::effective_settings(&state)
        .await
        .unwrap_or_default();
    let or = |v: &str, d: &str| {
        let t = v.trim();
        if t.is_empty() {
            d.to_string()
        } else {
            t.to_string()
        }
    };
    Json(ClientConfig {
        link_check: airegistry_kernel::linkcheck::enabled(),
        demo: airegistry_kernel::platform::demo_data(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        instructions_url: or(&s.instructions_url, DEFAULT_INSTRUCTIONS_URL),
        support_email: or(&s.support_email, DEFAULT_SUPPORT_EMAIL),
        support_phone: s.support_phone.trim().to_string(),
        support_ext: s.support_ext.trim().to_string(),
        plugins: airegistry_kernel::plugin::enabled_ids(),
    })
}
