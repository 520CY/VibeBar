use crate::models::*;
use chrono::Utc;
use std::sync::Arc;
use tokio::sync::Mutex;

pub type SharedSessionManager = Arc<Mutex<SessionManager>>;

pub struct SessionManager {
    pub sessions: Vec<AgentSession>,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            sessions: Vec::new(),
        }
    }

    /// The session that needs the most attention right now
    pub fn active_session(&self) -> Option<&AgentSession> {
        self.sessions
            .iter()
            .find(|s| s.pending_interaction.is_some())
            .or_else(|| {
                self.sessions
                    .iter()
                    .find(|s| s.status == SessionStatus::Running)
            })
    }

    pub fn has_pending_interaction(&self) -> bool {
        self.sessions.iter().any(|s| s.pending_interaction.is_some())
    }

    /// Handle an async (non-blocking) hook event.
    /// Returns Some(summary) when a session transitions to done/failed.
    pub fn handle_event(&mut self, event: &HookEvent) -> Option<SessionSummary> {
        match event.hook_event_name {
            HookEventName::SessionStart | HookEventName::UserPromptSubmit => {
                let s = self.find_or_create_session(event);
                s.event_count += 1;
                s.status = SessionStatus::Running;
                s.pending_interaction = None;
                None
            }
            HookEventName::SessionEnd | HookEventName::Stop => {
                if let Some(s) = self.find_session_mut(&event.session_id) {
                    s.event_count += 1;
                    s.status = SessionStatus::Done;
                    s.last_event_at = Utc::now();
                    return Some(SessionSummary::from_session(s));
                }
                None
            }
            HookEventName::StopFailure => {
                if let Some(s) = self.find_session_mut(&event.session_id) {
                    s.event_count += 1;
                    s.status = SessionStatus::Failed;
                    s.last_event_at = Utc::now();
                    return Some(SessionSummary::from_session(s));
                }
                None
            }
            _ => {
                if let Some(s) = self.find_session_mut(&event.session_id) {
                    s.event_count += 1;
                    s.last_event_at = Utc::now();

                    let event_type = match event.hook_event_name {
                        HookEventName::Notification => "tool",
                        HookEventName::PreToolUse | HookEventName::BeforeTool => "tool_intent",
                        _ => "system",
                    };
                    
                    let title = event.tool_name.clone().unwrap_or_else(|| format!("{:?}", event.hook_event_name));
                    s.timeline.push(TimelineEvent {
                        timestamp: Utc::now(),
                        event_type: event_type.to_string(),
                        title,
                        description: None,
                    });
                }
                None
            }
        }
    }

    /// Handle a blocking hook event (PermissionRequest / AskUserQuestion)
    pub fn handle_blocking_event(&mut self, event: &HookEvent, callback_id: String) {
        let session = self.find_or_create_session(event);
        let interaction_type = if matches!(event.hook_event_name, HookEventName::PermissionRequest) {
            InteractionType::Permission
        } else {
            InteractionType::Question
        };
        let interaction = PendingInteraction {
            id: uuid::Uuid::new_v4().to_string(),
            interaction_type,
            event: event.clone(),
            received_at: Utc::now(),
            callback_id: Some(callback_id),
        };
        session.pending_interaction = Some(interaction);
        session.status = match event.hook_event_name {
            HookEventName::PermissionRequest => SessionStatus::WaitingApproval,
            _ => SessionStatus::WaitingAnswer,
        };
        session.last_event_at = Utc::now();

        let title = event.tool_name.clone().unwrap_or_else(|| "Intervention Required".into());
        let event_type = match event.hook_event_name {
            HookEventName::PermissionRequest => "permission",
            HookEventName::AskUserQuestion => "question",
            _ => "unknown",
        };
        session.timeline.push(TimelineEvent {
            timestamp: Utc::now(),
            event_type: event_type.to_string(),
            title,
            description: Some("Agent paused, waiting for user input".to_string()),
        });
    }

    /// Resolve a pending interaction, returning the PendingInteraction to allow logging and callback usage
    pub fn resolve_interaction(&mut self, session_id: &str) -> Option<PendingInteraction> {
        if let Some(session) = self.find_session_mut(session_id) {
            let pending = session.pending_interaction.take();
            session.status = SessionStatus::Running;
            session.last_event_at = Utc::now();

            if let Some(p) = &pending {
                session.timeline.push(TimelineEvent {
                    timestamp: Utc::now(),
                    event_type: "decision".to_string(),
                    title: "User Provided Input".to_string(),
                    description: None,
                });
            }
            return pending;
        }
        None
    }

    /// Pause a running session
    pub fn pause_session(&mut self, session_id: &str) -> bool {
        if let Some(session) = self.find_session_mut(session_id) {
            if session.status == SessionStatus::Running {
                session.status = SessionStatus::Paused;
                session.last_event_at = Utc::now();
                return true;
            }
        }
        false
    }

    /// Resume a paused session
    pub fn resume_session(&mut self, session_id: &str) -> bool {
        if let Some(session) = self.find_session_mut(session_id) {
            if session.status == SessionStatus::Paused {
                session.status = SessionStatus::Running;
                session.last_event_at = Utc::now();
                return true;
            }
        }
        false
    }

    pub fn snapshot(&self) -> Vec<AgentSession> {
        self.sessions.clone()
    }

    fn find_session_mut(&mut self, id: &str) -> Option<&mut AgentSession> {
        self.sessions.iter_mut().find(|s| s.id == id)
    }

    fn find_or_create_session(&mut self, event: &HookEvent) -> &mut AgentSession {
        let pos = self.sessions.iter().position(|s| s.id == event.session_id);
        match pos {
            Some(i) => {
                self.sessions[i].last_event_at = Utc::now();
                // Update terminal info if the event carries richer data
                if let Some(app) = &event.terminal_app {
                    if let Some(ti) = &mut self.sessions[i].terminal_info {
                        ti.app = app.clone();
                        if let Some(tty) = &event.tty_device {
                            ti.tty = Some(tty.clone());
                        }
                    }
                }
                &mut self.sessions[i]
            }
            None => {
                let agent_type = event.detect_agent_type();
                let mut s = AgentSession::new(
                    event.session_id.clone(),
                    agent_type,
                    &event.cwd,
                );
                // Populate terminal info from hook event
                if let Some(app) = &event.terminal_app {
                    s.terminal_info = Some(TerminalInfo {
                        app: app.clone(),
                        tty: event.tty_device.clone(),
                        window_id: None,
                        tab_id: None,
                        cwd: event.cwd.clone(),
                    });
                }
                self.sessions.push(s);
                self.sessions.last_mut().unwrap()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hook_event(session_id: &str, hook_event_name: HookEventName) -> HookEvent {
        HookEvent {
            session_id: session_id.to_string(),
            cwd: "/tmp/vibebar-test".to_string(),
            hook_event_name,
            permission_mode: None,
            tool_name: None,
            tool_input: None,
            tool_use_id: None,
            source: None,
            model: None,
            transcript_path: Some("/Users/test/.codex/sessions/test.jsonl".to_string()),
            terminal_app: None,
            tty_device: None,
            agent_source: Some("codex".to_string()),
        }
    }

    #[test]
    fn codex_user_prompt_after_stop_marks_existing_session_running() {
        let mut manager = SessionManager::new();
        let session_id = "codex-session-1";

        manager.handle_event(&hook_event(session_id, HookEventName::SessionStart));
        manager.handle_event(&hook_event(session_id, HookEventName::Stop));
        manager.handle_event(&hook_event(session_id, HookEventName::UserPromptSubmit));

        let session = manager
            .snapshot()
            .into_iter()
            .find(|s| s.id == session_id)
            .expect("session should exist");
        assert_eq!(session.status, SessionStatus::Running);
    }
}
