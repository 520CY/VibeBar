// VibeBar — AI Agent monitoring bar for macOS
// Tauri v2 + Svelte 5 + axum + tauri-nspanel

mod commands;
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_nspanel::init())
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_sessions,
            commands::resolve_interaction,
            commands::jump_to_terminal,
            commands::inject_hooks,
            commands::uninstall_hooks,
            commands::get_screen_info,
            commands::set_window_size,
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
                        panel.set_level(25);
                        panel.show();
                        eprintln!("[VibeBar] setup: NSPanel configured OK");
                    }
                    Err(e) => {
                        eprintln!("[VibeBar] setup: to_panel failed (non-fatal): {e}");
                        // Fall back: just show the window normally
                        let _ = window.show();
                    }
                }
                
                // Disable OS native shadow to prevent ghosting artifacts on transparent webviews
                let _ = window.set_shadow(false);

                // Position at top center of screen (Dynamic Island style)
                // Tauri set_position uses top-left origin, so y=0 is the top of the screen.
                let (_, _, sw, _sh) = screen_helper::macos::screen_frame();
                let win_w = 600.0;
                let x = (sw - win_w) / 2.0;
                let y = 0.0; // Top of screen
                window.set_position(tauri::Position::Logical(tauri::LogicalPosition::new(x, y))).unwrap();
                eprintln!("[VibeBar] setup: window at ({x}, {y}), screen={sw}");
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

            eprintln!("[VibeBar] setup: complete ✓");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running VibeBar");
}

fn setup_tray(app: &tauri::App) -> Result<(), tauri::Error> {
    use tauri::menu::{MenuBuilder, MenuItem};
    use tauri::tray::TrayIconBuilder;

    let settings_item =
        MenuItem::with_id(app, "settings", "Settings...", true, Some("CmdOrCtrl+,"))?;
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
            _ => {}
        })
        .build(app)?;

    Ok(())
}
