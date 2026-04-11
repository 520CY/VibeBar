import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { AgentSession, HookEvent } from './types';

export class SessionStore {
	sessions = $state<AgentSession[]>([]);

	constructor() {
		this.init();
	}

	async init() {
		try {
			this.sessions = await invoke<AgentSession[]>('get_sessions');

			listen('hook-event', async (event: { payload: HookEvent }) => {
				console.log('Async Event:', event.payload);
				// Small delay to allow the rust side to definitely have updated its state
				setTimeout(async () => {
				    this.sessions = await invoke<AgentSession[]>('get_sessions');
				}, 50);
			});

			listen('blocking-event', async (event: { payload: { callback_id: string; event: HookEvent } }) => {
				console.log('Blocking Event:', event.payload);
                setTimeout(async () => {
				    this.sessions = await invoke<AgentSession[]>('get_sessions');
				}, 50);
			});
		} catch (e) {
			console.error('Failed to init sessions:', e);
		}
	}

    get activeSession() {
        return this.sessions.find(s => s.pending_interaction) || this.sessions.find(s => s.status === 'running');
    }

	async resolveInteraction(session_id: string, response_json: any) {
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
        } catch(e) {
            console.error("Failed to jump:", e);
        }
    }
}

export const sessionStore = new SessionStore();
