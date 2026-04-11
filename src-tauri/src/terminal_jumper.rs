use crate::models::TerminalInfo;
use std::process::Command;

fn run_applescript(script: &str) -> bool {
    match Command::new("osascript").args(["-e", script]).output() {
        Ok(output) if output.status.success() => true,
        Ok(output) => {
            let err = String::from_utf8_lossy(&output.stderr);
            eprintln!("[TerminalJumper] AppleScript error: {}", err);
            false
        }
        Err(e) => {
            eprintln!("[TerminalJumper] osascript failed: {}", e);
            false
        }
    }
}

fn activate_app(name: &str) {
    run_applescript(&format!(r#"tell application "{name}" to activate"#));
}

fn jump_to_ghostty(info: &TerminalInfo) {
    if let (Some(wid), Some(tid)) = (&info.window_id, &info.tab_id) {
        let script = format!(
            r#"tell application "Ghostty"
    activate
    set targetWin to window id {wid}
    set targetTab to tab id {tid} of targetWin
    set selected tab of targetWin to targetTab
end tell"#
        );
        if run_applescript(&script) {
            return;
        }
    }
    // Fallback: just activate
    activate_app("Ghostty");
}

pub fn jump(info: &TerminalInfo) {
    match info.app.to_lowercase().as_str() {
        "ghostty" => jump_to_ghostty(info),
        other => activate_app(other),
    }
}
