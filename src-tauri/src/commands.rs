use crate::hook_injector;
use crate::hook_server::PendingResponses;
use crate::models::AgentSession;
use crate::screen_helper::macos;
use crate::session_manager::SharedSessionManager;
use crate::terminal_jumper;
use tauri::{Emitter, Manager};


#[tauri::command]
pub async fn get_sessions(
    session_mgr: tauri::State<'_, SharedSessionManager>,
) -> Result<Vec<AgentSession>, String> {
    let mgr = session_mgr.lock().await;
    Ok(mgr.snapshot())
}

#[tauri::command]
pub async fn resolve_interaction(
    session_id: String,
    response_json: serde_json::Value,
    app_handle: tauri::AppHandle,
    session_mgr: tauri::State<'_, SharedSessionManager>,
    pending_responses: tauri::State<'_, PendingResponses>,
) -> Result<(), String> {
    let callback_id = {
        let mut mgr = session_mgr.lock().await;
        mgr.resolve_interaction(&session_id)
    };

    if let Some(cid) = callback_id {
        let mut pending = pending_responses.lock().await;
        if let Some(tx) = pending.remove(&cid) {
            let _ = tx.send(response_json);
        }
    }

    // After resolving, emit updated snapshot so the frontend collapses the window
    let snapshot = {
        let mgr = session_mgr.lock().await;
        mgr.snapshot()
    };
    let _ = app_handle.emit("hook-event", &snapshot);

    Ok(())
}

/// Resize the main window to either notch (collapsed) or expanded size
#[tauri::command]
pub fn set_window_size(
    expanded: bool,
    app_handle: tauri::AppHandle,
) -> Result<(), String> {
    // Tauri window coordinates are top-left origin.
    // The notch pill is 180x38, expanded is 360x500.
    let (w, h) = if expanded {
        (360.0, 500.0)
    } else {
        (180.0, 38.0)
    };

    if let Some(window) = app_handle.get_webview_window("main") {
        let (sx, _sy, sw, _sh) = macos::screen_frame();
        let x = sx + (sw - w) / 2.0;
        let y = 0.0; // Top of the screen in Tauri coords

        // Always set position first so it re-centers immediately as it resizes
        window
            .set_position(tauri::Position::Logical(tauri::LogicalPosition::new(x, y)))
            .map_err(|e| e.to_string())?;
            
        window
            .set_size(tauri::Size::Logical(tauri::LogicalSize::new(w, h)))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn jump_to_terminal(
    session_id: String,
    session_mgr: tauri::State<'_, SharedSessionManager>,
) -> Result<(), String> {
    let mgr = session_mgr.lock().await;
    if let Some(session) = mgr.sessions.iter().find(|s| s.id == session_id) {
        if let Some(info) = &session.terminal_info {
            terminal_jumper::jump(info);
        }
    }
    Ok(())
}

#[tauri::command]
pub fn inject_hooks(port: u16) -> Result<(), String> {
    hook_injector::inject(port).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn uninstall_hooks() -> Result<(), String> {
    hook_injector::uninstall().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_screen_info() -> serde_json::Value {
    let (x, y, w, h) = macos::notch_frame();
    let (ex, ey, ew, eh) = macos::expanded_frame();
    serde_json::json!({
        "has_notch": macos::has_notch(),
        "notch_frame": { "x": x, "y": y, "w": w, "h": h },
        "expanded_frame": { "x": ex, "y": ey, "w": ew, "h": eh },
    })
}
