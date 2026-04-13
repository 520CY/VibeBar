// VibeBar — AI Agent monitoring bar for macOS
// Tauri v2 + Svelte 5 + axum + tauri-nspanel

mod commands;
mod cost_tracker;
mod hook_injector;
mod hook_server;
mod models;
mod screen_helper;
mod session_manager;
mod terminal_jumper;

use hook_server::{HookServerState, PendingResponses};
use session_manager::{SessionManager, SharedSessionManager};
use std::collections::HashMap;
use std::sync::Arc;
use tauri::Manager;
use tokio::sync::Mutex;

const HOOK_PORT: u16 = 19876;

/// Directly call [NSWindow/NSPanel setIgnoresMouseEvents:] on the underlying
/// Cocoa window. Tauri's built-in set_ignore_cursor_events() only operates on
/// the WKWebView layer; this function reaches the NSWindow so OS-level event
/// routing (including the menu bar) is properly bypassed.
#[cfg(target_os = "macos")]
fn set_ns_panel_ignores_mouse_events(win: &tauri::WebviewWindow, ignore: bool) {
    use objc2::msg_send;
    use objc2::runtime::{AnyObject, Bool};

    // with_webview gives us the WKWebView; from it we get the NSWindow.
    let _ = win.with_webview(move |wv| {
        unsafe {
            // wv.inner() is a *mut c_void pointing to the WKWebView
            let wkwv = wv.inner() as *mut AnyObject;
            // [WKWebView window] → NSWindow/NSPanel
            let ns_window: *mut AnyObject = msg_send![wkwv, window];
            if !ns_window.is_null() {
                let _: () = msg_send![ns_window, setIgnoresMouseEvents: Bool::new(ignore)];
            }
        }
    });
}

