use crate::cost_tracker;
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
    eprintln!("[VibeBar] resolve_interaction called for session: {}", session_id);
    eprintln!("[VibeBar] response_json: {}", response_json);

    let pending_opt = {
        let mut mgr = session_mgr.lock().await;
        mgr.resolve_interaction(&session_id)
    };

    if let Some(pending) = pending_opt {
        if let Some(cid) = pending.callback_id {
            eprintln!("[VibeBar] Found callback_id: {}", cid);
            let mut pending_resp = pending_responses.lock().await;
            if let Some(tx) = pending_resp.remove(&cid) {
                eprintln!("[VibeBar] Sending response via channel...");
                let _ = tx.send(response_json.clone());
            } else {
                eprintln!("[VibeBar] ERROR: No oneshot channel found for callback_id");
            }
        }
        
        // Log action
        let behavior = response_json.get("behavior").and_then(|v| v.as_str()).unwrap_or("unknown");
        let tool_name = pending.event.tool_name.unwrap_or_else(|| "UnknownTool".to_string());
        let tool_input = pending.event.tool_input.map(|v| serde_json::to_string(&v).unwrap_or_default()).unwrap_or_default();
        let log_line = format!(
            "[{}] SESSION:{} ACTION:{} TOOL:{} INPUT:{}\n",
            chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
            session_id,
            behavior.to_uppercase(),
            tool_name,
            tool_input
        );
        
        let log_path = dirs::home_dir()
            .unwrap_or_default()
            .join(".claude/agentbar_permissions.log");
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(log_path) {
            use std::io::Write;
            let _ = file.write_all(log_line.as_bytes());
        }
    } else {
        eprintln!("[VibeBar] ERROR: Session manager did not return a pending interaction. Maybe session no longer pending?");
    }

    // After resolving, emit updated snapshot so the frontend collapses the window
    let snapshot = {
        let mgr = session_mgr.lock().await;
        mgr.snapshot()
    };
    let _ = app_handle.emit("hook-event", &snapshot);

    Ok(())
}

