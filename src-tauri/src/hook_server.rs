use axum::{extract::State, routing::post, Json, Router};
use std::collections::HashMap;
use std::sync::Arc;
use tauri::Emitter;
use tokio::sync::{oneshot, Mutex};

use crate::models::HookEvent;

/// Pending blocking response channels: callback_id → oneshot sender
pub type PendingResponses = Arc<Mutex<HashMap<String, oneshot::Sender<serde_json::Value>>>>;

#[derive(Clone)]
pub struct HookServerState {
    pub app_handle: tauri::AppHandle,
    pub pending_responses: PendingResponses,
}

/// Async events: immediately emit to frontend, return {}
async fn handle_async_event(
    State(state): State<HookServerState>,
    Json(event): Json<HookEvent>,
) -> Json<serde_json::Value> {
    let _ = state.app_handle.emit("hook-event", &event);
    Json(serde_json::json!({}))
}

/// Blocking events: wait for frontend user decision before returning
async fn handle_blocking_event(
    State(state): State<HookServerState>,
    Json(event): Json<HookEvent>,
) -> Json<serde_json::Value> {
    let callback_id = uuid::Uuid::new_v4().to_string();

    let (tx, rx) = oneshot::channel::<serde_json::Value>();
    {
        let mut pending = state.pending_responses.lock().await;
        pending.insert(callback_id.clone(), tx);
    }

    // Emit to frontend with callback_id for routing the response back
    let _ = state.app_handle.emit(
        "blocking-event",
        &serde_json::json!({
            "callback_id": callback_id,
            "event": event,
        }),
    );

    // Wait up to 600s for user decision
    match tokio::time::timeout(std::time::Duration::from_secs(600), rx).await {
        Ok(Ok(response)) => Json(response),
        _ => {
            // Timeout or channel closed — clean up and return empty (Claude Code falls back to terminal)
            let mut pending = state.pending_responses.lock().await;
            pending.remove(&callback_id);
            Json(serde_json::json!({}))
        }
    }
}

pub fn build_router(state: HookServerState) -> Router {
    Router::new()
        .route("/hooks/session-start", post(handle_async_event))
        .route("/hooks/notification", post(handle_async_event))
        .route("/hooks/stop", post(handle_async_event))
        .route("/hooks/session-end", post(handle_async_event))
        .route("/hooks/blocking", post(handle_blocking_event))
        .with_state(state)
}

pub async fn start_server(
    state: HookServerState,
    port: u16,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let app = build_router(state);
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{}", port)).await?;
    println!("[VibeBar] Hook server listening on port {}", port);
    axum::serve(listener, app).await?;
    Ok(())
}