#[cfg(not(target_os = "macos"))]
fn set_ns_panel_ignores_mouse_events(_win: &tauri::WebviewWindow, _ignore: bool) {}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_nspanel::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            commands::get_sessions,
            commands::resolve_interaction,
            commands::jump_to_terminal,
            commands::inject_hooks,
            commands::uninstall_hooks,
            commands::get_screen_info,
            commands::set_window_size,
            commands::read_transcript,
            commands::get_theme,
            commands::set_theme,
            commands::get_settings_info,
            commands::open_log_file,
            commands::save_position,
            commands::open_settings,
            commands::quit_app,
            commands::set_bar_position,
            commands::get_bar_position,
            commands::get_idle_opacity,
            commands::set_idle_opacity,
            commands::get_bar_width,
            commands::set_bar_width,
            commands::get_sound_enabled,
            commands::set_sound_enabled,
            commands::haptic_feedback,
            commands::get_cost_summary,
            commands::pause_session,
            commands::resume_session,
        ])
        .setup(|app| {
            eprintln!("[VibeBar] setup: start");

            // --- Shared state ---
            let pending_responses: PendingResponses =
                Arc::new(Mutex::new(HashMap::new()));
            let session_mgr: SharedSessionManager =
                Arc::new(Mutex::new(SessionManager::new()));

            app.manage(pending_responses.clone());
            app.manage(session_mgr.clone());
            eprintln!("[VibeBar] setup: state managed");

            // --- NSPanel Initialization (best-effort, non-fatal) ---
            use tauri_nspanel::{tauri_panel, WebviewWindowExt};
            
            tauri_panel! {
                panel!(Panel {
                    config: {
                        can_become_key_window: true,
                        can_become_main_window: false
                    }
                })
            }
            
            let handle = app.handle().clone();
            if let Some(window) = handle.get_webview_window("main") {
                eprintln!("[VibeBar] setup: got main window");
                match window.to_panel::<Panel>() {
                    Ok(panel) => {
                        // NSFloatingWindowLevel (19): floats above normal app windows
                        // but BELOW NSMainMenuWindowLevel (24), so the macOS menu bar
                        // always stays on top and receives clicks without any passthrough trick.
                        panel.set_level(19);
                        set_ns_panel_ignores_mouse_events(&window, true);
                        eprintln!("[VibeBar] setup: NSPanel level=19 (below menu bar)");
                    }
                    Err(e) => {
                        eprintln!("[VibeBar] setup: to_panel failed (non-fatal): {e}");
                    }
                }
                // Disable OS native shadow to prevent ghosting on transparent webviews
                let _ = window.set_shadow(false);

                // Use Tauri's monitor API (top-left origin) instead of NSScreen (bottom-left).
                // Collapsed pill: 220×36 → window 236×52 (8px padding sides, 16px bottom for glow)
                let (iw, ih) = (236.0_f64, 52.0_f64);
                let (screen_x, screen_w) = window
                    .current_monitor()
                    .ok()
                    .flatten()
                    .map(|m| {
                        let s = m.scale_factor();
                        let p = m.position();
                        let sz = m.size();
                        (p.x as f64 / s, sz.width as f64 / s)
                    })
                    .unwrap_or((0.0, 1440.0));

                // Restore saved x position (from drag), or default to screen center
                let default_x = screen_x + (screen_w - iw) / 2.0;
                let ix = {
                    let cfg_path = dirs::home_dir()
                        .unwrap_or_default()
                        .join(".agentbar/config.json");
                    std::fs::read_to_string(&cfg_path)
                        .ok()
                        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                        .and_then(|v| v["island_x"].as_f64())
                        .unwrap_or(default_x)
                };

                // Set position FIRST so the window starts in the right place
                window.set_position(tauri::Position::Logical(
                    tauri::LogicalPosition::new(ix, 0.0)
                )).unwrap();
                window.set_size(tauri::Size::Logical(
                    tauri::LogicalSize::new(iw, ih)
                )).unwrap();
                // Set position AGAIN after resize — Tauri can shift window on resize
                window.set_position(tauri::Position::Logical(
                    tauri::LogicalPosition::new(ix, 0.0)
                )).unwrap();

                let _ = window.set_ignore_cursor_events(true);
                let _ = window.show();
                eprintln!("[VibeBar] DI bar @ ({ix}, 0) window={iw}×{ih} screen_w={screen_w}");
            } else {
                eprintln!("[VibeBar] setup: main window NOT found!");
            }

            eprintln!("[VibeBar] setup: starting hook server on port {}", HOOK_PORT);
            let state = HookServerState {
                app_handle: app.handle().clone(),
                pending_responses: pending_responses.clone(),
                session_manager: session_mgr.clone(),
            };
            tauri::async_runtime::spawn(async move {
                if let Err(e) = hook_server::start_server(state, HOOK_PORT).await {
                    eprintln!("[VibeBar] Hook server failed: {}", e);
                }
            });

            // --- System tray ---
            eprintln!("[VibeBar] setup: setting up tray");
            setup_tray(app)?;

            // --- Global shortcut: ⌘+⇧+R → open Settings ---
            {
                use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
                let handle = app.handle().clone();
                app.global_shortcut().on_shortcut(
                    "CommandOrControl+Shift+R",
                    move |_app, _shortcut, event| {
                        if event.state() == ShortcutState::Pressed {
                            open_settings_window(&handle);
                        }
                    },
                ).unwrap_or_else(|e| eprintln!("[VibeBar] global shortcut failed: {e}"));
                eprintln!("[VibeBar] setup: global shortcut registered (⌘⇧R → Settings)");
            }

            // --- macOS: hide Dock icon ---
            // DEBUG: commented out - Accessory policy can prevent windows from showing
            // #[cfg(target_os = "macos")]
            // app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            // --- First-launch hook injection ---
            let marker = dirs::home_dir()
                .unwrap()
                .join(".agentbar/.hook-injected");
            if !marker.exists() {
                match hook_injector::inject(HOOK_PORT) {
                    Ok(_) => {
                        let _ = std::fs::create_dir_all(marker.parent().unwrap());
                        let _ = std::fs::write(&marker, "");
                        println!("[VibeBar] Hooks injected on first launch");
                    }
                    Err(e) => eprintln!("[VibeBar] First-launch hook injection failed: {}", e),
                }
            }

            // --- Mouse passthrough polling ---
            // Polls at ~60fps (16ms) so the transition from passthrough=ON to OFF
            // happens within one frame when the cursor enters the island.
            // This minimizes the window where a mousedown lands while NSWindow
            // still ignores events (which would cause startDragging() to fail).
            {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    use screen_helper::macos::mouse_location;
                    let mut was_inside = false;

                    loop {
                        tokio::time::sleep(std::time::Duration::from_millis(16)).await;

                        if let Some(win) = handle.get_webview_window("main") {
                            // Convert physical px → logical pts (Retina = 2.0)
                            let scale = win.scale_factor().unwrap_or(2.0);
                            let (ww, wh) = match win.inner_size() {
                                Ok(s) => (s.width as f64 / scale, s.height as f64 / scale),
                                Err(_) => continue,
                            };
                            let (wx, wy) = match win.outer_position() {
                                Ok(p) => (p.x as f64 / scale, p.y as f64 / scale),
                                Err(_) => continue,
                            };
                            let (mx, my) = mouse_location();
                            let inside = mx >= wx && mx <= wx + ww
                                       && my >= wy && my <= wy + wh;
                            if inside != was_inside {
                                let _ = win.set_ignore_cursor_events(!inside);
                                was_inside = inside;
                            }
                        }
                    }
                });
            }

            eprintln!("[VibeBar] setup: complete ✓");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running VibeBar");
}

