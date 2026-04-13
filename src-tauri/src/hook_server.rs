use axum::{extract::State, routing::post, Json, Router};
use std::collections::HashMap;
use std::sync::Arc;
use tauri::Emitter;
use tokio::sync::{oneshot, Mutex};

use crate::models::HookEvent;
use crate::session_manager::SharedSessionManager;

/// Pending blocking response channels: callback_id → oneshot sender
pub type PendingResponses = Arc<Mutex<HashMap<String, oneshot::Sender<serde_json::Value>>>>;

#[derive(Clone)]
pub struct HookServerState {
    pub app_handle: tauri::AppHandle,
    pub pending_responses: PendingResponses,
    pub session_manager: SharedSessionManager,
}

/// Async events: update session state + emit snapshot to frontend
async fn handle_async_event(
    State(state): State<HookServerState>,
    Json(event): Json<HookEvent>,
) -> Json<serde_json::Value> {
    // 1. Update session state in the manager; may return a summary if session ended
    let summary = {
        let mut mgr = state.session_manager.lock().await;
        mgr.handle_event(&event)
    };

    // 2. Emit updated session list to frontend
    let snapshot = {
        let mgr = state.session_manager.lock().await;
        mgr.snapshot()
    };
    let _ = state.app_handle.emit("hook-event", &snapshot);

    // 3. If the session just finished, emit a summary toast event
    if let Some(s) = summary {
        let _ = state.app_handle.emit("session-summary", &s);
    }

    Json(serde_json::json!({}))
}

/// Blocking events: update session state, then wait for frontend user decision
async fn handle_blocking_event(
    State(state): State<HookServerState>,
    Json(event): Json<HookEvent>,
) -> Json<serde_json::Value> {
    let callback_id = uuid::Uuid::new_v4().to_string();
    eprintln!("[VibeBar] blocking event received: {:?} callback_id={}", event.hook_event_name, callback_id);

    // 1. Register the oneshot channel
    let (tx, rx) = oneshot::channel::<serde_json::Value>();
    {
        let mut pending = state.pending_responses.lock().await;
        pending.insert(callback_id.clone(), tx);
        eprintln!("[VibeBar] pending_responses count after insert: {}", pending.len());
    }

    // 2. Update session state (marks session as WaitingApproval)
    {
        let mut mgr = state.session_manager.lock().await;
        mgr.handle_blocking_event(&event, callback_id.clone());
    }

    // 3. Emit to frontend with the full sessions snapshot (includes the pending interaction)
    let snapshot = {
        let mgr = state.session_manager.lock().await;
        mgr.snapshot()
    };
    let _ = state.app_handle.emit("blocking-event", &snapshot);

    // 4. Wait up to 600s for user decision
    eprintln!("[VibeBar] waiting for user decision on callback_id={}...", callback_id);
    match tokio::time::timeout(std::time::Duration::from_secs(600), rx).await {
        Ok(Ok(response)) => {
            eprintln!("[VibeBar] ✅ Got response for callback_id={}: {}", callback_id, response);
            Json(response)
        }
        Ok(Err(e)) => {
            eprintln!("[VibeBar] ❌ Channel closed for callback_id={}: {}", callback_id, e);
            let mut pending = state.pending_responses.lock().await;
            pending.remove(&callback_id);
            Json(serde_json::json!({}))
        }
        Err(_) => {
            // Timeout
            eprintln!("[VibeBar] ⏰ Timeout for callback_id={}", callback_id);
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
        // Unified async endpoint used by the vibebar-hook script for all non-blocking events
        .route("/hooks/async", post(handle_async_event))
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
