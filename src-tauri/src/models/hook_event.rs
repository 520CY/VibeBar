use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum HookEventName {
    SessionStart,
    SessionEnd,
    PreToolUse,
    PostToolUse,
    PermissionRequest,
    Notification,
    Stop,
    StopFailure,
    TaskCreated,
    TaskCompleted,
    SubagentStart,
    SubagentStop,
    UserPromptSubmit, // Codex-specific
    BeforeTool,       // Gemini CLI specific
    AskUserQuestion,  // Claude & OpenCode
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookEvent {
    pub session_id: String,
    pub cwd: String,
    pub hook_event_name: HookEventName,
    #[serde(default)]
    pub permission_mode: Option<String>,
    #[serde(default)]
    pub tool_name: Option<String>,
    #[serde(default)]
    pub tool_input: Option<HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub tool_use_id: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub transcript_path: Option<String>,
    /// Terminal app name injected by the hook script (e.g. "Ghostty", "iTerm2", "Warp")
    #[serde(default, rename = "terminal_app")]
    pub terminal_app: Option<String>,
    /// TTY device path, e.g. "/dev/ttys003" — used for precise iTerm2 navigation
    #[serde(default, rename = "tty_device")]
    pub tty_device: Option<String>,
    /// Agent source: "claude_code" | "codex" | etc.
    /// Injected by the hook script when agent_source env var is set,
    /// or detected from transcript_path / model heuristics.
    #[serde(default, rename = "agent_source")]
    pub agent_source: Option<String>,
}

impl HookEvent {
    /// Detect the agent type from available fields.
    /// Priority: explicit agent_source > transcript_path pattern > model name heuristic.
    pub fn detect_agent_type(&self) -> crate::models::session::AgentType {
        use crate::models::session::AgentType;

        if let Some(src) = &self.agent_source {
            match src.to_lowercase().as_str() {
                s if s.contains("codex") => return AgentType::Codex,
                s if s.contains("gemini") => return AgentType::Gemini,
                s if s.contains("cursor") => return AgentType::Cursor,
                s if s.contains("opencode") => return AgentType::OpenCode,
                _ => {}
            }
        }

        // transcript_path is ~/.codex/... for Codex, ~/.claude/... for Claude
        if let Some(tp) = &self.transcript_path {
            if tp.contains("/.codex/") || tp.contains("\\.codex\\") {
                return AgentType::Codex;
            }
            if tp.contains("/.gemini/") {
                return AgentType::Gemini;
            }
            if tp.contains("/.opencode/") {
                return AgentType::OpenCode;
            }
            if tp.contains("/.cursor/") || tp.contains("\\.cursor\\") {
                return AgentType::Cursor;
            }
        }

        // Model heuristic: Codex uses "o4-mini", "o3", etc.; Claude uses "claude-*"
        if let Some(model) = &self.model {
            let m = model.to_lowercase();
            if m.starts_with("o3") || m.starts_with("o4") || m.starts_with("gpt") {
                return AgentType::Codex;
            }
            if m.starts_with("gemini") {
                return AgentType::Gemini;
            }
        }

        AgentType::ClaudeCode
    }
}
