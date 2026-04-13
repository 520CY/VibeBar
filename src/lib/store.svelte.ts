import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { AgentSession } from './types';

export class SessionStore {
	sessions = $state<AgentSession[]>([]);
	focusedSessionId = $state<string | null>(null);

	constructor() {
		this.init();
	}

	async init() {
		try {
			this.sessions = await invoke<AgentSession[]>('get_sessions');

			listen<AgentSession[]>('hook-event', (event) => {
				this.sessions = event.payload;
			});

			listen<AgentSession[]>('blocking-event', (event) => {
				this.sessions = event.payload;
			});
		} catch (e) {
			console.error('Failed to init sessions:', e);
		}
	}

	get activeSession() {
		// Priority: pending interaction > manually focused > running
		const pending = this.sessions.find((s) => s.pending_interaction);
		if (pending) return pending;

		if (this.focusedSessionId) {
			const focused = this.sessions.find((s) => s.id === this.focusedSessionId);
			if (focused) return focused;
		}

		return this.sessions.find((s) => s.status === 'running');
	}

	focusSession(id: string) {
		this.focusedSessionId = id;
	}

	async resolveInteraction(session_id: string, response_json: unknown) {
		try {
			await invoke('resolve_interaction', {
				sessionId: session_id,
				responseJson: response_json
			});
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
