use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::stream::Stream;
use serde_json::json;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

use crate::manager::{AppEvent, AppManager};

pub async fn sse_handler(
    State(mgr): State<Arc<AppManager>>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let rx = mgr.events.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|res| match res {
        Ok(AppEvent::TvUpdated { tv_id }) => {
            let ev = Event::default()
                .event("tv_updated")
                .data(json!({ "tv_id": tv_id }).to_string());
            Some(Ok(ev))
        }
        Ok(AppEvent::CatalogUpdated) => {
            let ev = Event::default().event("catalog_updated").data("{}");
            Some(Ok(ev))
        }
        Err(_) => None,
    });

    Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(20)))
}
