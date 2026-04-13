<script lang="ts">
	import { listen } from '@tauri-apps/api/event';
	import { onMount } from 'svelte';
	import { fade, fly } from 'svelte/transition';
	import { playComplete, playError } from '../sound';

	interface SessionSummary {
		session_id: string;
		agent_type: string;
		title: string;
		duration_secs: number;
		event_count: number;
		status: string;
	}

	let toasts = $state<SessionSummary[]>([]);

	function agentEmoji(type: string): string {
		switch (type) {
			case 'codex':       return '⧡';
			case 'gemini':      return '✴';
			case 'cursor':      return '⊙';
			case 'opencode':    return '⎔';
			case 'claude_code':
			default:            return '▲';
		}
	}

	function agentName(type: string): string {
		switch (type) {
			case 'codex':       return 'Codex';
			case 'gemini':      return 'Gemini';
			case 'cursor':      return 'Cursor';
			case 'opencode':    return 'OpenCode';
			case 'claude_code':
			default:            return 'Claude';
		}
	}

	function formatDuration(secs: number): string {
		if (secs < 60) return `${Math.round(secs)}s`;
		const m = Math.floor(secs / 60);
		const s = Math.round(secs % 60);
		return `${m}m ${s}s`;
	}

	function vibeMessage(s: SessionSummary): string {
		const agent = agentName(s.agent_type);
		const dur = formatDuration(s.duration_secs);
		if (s.status === 'failed') {
			return `${agent} ran into trouble after ${dur}`;
		}
		if (s.event_count <= 2) {
			return `${agent} wrapped up in ${dur} — quick one`;
		}
		if (s.duration_secs > 300) {
			return `${agent} just finished a ${dur} deep dive with ${s.event_count} actions`;
		}
		return `${agent} done in ${dur} · ${s.event_count} actions on ${s.title}`;
	}

	onMount(async () => {
		const unlisten = await listen<SessionSummary>('session-summary', (ev) => {
			const summary = ev.payload;
			toasts = [...toasts, summary];

			// Play sound
			if (summary.status === 'failed') {
				playError();
			} else {
				playComplete();
			}

			// Auto-dismiss after 6 seconds
			setTimeout(() => {
				toasts = toasts.filter(t => t.session_id !== summary.session_id);
			}, 6000);
		});
		return unlisten;
	});
</script>

{#if toasts.length > 0}
	<div class="toast-stack">
		{#each toasts as toast (toast.session_id)}
			<div
				class="vibe-toast"
				class:toast-error={toast.status === 'failed'}
				in:fly={{ y: -20, duration: 300 }}
				out:fade={{ duration: 200 }}
			>
				<div class="toast-icon">
					<span class="agent-emoji">{agentEmoji(toast.agent_type)}</span>
					{#if toast.status === 'failed'}
						<div class="icon-ring icon-error"></div>
					{:else}
						<div class="icon-ring icon-done"></div>
					{/if}
				</div>
				<div class="toast-body">
					<p class="toast-headline">{vibeMessage(toast)}</p>
					<div class="toast-meta">
						<span class="meta-pill">{formatDuration(toast.duration_secs)}</span>
						<span class="meta-pill">{toast.event_count} actions</span>
					</div>
				</div>
				<button
					class="toast-dismiss"
					onclick={() => { toasts = toasts.filter(t => t.session_id !== toast.session_id); }}
				>✕</button>
			</div>
		{/each}
	</div>
{/if}

<style>
	.toast-stack {
		position: absolute;
		bottom: 8px;
		left: 12px;
		right: 12px;
		display: flex;
		flex-direction: column;
		gap: 6px;
		z-index: 100;
		pointer-events: auto;
	}

	.vibe-toast {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 10px 12px;
		background: var(--card-bg);
		border: var(--card-border);
		border-left: 3px solid var(--color-success);
		border-radius: var(--btn-radius, 8px);
		box-shadow: var(--card-shadow), 0 4px 16px rgba(0,0,0,0.15);
		font-family: var(--font-ui);
		position: relative;
		overflow: hidden;
	}

	.vibe-toast::after {
		content: '';
		position: absolute;
		bottom: 0;
		left: 0;
		height: 2px;
		background: var(--color-success);
		animation: toast-progress 6s linear forwards;
	}

	.toast-error {
		border-left-color: var(--color-danger);
	}
	.toast-error::after {
		background: var(--color-danger);
	}

	@keyframes toast-progress {
		from { width: 100%; }
		to   { width: 0%; }
	}

	.toast-icon {
		position: relative;
		width: 28px;
		height: 28px;
		display: flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
	}

	.agent-emoji {
		font-size: 16px;
		z-index: 1;
	}

	.icon-ring {
		position: absolute;
		inset: 0;
		border-radius: 50%;
		opacity: 0.2;
	}
	.icon-done { background: var(--color-success); }
	.icon-error { background: var(--color-danger); }

	.toast-body {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.toast-headline {
		font-size: 12px;
		font-weight: 500;
		color: var(--color-text-primary);
		line-height: 1.3;
		margin: 0;
	}

	.toast-meta {
		display: flex;
		gap: 6px;
	}

	.meta-pill {
		font-size: 10px;
		font-family: var(--font-mono);
		color: var(--color-text-secondary);
		padding: 1px 6px;
		background: var(--input-bg);
		border-radius: 4px;
		border: 1px solid var(--color-border);
	}

	.toast-dismiss {
		all: unset;
		font-size: 11px;
		color: var(--color-text-secondary);
		opacity: 0;
		cursor: pointer;
		padding: 4px;
		transition: opacity 0.15s;
		flex-shrink: 0;
	}
	.vibe-toast:hover .toast-dismiss {
		opacity: 0.6;
	}
	.toast-dismiss:hover {
		opacity: 1 !important;
		color: var(--color-text-primary);
	}
</style>
