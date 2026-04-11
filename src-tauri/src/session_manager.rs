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

    /// Handle an async (non-blocking) hook event
    pub fn handle_event(&mut self, event: &HookEvent) {
        match event.hook_event_name {
            HookEventName::SessionStart => {
                self.find_or_create_session(event);
            }
            HookEventName::SessionEnd | HookEventName::Stop => {
                if let Some(s) = self.find_session_mut(&event.session_id) {
                    s.status = SessionStatus::Done;
                    s.last_event_at = Utc::now();
                }
            }
            HookEventName::StopFailure => {
                if let Some(s) = self.find_session_mut(&event.session_id) {
                    s.status = SessionStatus::Failed;
                    s.last_event_at = Utc::now();
                }
            }
            _ => {
                if let Some(s) = self.find_session_mut(&event.session_id) {
                    s.last_event_at = Utc::now();
                }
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
    }

    /// Resolve a pending interaction, returning the callback_id to wake the HTTP handler
    pub fn resolve_interaction(&mut self, session_id: &str) -> Option<String> {
        if let Some(session) = self.find_session_mut(session_id) {
            let cid = session
                .pending_interaction
                .as_ref()
                .and_then(|i| i.callback_id.clone());
            session.pending_interaction = None;
            session.status = SessionStatus::Running;
            session.last_event_at = Utc::now();
            return cid;
        }
        None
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
                &mut self.sessions[i]
            }
            None => {
                let s = AgentSession::new(
                    event.session_id.clone(),
                    AgentType::ClaudeCode,
                    &event.cwd,
                );
                self.sessions.push(s);
                self.sessions.last_mut().unwrap()
            }
        }
    }
}
