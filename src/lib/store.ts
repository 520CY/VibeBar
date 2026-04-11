import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { AgentSession } from './types';

export class SessionStore {
	sessions = $state<AgentSession[]>([]);

	constructor() {
		this.init();
	}

	async init() {
		try {
			// Load initial sessions
			this.sessions = await invoke<AgentSession[]>('get_sessions');

			// Async events (SessionStart, Notification, Stop, SessionEnd)
			// Payload IS the updated sessions snapshot — no extra invoke needed
			listen<AgentSession[]>('hook-event', (event) => {
				this.sessions = event.payload;
			});

			// Blocking events (PermissionRequest, AskUserQuestion)
			// Payload IS the updated sessions snapshot with pending_interaction set
			listen<AgentSession[]>('blocking-event', (event) => {
				this.sessions = event.payload;
			});
		} catch (e) {
			console.error('Failed to init sessions:', e);
		}
	}

	get activeSession() {
		return (
			this.sessions.find((s) => s.pending_interaction) ??
			this.sessions.find((s) => s.status === 'running')
		);
	}

	async resolveInteraction(session_id: string, response_json: unknown) {
		try {
			await invoke('resolve_interaction', {
				sessionId: session_id,
				responseJson: response_json
			});
			// Refresh from Rust after resolution
			this.sessions = await invoke<AgentSession[]>('get_sessions');
		} catch (e) {
			console.error('Failed to resolve interaction:', e);
		}
	}

	async jumpToTerminal(session_id: string) {
		try {
			await invoke('jump_to_terminal', { sessionId: session_id });
		} catch (e) {
			console.error('Failed to jump:', e);
		}
	}
}

export const sessionStore = new SessionStore();
