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
			listen<AgentSession[]>('hook-event', (event) => {
				this.sessions = event.payload;
				// Collapse window if no more pending interactions
				const hasPending = event.payload.some((s) => s.pending_interaction);
				invoke('set_window_size', { expanded: hasPending }).catch(console.error);
			});

			// Blocking events (PermissionRequest, AskUserQuestion)
			listen<AgentSession[]>('blocking-event', (event) => {
				this.sessions = event.payload;
				// Expand window to show the interaction card
				invoke('set_window_size', { expanded: true }).catch(console.error);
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
			// Collapse window after user resolved the interaction
			await invoke('set_window_size', { expanded: false });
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
