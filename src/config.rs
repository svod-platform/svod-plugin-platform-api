//! Публичная клиентская конфигурация: фиче-флаги + настройки отображения (без секретов).
use axum::Json;
use axum::extract::State;
use serde::Serialize;

use svod_kernel::AppState;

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

// Ссылку на инструкции и почту поддержки платформа за продукт не придумывает.
// Раньше здесь стояли значения Реестра, и поднятый на той же платформе
// Репозиторий отправлял своих пользователей на чужой диск и к чужому человеку.
// Если продукт хочет запасное значение до того, как настройки заполнят через
// администрирование, он задаёт его переменной окружения.

/// Запасное значение из окружения. Пусто — значит нечего показывать, и клиент
/// покажет пункт недоступным вместо ссылки в никуда.
fn env_default(name: &str) -> String {
    svod_kernel::config::str_var(name).unwrap_or_default()
}

/// Клиентские настройки (публично, без секретов).
#[utoipa::path(
    get, path = "/api/v1/config", tag = "setup",
    responses((status = 200, body = ClientConfig, description = "Клиентские настройки/фиче-флаги"))
)]
pub async fn client_config(State(state): State<AppState>) -> Json<ClientConfig> {
    // Настройки — из снимка в реестре, а не вызовом в чужой плагин.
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
        // Версия ПРОДУКТА, а не этого плагина: их легко перепутать, и тогда
        // интерфейс показывает версию платформы вместо версии приложения.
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