/// Resize the main window to Dynamic Island collapsed or expanded state.
/// Preserves the current horizontal CENTER of the island so the bar
/// stays wherever the user dragged it.
#[tauri::command]
pub fn set_window_size(
    app_state: String, // "idle", "running", "expanded"
    app_handle: tauri::AppHandle,
) -> Result<(), String> {
    let base_width = get_bar_width();
    let idle_width = (base_width * 0.6).clamp(180.0, 260.0);
    
    let (w, h) = match app_state.as_str() {
        "idle" => (idle_width, 52.0),
        "running" => (base_width.max(340.0), 52.0),
        "expanded" => (base_width.max(340.0), 524.0),
        _ => (idle_width, 52.0),
    };

    eprintln!("[VibeBar] set_window_size state={} w={} h={}", app_state, w, h);

    if let Some(window) = app_handle.get_webview_window("main") {
        // Compute the current logical center-x of the window to preserve position
        let scale = window.scale_factor().unwrap_or(2.0);
        let current_cx = window
            .outer_position()
            .ok()
            .and_then(|pos| {
                window.inner_size().ok().map(|sz| {
                    pos.x as f64 / scale + sz.width as f64 / scale / 2.0
                })
            })
            .unwrap_or_else(|| {
                // fallback: use screen center
                let (sx, _, sw, _) = macos::screen_frame();
                sx + sw / 2.0
            });

        let x = current_cx - w / 2.0;

        window
            .set_position(tauri::Position::Logical(tauri::LogicalPosition::new(x, 0.0)))
            .map_err(|e| e.to_string())?;
        window
            .set_size(tauri::Size::Logical(tauri::LogicalSize::new(w, h)))
            .map_err(|e| e.to_string())?;
        window
            .set_position(tauri::Position::Logical(tauri::LogicalPosition::new(x, 0.0)))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Persist the current window x position (physical coords from Tauri move event)
#[tauri::command]
pub fn save_position(x: i32, _y: i32, app_handle: tauri::AppHandle) -> Result<(), String> {
    // Convert physical px to logical pts via scale_factor
    let logical_x = if let Some(win) = app_handle.get_webview_window("main") {
        let scale = win.scale_factor().unwrap_or(2.0);
        x as f64 / scale
    } else {
        x as f64
    };
    let path = config_path();
    let mut config: serde_json::Value =
        std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| serde_json::json!({}));
    config["island_x"] = serde_json::json!(logical_x);
    std::fs::write(&path, config.to_string()).map_err(|e| e.to_string())
}

/// Move the bar to a fractional horizontal position (0.0 = left edge, 1.0 = right edge).
/// Saves x_percent to config so it's restored on next launch.
#[tauri::command]
pub fn set_bar_position(x_percent: f64, app_handle: tauri::AppHandle) -> Result<(), String> {
    let x_percent = x_percent.clamp(0.0, 1.0);

    if let Some(window) = app_handle.get_webview_window("main") {
        let scale = window.scale_factor().unwrap_or(2.0);
        // Get the current window width to derive pill width
        let win_w = window
            .inner_size()
            .map(|s| s.width as f64 / scale)
            .unwrap_or(236.0);

        // Compute screen extents from current monitor
        let (screen_x, screen_w) = window
            .current_monitor()
            .ok()
            .flatten()
            .map(|m| {
                let s = m.scale_factor();
                (m.position().x as f64 / s, m.size().width as f64 / s)
            })
            .unwrap_or_else(|| {
                let (sx, _, sw, _) = macos::screen_frame();
                (sx, sw)
            });

        // x_percent=0 → left edge, x_percent=1 → right edge (both clamped so pill stays on screen)
        let max_x = screen_x + screen_w - win_w;
        let x = screen_x + x_percent * (screen_w - win_w);
        let x = x.clamp(screen_x, max_x);

        window
            .set_position(tauri::Position::Logical(tauri::LogicalPosition::new(x, 0.0)))
            .map_err(|e| e.to_string())?;

        // Persist as both island_x and x_percent so both restore paths work
        let path = config_path();
        let mut config: serde_json::Value =
            std::fs::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_else(|| serde_json::json!({}));
        config["island_x"] = serde_json::json!(x);
        config["x_percent"] = serde_json::json!(x_percent);
        std::fs::write(&path, config.to_string()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Read the current bar x_percent (0.0–1.0) from config.
#[tauri::command]
pub fn get_bar_position() -> f64 {
    let path = config_path();
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v["x_percent"].as_f64())
        .unwrap_or(0.5) // default: center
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

#[tauri::command]
pub async fn read_transcript(session_id: String) -> Result<Vec<serde_json::Value>, String> {
    let projects_dir = dirs::home_dir()
        .unwrap_or_default()
        .join(".claude/projects");
    
    // In Claude Code 2.1+, transcripts are in ~/.claude/projects/<safe-cwd-name>/<session_id>.jsonl
    let mut found_path = None;
    if let Ok(entries) = std::fs::read_dir(&projects_dir) {
        for entry in entries.filter_map(Result::ok) {
            let possible_file = entry.path().join(format!("{}.jsonl", session_id));
            if possible_file.exists() {
                found_path = Some(possible_file);
                break;
            }
        }
    }
    
    if let Some(path) = found_path {
        let content = std::fs::read_to_string(&path).unwrap_or_default();
        let lines: Vec<serde_json::Value> = content
            .lines()
            .rev()
            .take(20) // Only send the last 20 events to avoid payload overhead
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect();
            
        // Reverse them back to chronological order
        let mut ordered = lines;
        ordered.reverse();
        Ok(ordered)
    } else {
        Ok(vec![])
    }
}

/// Path to the agentbar config file
fn config_path() -> std::path::PathBuf {
    dirs::home_dir()
        .unwrap_or_default()
        .join(".agentbar/config.json")
}

#[tauri::command]
pub fn get_theme() -> String {
    let path = config_path();
    if let Ok(content) = std::fs::read_to_string(&path) {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(t) = json["theme"].as_str() {
                return t.to_string();
            }
        }
    }
    // Default theme
    "retro".to_string()
}

#[tauri::command]
pub fn set_theme(theme: String, app_handle: tauri::AppHandle) -> Result<(), String> {
    use tauri::Emitter;
    let path = config_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    // Merge into existing config instead of overwriting
    let mut config: serde_json::Value =
        std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| serde_json::json!({}));
    config["theme"] = serde_json::json!(theme);
    std::fs::write(&path, config.to_string()).map_err(|e| e.to_string())?;
    let _ = app_handle.emit("theme-changed", &theme);
    Ok(())
}

/// Get idle bar opacity (0.0–1.0). Default: 0.08
#[tauri::command]
pub fn get_idle_opacity() -> f64 {
    let path = config_path();
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v["idle_opacity"].as_f64())
        .unwrap_or(0.08)
}

/// Set idle bar opacity and notify the bar window in real time.
#[tauri::command]
pub fn set_idle_opacity(opacity: f64, app_handle: tauri::AppHandle) -> Result<(), String> {
    use tauri::Emitter;
    let opacity = opacity.clamp(0.0, 1.0);
    let path = config_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut config: serde_json::Value =
        std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| serde_json::json!({}));
    config["idle_opacity"] = serde_json::json!(opacity);
    std::fs::write(&path, config.to_string()).map_err(|e| e.to_string())?;
    // Broadcast to all windows (bar + settings)
    let _ = app_handle.emit("opacity-changed", opacity);
    Ok(())
}

/// Get custom bar width. Default: 396.0
#[tauri::command]
pub fn get_bar_width() -> f64 {
    let path = config_path();
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v["bar_width"].as_f64())
        .unwrap_or(396.0)
}

