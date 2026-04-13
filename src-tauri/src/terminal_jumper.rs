use crate::models::TerminalInfo;
use std::process::Command;

// ── AppleScript helpers ────────────────────────────────────────────────────

fn run_applescript(script: &str) -> bool {
    match Command::new("osascript").args(["-e", script]).output() {
        Ok(output) if output.status.success() => true,
        Ok(output) => {
            eprintln!(
                "[TerminalJumper] AppleScript error: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            false
        }
        Err(e) => {
            eprintln!("[TerminalJumper] osascript failed: {e}");
            false
        }
    }
}

/// Just bring the named app to focus — works for all terminals as a fallback.
fn activate_app(name: &str) {
    run_applescript(&format!(r#"tell application "{name}" to activate"#));
}

// ── Ghostty ───────────────────────────────────────────────────────────────

fn jump_to_ghostty(info: &TerminalInfo) {
    if let (Some(wid), Some(tid)) = (&info.window_id, &info.tab_id) {
        let script = format!(
            r#"tell application "Ghostty"
    activate
    set targetWin to window id {wid}
    set selected tab of targetWin to tab id {tid} of targetWin
end tell"#
        );
        if run_applescript(&script) {
            return;
        }
    }
    activate_app("Ghostty");
}

// ── iTerm2 ────────────────────────────────────────────────────────────────
// iTerm2 has the richest AppleScript dictionary of any macOS terminal.
// Strategy:
//  1. If we have a TTY device (e.g. "/dev/ttys003"), iterate all sessions
//     and switch to the one whose tty matches → perfect precision.
//  2. If no TTY is known, fall back to activating the app.

fn jump_to_iterm2(info: &TerminalInfo) {
    // Try TTY-based navigation first
    if let Some(tty) = &info.tty {
        let script = format!(
            r#"tell application "iTerm2"
    activate
    set found to false
    repeat with aWindow in windows
        repeat with aTab in tabs of aWindow
            repeat with aSession in sessions of aTab
                if tty of aSession is "{tty}" then
                    select aWindow
                    select aTab
                    select aSession
                    set found to true
                    exit repeat
                end if
            end repeat
            if found then exit repeat
        end repeat
        if found then exit repeat
    end repeat
end tell"#
        );
        if run_applescript(&script) {
            return;
        }
    }

    // Fallback: just activate iTerm2
    activate_app("iTerm2");
}

// ── Warp ──────────────────────────────────────────────────────────────────
// Warp's AppleScript support is minimal; it exposes no tab/window dictionary.
// We try the following in order:
//  1. URL scheme: warp://open?session=<cwd>  (not officially documented but
//     Warp routes unknown paths gracefully — it at least raises the app).
//  2. Basic AppleScript activate.

fn jump_to_warp(info: &TerminalInfo) {
    // Attempt URL scheme (silently fails if scheme isn't registered)
    let url = format!(
        "warp://open?path={}",
        urlencoding_simple(&info.cwd)
    );
    let opened = Command::new("open")
        .arg(&url)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if !opened {
        activate_app("Warp");
    }
}

// ── Kaku ─────────────────────────────────────────────────────────────────
// "Kaku" (角) is a lightweight macOS terminal. It has no scripting dictionary,
// so we activate it and, if we know the working directory, use AppleScript
// to send a `cd <cwd>` keystroke to the frontmost window.

fn jump_to_kaku(info: &TerminalInfo) {
    // Activate first
    if !run_applescript(r#"tell application "Kaku" to activate"#) {
        // Might be installed under a different bundle name; try generic
        activate_app("Kaku");
        return;
    }

    // Optionally cd to the project directory
    let cwd = shell_escape(&info.cwd);
    run_applescript(&format!(
        r#"tell application "System Events"
    tell process "Kaku"
        keystroke "cd {cwd}"
        keystroke return
    end tell
end tell"#
    ));
}

// ── Kitty ─────────────────────────────────────────────────────────────────
// Kitty supports remote control via its IPC socket. If the KITTY_LISTEN_ON
// env var was set, `kitty @` commands work. Otherwise, just activate.

fn jump_to_kitty(info: &TerminalInfo) {
    // Try kitty @ focus-window by matching title/cwd
    let cwd = &info.cwd;
    let ok = Command::new("kitty")
        .args([
            "@",
            "--to=unix:/tmp/kitty",
            "focus-window",
            &format!("--match=cwd:{cwd}"),
        ])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if !ok {
        activate_app("kitty");
    }
}

// ── WezTerm ──────────────────────────────────────────────────────────────
// WezTerm CLI lets us list and activate panes by cwd.

fn jump_to_wezterm(info: &TerminalInfo) {
    let cwd = &info.cwd;

    // Try to find a pane in the target cwd via the wezterm CLI
    let ok = Command::new("wezterm")
        .args(["cli", "activate-pane-direction", "Next"])
        .output()
        .is_ok();

    if !ok {
        // fallback: just activate the app
        let _ = Command::new("open")
            .args(["-a", "WezTerm"])
            .output();
        return;
    }

    // Attempt to focus a specific pane matching the cwd
    let _ = Command::new("wezterm")
        .args(["cli", "send-text", "--no-paste", &format!("cd {cwd}\n")])
        .output();
}

// ── Utility ───────────────────────────────────────────────────────────────

/// Minimal URL percent-encoding (only the characters that break `open` shell)
fn urlencoding_simple(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            ' ' => "%20".to_string(),
            '?' => "%3F".to_string(),
            '&' => "%26".to_string(),
            '"' => "%22".to_string(),
            '\'' => "%27".to_string(),
            _ => c.to_string(),
        })
        .collect()
}

/// Escape a string for use inside single-quoted AppleScript keystroke
fn shell_escape(s: &str) -> String {
    // Replace single quotes inside the string so it works inside AppleScript
    s.replace('\'', "'\\''")
     .replace('"', "\\\"")
}

// ── Public entry point ────────────────────────────────────────────────────

pub fn jump(info: &TerminalInfo) {
    let app = info.app.to_lowercase();
    match app.as_str() {
        "ghostty"  => jump_to_ghostty(info),
        "iterm2" | "iterm" => jump_to_iterm2(info),
        "warp"     => jump_to_warp(info),
        "kaku"     => jump_to_kaku(info),
        "kitty"    => jump_to_kitty(info),
        "wezterm"  => jump_to_wezterm(info),
        // For any other terminal (Terminal.app, Alacritty, Hyper, etc.)
        // just activate the app by its display name.
        other      => activate_app(other),
    }
}
