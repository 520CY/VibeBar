use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::hook_event::HookEvent;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum AgentType {
    ClaudeCode,
    Gemini,
    Codex,
    Cursor,
    OpenCode,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    Running,
    WaitingApproval,
    WaitingAnswer,
    Paused,
    Done,
    Failed,
    Idle,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum InteractionType {
    Permission,
    Question,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalInfo {
    pub app: String,
    pub tty: Option<String>,
    pub window_id: Option<String>,
    pub tab_id: Option<String>,
    pub cwd: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingInteraction {
    pub id: String,
    pub interaction_type: InteractionType,
    pub event: HookEvent,
    pub received_at: DateTime<Utc>,
    /// Not serialized — only used internally to route callback
    #[serde(skip)]
    pub callback_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineEvent {
    pub timestamp: DateTime<Utc>,
    pub event_type: String, // "tool", "question", "error", "decision"
    pub title: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentSession {
    pub id: String,
    pub agent_type: AgentType,
    pub status: SessionStatus,
    pub title: String,
    pub current_step: Option<String>,
    pub pending_interaction: Option<PendingInteraction>,
    pub terminal_info: Option<TerminalInfo>,
    pub started_at: DateTime<Utc>,
    pub last_event_at: DateTime<Utc>,
    /// Counter of how many hook events this session has processed
    pub event_count: u32,
    pub timeline: Vec<TimelineEvent>,
}

impl AgentSession {
    pub fn new(id: String, agent_type: AgentType, cwd: &str) -> Self {
        let title = std::path::Path::new(cwd)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Unknown")
            .to_string();
        let now = Utc::now();
        Self {
            id,
            agent_type,
            status: SessionStatus::Running,
            title,
            current_step: None,
            pending_interaction: None,
            terminal_info: Some(TerminalInfo {
                app: "Unknown".into(),
                tty: None,
                window_id: None,
                tab_id: None,
                cwd: cwd.to_string(),
            }),
            started_at: now,
            last_event_at: now,
            event_count: 0,
            timeline: Vec::new(),
        }
    }
}

/// Lightweight summary emitted to the frontend when a session finishes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    pub session_id: String,
    pub agent_type: AgentType,
    pub title: String,
    pub duration_secs: f64,
    pub event_count: u32,
    pub status: String,
}

impl SessionSummary {
    pub fn from_session(s: &AgentSession) -> Self {
        let duration = (s.last_event_at - s.started_at).num_milliseconds() as f64 / 1000.0;
        let status = match s.status {
            SessionStatus::Done => "done",
            SessionStatus::Failed => "failed",
            _ => "unknown",
        };
        Self {
            session_id: s.id.clone(),
            agent_type: s.agent_type.clone(),
            title: s.title.clone(),
            duration_secs: duration,
            event_count: s.event_count,
            status: status.to_string(),
        }
    }
}
