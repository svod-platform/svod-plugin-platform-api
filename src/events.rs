//! Журнал аудита, очередь модерации, справочные данные, поток событий (SSE).
use std::convert::Infallible;

use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use futures_core::Stream;
use tokio_stream::{StreamExt, wrappers::BroadcastStream};

use airegistry_kernel::error::{ApiResult, AppError};
use airegistry_kernel::session::CurrentUser;

/// Поток live-обновлений (SSE). Только для авторизованных (гость — 401).
pub async fn events_stream(
    CurrentUser(user): CurrentUser,
) -> ApiResult<Sse<impl Stream<Item = Result<SseEvent, Infallible>>>> {
    if user.role.is_guest() {
        return Err(AppError::Unauthorized);
    }
    let rx = airegistry_kernel::events::subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|res| {
        // Пропущенные из-за переполнения (Lagged) и несериализуемые события молча
        // отбрасываем — поток не должен падать из-за одного проблемного события.
        let ev = res.ok()?;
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