/// Open (or focus) the Settings window. Shared by tray, hotkey, and right-click menu.
fn open_settings_window(app: &tauri::AppHandle) {
    if let Some(existing) = app.get_webview_window("settings") {
        let _ = existing.show();
        let _ = existing.set_focus();
        return;
    }
    let _ = tauri::WebviewWindowBuilder::new(
        app,
        "settings",
        tauri::WebviewUrl::App("settings".into()),
    )
    .title("VibeBar Settings")
    .inner_size(380.0, 560.0)
    .resizable(false)
    .decorations(true)
    .always_on_top(true)
    .center()
    .build();
}

fn setup_tray(app: &tauri::App) -> Result<(), tauri::Error> {
    use tauri::menu::{MenuBuilder, MenuItem};
    use tauri::tray::TrayIconBuilder;

    // Note: ⌘⇧R is the global hotkey shown as a hint in the menu
    let settings_item =
        MenuItem::with_id(app, "settings", "Settings...  ⌘⇧R", true, None::<&str>)?;
    let reinject_item =
        MenuItem::with_id(app, "reinject", "Re-inject Hooks", true, None::<&str>)?;
    let uninstall_item =
        MenuItem::with_id(app, "uninstall", "Uninstall Hooks", true, None::<&str>)?;
    let quit_item =
        MenuItem::with_id(app, "quit", "Quit VibeBar", true, Some("CmdOrCtrl+Q"))?;

    let menu = MenuBuilder::new(app)
        .item(&settings_item)
        .separator()
        .item(&reinject_item)
        .item(&uninstall_item)
        .separator()
        .item(&quit_item)
        .build()?;

    TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .on_menu_event(move |ah, event| match event.id.as_ref() {
            "quit" => ah.exit(0),
            "reinject" => {
                if let Err(e) = hook_injector::inject(HOOK_PORT) {
                    eprintln!("[VibeBar] Re-inject failed: {}", e);
                }
            }
            "uninstall" => {
                if let Err(e) = hook_injector::uninstall() {
                    eprintln!("[VibeBar] Uninstall failed: {}", e);
                }
            }
            "settings" => open_settings_window(ah),
            _ => {}
        })
        .build(app)?;

    Ok(())
}
