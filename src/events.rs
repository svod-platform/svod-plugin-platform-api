//! Журнал аудита, очередь модерации, справочные данные, поток событий (SSE).
use std::convert::Infallible;

use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use futures_core::Stream;
use tokio_stream::{StreamExt, wrappers::BroadcastStream};

use svod_kernel::error::{ApiResult, AppError};
use svod_kernel::session::CurrentUser;

/// Поток live-обновлений (SSE). Только для авторизованных (гость — 401).
pub async fn events_stream(
    axum::extract::State(state): axum::extract::State<svod_kernel::AppState>,
    CurrentUser(user): CurrentUser,
) -> ApiResult<Sse<impl Stream<Item = Result<SseEvent, Infallible>>>> {
    if user.is_guest() {
        return Err(AppError::Unauthorized);
    }
    // Шина — служба ЭТОГО приложения: раньше канал был общим на процесс, и
    // подписчик одного продукта получал события другого.
    let rx = state
        .get::<dyn svod_kernel::events::EventBus>()
        .ok_or(AppError::NotFound)?
        .subscribe();
    // Кому это событие. Адресное (audience_users непусто) уходит только своим:
    // раньше поток отдавал КАЖДОМУ авторизованному всё, что проходит по шине, —
    // включая пути и идентификаторы задач из проектов, которых он не видит.
    // Гейт видимости соблюдают REST-ручки, а здесь он обходился.
    let me = user.sub.clone();
    let stream = BroadcastStream::new(rx).filter_map(move |res| {
        let me = me.clone();
        // Пропущенные из-за переполнения (Lagged) и несериализуемые события молча
        // отбрасываем — поток не должен падать из-за одного проблемного события.
        let ev = res.ok()?;
        if !addressed_to(&ev, &me) {
            return None;
        }
        match SseEvent::default().json_data(ev) {
            Ok(sse) => Some(Ok(sse)),
            Err(e) => {
                tracing::warn!("SSE: не удалось сериализовать событие: {e}");
                None
            }
        }
    });
    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}

/// Кому предназначено событие. Пустой список адресатов — общее событие
/// («что-то изменилось»), его видят все авторизованные. Непустой — личное
/// (уведомление), и получить его должен только адресат.
fn addressed_to(ev: &svod_kernel::events::Event, me: &str) -> bool {
    ev.audience_users.is_empty() || ev.audience_users.iter().any(|u| u == me)
}

#[cfg(test)]
mod tests {
    use super::addressed_to;
    use svod_kernel::events::Event;

    fn ev(audience: &[&str]) -> Event {
        let mut e = Event::broadcast(
            "notification",
            Default::default(),
            "mention".into(),
            "текст".into(),
            "кто-то".into(),
            "сейчас".into(),
        );
        e.audience_users = audience.iter().map(|s| s.to_string()).collect();
        e
    }

    /// Личное событие видит только адресат. Раньше поток отдавал каждому
    /// авторизованному всё подряд, включая пути и идентификаторы задач из
    /// проектов, которых он не видит.
    #[test]
    fn private_event_is_hidden_from_other_users() {
        let e = ev(&["badlord", "doster"]);
        assert!(addressed_to(&e, "badlord"), "адресату — уходит");
        assert!(addressed_to(&e, "doster"), "второму адресату тоже");
        assert!(!addressed_to(&e, "чужой"), "постороннему — нет");
    }

    /// Общие события («что-то изменилось») по-прежнему видят все: на них
    /// держатся живые обновления интерфейса.
    #[test]
    fn public_event_is_visible_to_everyone() {
        let e = ev(&[]);
        assert!(addressed_to(&e, "badlord"));
        assert!(addressed_to(&e, "кто-угодно"));
    }
}
