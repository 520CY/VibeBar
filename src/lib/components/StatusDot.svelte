<script lang="ts">
	import type { SessionStatus } from '../types';
	
	let { status = 'idle' }: { status: SessionStatus } = $props();

	function getStatusColor(status: SessionStatus): string {
		switch (status) {
			case 'running': return 'var(--color-success)';
			case 'waiting_approval': 
			case 'waiting_answer': return 'var(--color-warning)';
			case 'failed': return 'var(--color-danger)';
			case 'done': return 'var(--color-idle)';
			case 'idle': return 'var(--color-idle)';
			default: return 'var(--color-idle)';
		}
	}
	
	let pulse = $derived(status === 'running' || status === 'waiting_approval' || status === 'waiting_answer');
</script>

<div class="status-indicator">
	<div 
		class="dot" 
		class:pulse={pulse}
		style="background-color: {getStatusColor(status)}"
	></div>
</div>

<style>
	.status-indicator {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 14px;
		height: 14px;
	}
	
	.dot {
		width: 10px;
		height: 10px;
		border-radius: 50%;
		transition: background-color 0.3s ease;
	}
	
	.pulse {
		animation: pulse-animation 2s infinite cubic-bezier(0.4, 0, 0.6, 1);
	}
	
	@keyframes pulse-animation {
		0%, 100% {
			opacity: 1;
			transform: scale(1);
		}
		50% {
			opacity: 0.6;
			transform: scale(0.85);
		}
	}
</style>