/// Set custom bar width and notify windows
#[tauri::command]
pub fn set_bar_width(width: f64, app_handle: tauri::AppHandle) -> Result<(), String> {
    use tauri::Emitter;
    let width = width.clamp(200.0, 800.0);
    let path = config_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut config: serde_json::Value =
        std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| serde_json::json!({}));
    config["bar_width"] = serde_json::json!(width);
    std::fs::write(&path, config.to_string()).map_err(|e| e.to_string())?;
    // Broadcast to all windows
    let _ = app_handle.emit("width-changed", width);
    Ok(())
}

/// Get sound enabled state. Default: true
#[tauri::command]
pub fn get_sound_enabled() -> bool {
    let path = config_path();
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v["sound_enabled"].as_bool())
        .unwrap_or(true)
}

/// Set sound enabled and notify all windows
#[tauri::command]
pub fn set_sound_enabled(enabled: bool, app_handle: tauri::AppHandle) -> Result<(), String> {
    use tauri::Emitter;
    let path = config_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut config: serde_json::Value =
        std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| serde_json::json!({}));
    config["sound_enabled"] = serde_json::json!(enabled);
    std::fs::write(&path, config.to_string()).map_err(|e| e.to_string())?;
    let _ = app_handle.emit("sound-changed", enabled);
    Ok(())
}

#[derive(serde::Serialize)]
pub struct SettingsInfo {
    pub hook: bool,
    pub log: String,
    pub log_exists: bool,
}

#[tauri::command]
pub fn get_settings_info() -> SettingsInfo {
    let log_path = dirs::home_dir()
        .unwrap_or_default()
        .join(".claude/agentbar_permissions.log");
    let hook_conf = dirs::home_dir()
        .unwrap_or_default()
        .join(".claude/settings.json");
    SettingsInfo {
        hook: hook_conf.exists(),
        log: log_path.to_string_lossy().to_string(),
        log_exists: log_path.exists(),
    }
}

#[tauri::command]
pub fn open_log_file() -> Result<(), String> {
    let log_path = dirs::home_dir()
        .unwrap_or_default()
        .join(".claude/agentbar_permissions.log");
    std::process::Command::new("open")
        .arg("-e")
        .arg(&log_path)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Open (or focus) the Settings window — callable from the frontend context menu.
#[tauri::command]
pub fn open_settings(app_handle: tauri::AppHandle) -> Result<(), String> {
    crate::open_settings_window(&app_handle);
    Ok(())
}

/// Quit the app — callable from the frontend context menu.
#[tauri::command]
pub fn quit_app(app_handle: tauri::AppHandle) {
    app_handle.exit(0);
}

/// Trigger a haptic feedback tap on macOS (Force Touch trackpad).
/// Falls back silently on Macs without haptic support.
#[tauri::command]
pub fn haptic_feedback(pattern: String) {
    #[cfg(target_os = "macos")]
    {
        use objc2::runtime::{AnyClass, AnyObject};
        use objc2::msg_send;

        unsafe {
            // NSHapticFeedbackManager.defaultPerformer
            let cls = AnyClass::get(c"NSHapticFeedbackManager").unwrap();
            let performer: *mut AnyObject = msg_send![cls, defaultPerformer];
            if !performer.is_null() {
                // Map pattern string to NSHapticFeedbackPattern
                // 0 = generic, 1 = alignment, 2 = levelChange
                let pattern_val: isize = match pattern.as_str() {
                    "alignment" => 1,
                    "levelChange" => 2,
                    _ => 0, // generic
                };
                // performFeedbackPattern:performanceTime:
                // performanceTime: 0 = now, 1 = drawCompleted, 2 = default
                let _: () = msg_send![performer, performFeedbackPattern: pattern_val performanceTime: 0isize];
            }
        }
    }
}

/// Get token usage and cost summary across all monitored agents.
#[tauri::command]
pub fn get_cost_summary() -> cost_tracker::CostSummary {
    cost_tracker::get_cost_summary()
}

/// Pause a running session — next blocking hook will be held.
#[tauri::command]
pub async fn pause_session(
    session_id: String,
    session_manager: tauri::State<'_, SharedSessionManager>,
    app_handle: tauri::AppHandle,
) -> Result<bool, String> {
    let result = {
        let mut mgr = session_manager.lock().await;
        mgr.pause_session(&session_id)
    };
    if result {
        let snapshot = session_manager.lock().await.snapshot();
        let _ = app_handle.emit("hook-event", &snapshot);
    }
    Ok(result)
}

/// Resume a paused session.
#[tauri::command]
pub async fn resume_session(
    session_id: String,
    session_manager: tauri::State<'_, SharedSessionManager>,
    app_handle: tauri::AppHandle,
) -> Result<bool, String> {
    let result = {
        let mut mgr = session_manager.lock().await;
        mgr.resume_session(&session_id)
    };
    if result {
        let snapshot = session_manager.lock().await.snapshot();
        let _ = app_handle.emit("hook-event", &snapshot);
    }
    Ok(result)
}
