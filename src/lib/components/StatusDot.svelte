<script lang="ts">
	import type { SessionStatus } from '../types';
	
	let { status = 'idle' }: { status: SessionStatus } = $props();

	let isActive = $derived(
		status === 'running' || status === 'waiting_approval' || status === 'waiting_answer'
	);
</script>

<div class="status-indicator">
	{#if status === 'running'}
		<!-- Running: orbiting particle ring -->
		<div class="orbit-ring">
			<div class="orbit-dot"></div>
		</div>
		<div class="core core-running"></div>
	{:else if status === 'waiting_approval' || status === 'waiting_answer'}
		<!-- Waiting: pulsing alert ring -->
		<div class="alert-ring"></div>
		<div class="core core-waiting"></div>
	{:else if status === 'paused'}
		<!-- Paused: blue steady dot -->
		<div class="core core-paused">⏸</div>
	{:else if status === 'done'}
		<!-- Done: solid checkmark feel -->
		<div class="core core-done">
			<svg viewBox="0 0 12 12" width="8" height="8">
				<path d="M2.5 6 L5 8.5 L9.5 3.5" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
			</svg>
		</div>
	{:else if status === 'failed'}
		<!-- Failed: danger pip -->
		<div class="core core-failed">!</div>
	{:else}
		<!-- Idle: dim dot -->
		<div class="core core-idle"></div>
	{/if}
</div>

<style>
	.status-indicator {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 16px;
		height: 16px;
	}

	/* ── Core dot ── */
	.core {
		width: 8px;
		height: 8px;
		border-radius: 50%;
		display: flex;
		align-items: center;
		justify-content: center;
		transition: background-color 0.3s ease, transform 0.3s ease;
		position: relative;
		z-index: 2;
	}

	.core-running {
		background: var(--color-success);
		box-shadow: 0 0 6px var(--color-success);
		animation: breathe 2s ease-in-out infinite;
	}

	.core-waiting {
		background: var(--color-warning);
		box-shadow: 0 0 6px var(--color-warning);
		animation: throb 0.8s ease-in-out infinite;
	}

	.core-done {
		background: var(--color-idle);
		color: var(--color-island-bg);
		font-size: 6px;
		width: 10px;
		height: 10px;
	}

	.core-failed {
		background: var(--color-danger);
		color: #fff;
		font-size: 7px;
		font-weight: 800;
		width: 10px;
		height: 10px;
		font-family: var(--font-ui);
		animation: shake 0.4s ease-in-out;
	}

	.core-idle {
		background: var(--color-idle);
		opacity: 0.5;
	}

	.core-paused {
		background: #0a84ff;
		color: #fff;
		font-size: 5px;
		width: 10px;
		height: 10px;
		animation: breathe 3s ease-in-out infinite;
		box-shadow: 0 0 6px rgba(10, 132, 255, 0.4);
	}

	/* ── Orbit ring (running) ── */
	.orbit-ring {
		position: absolute;
		inset: 0;
		border-radius: 50%;
		animation: spin 1.8s linear infinite;
		z-index: 1;
	}

	.orbit-dot {
		position: absolute;
		top: 0;
		left: 50%;
		transform: translateX(-50%);
		width: 3px;
		height: 3px;
		border-radius: 50%;
		background: var(--color-success);
		opacity: 0.7;
	}

	/* ── Alert ring (waiting) ── */
	.alert-ring {
		position: absolute;
		inset: -1px;
		border-radius: 50%;
		border: 1.5px solid var(--color-warning);
		opacity: 0;
		animation: ring-expand 1.5s ease-out infinite;
		z-index: 1;
	}

	/* ── Keyframes ── */
	@keyframes breathe {
		0%, 100% { transform: scale(1); opacity: 1; }
		50%       { transform: scale(1.15); opacity: 0.8; }
	}

	@keyframes throb {
		0%, 100% { transform: scale(1); }
		50%       { transform: scale(1.25); }
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to   { transform: rotate(360deg); }
	}

	@keyframes ring-expand {
		0%   { transform: scale(0.8); opacity: 0.8; }
		100% { transform: scale(2.2); opacity: 0; }
	}

	@keyframes shake {
		0%, 100% { transform: translateX(0); }
		25%       { transform: translateX(-2px); }
		75%       { transform: translateX(2px); }
	}
</style>
