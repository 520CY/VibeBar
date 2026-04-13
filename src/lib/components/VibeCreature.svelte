<script lang="ts">
	import type { SessionStatus } from '../types';
	import { spring } from 'svelte/motion';
	import { onMount } from 'svelte';

	let { status = 'idle' as SessionStatus, agentType = '' } = $props();

	// Physics spring for mouse parallax
	const mouseXY = spring({ x: 0, y: 0 }, { stiffness: 0.1, damping: 0.25 });

	onMount(() => {
		const handleMouse = (e: MouseEvent) => {
			// Normalize window mouse movement (-1 to 1)
			const x = (e.clientX / window.innerWidth - 0.5) * 2;
			const y = (e.clientY / window.innerHeight - 0.5) * 2;
			mouseXY.set({ x, y });
		};
		window.addEventListener('mousemove', handleMouse);
		return () => window.removeEventListener('mousemove', handleMouse);
	});
</script>

<div class="creature-wrap" class:state-idle={status === 'idle'} class:state-running={status === 'running'} class:state-waiting={status === 'waiting_approval' || status === 'waiting_answer'} class:state-done={status === 'done'} class:state-failed={status === 'failed'} class:state-paused={status === 'paused'}>

	<!-- Body: a soft blob with slight parallax -->
	<div class="blob" style="transform: translate({$mouseXY.x * 2}px, {$mouseXY.y * 2}px)">
		<!-- Face: deeper parallax for 3D effect -->
		<div class="face" style="transform: translate({$mouseXY.x * 3.5}px, {$mouseXY.y * 3.5}px)">
			{#if status === 'idle'}
				<!-- Sleeping: closed eyes (lines) -->
				<div class="eyes closed">
					<span class="eye-line"></span>
					<span class="eye-line"></span>
				</div>
			{:else if status === 'running'}
				<!-- Working hard: focused eyes + typing mouth -->
				<div class="eyes open focused">
					<span class="eye-dot"></span>
					<span class="eye-dot"></span>
				</div>
				<div class="mouth typing">
					<span class="mouth-line"></span>
				</div>
			{:else if status === 'waiting_approval' || status === 'waiting_answer'}
				<!-- Waiting: big eyes looking at you -->
				<div class="eyes open big">
					<span class="eye-dot"></span>
					<span class="eye-dot"></span>
				</div>
				<div class="mouth worried">
					<span class="mouth-o"></span>
				</div>
			{:else if status === 'done'}
				<!-- Happy: arc eyes + smile -->
				<div class="eyes happy">
					<span class="eye-arc"></span>
					<span class="eye-arc"></span>
				</div>
				<div class="mouth happy">
					<span class="mouth-smile"></span>
				</div>
			{:else if status === 'failed'}
				<!-- Distressed: X eyes + sweat -->
				<div class="eyes upset">
					<span class="eye-x">×</span>
					<span class="eye-x">×</span>
				</div>
				<div class="mouth upset">
					<span class="mouth-wave"></span>
				</div>
			{:else if status === 'paused'}
				<!-- Paused: half-closed eyes, neutral mouth -->
				<div class="eyes paused-eyes">
					<span class="eye-half"></span>
					<span class="eye-half"></span>
				</div>
				<div class="mouth paused-mouth">
					<span class="mouth-line"></span>
				</div>
			{/if}
		</div>
	</div>

	<!-- Accessories floating around the blob -->
	{#if status === 'idle'}
		<div class="accessory zzz">
			<span>z</span><span>z</span><span>z</span>
		</div>
	{:else if status === 'running'}
		<div class="accessory sparks">
			<span class="spark">✦</span>
			<span class="spark s2">✦</span>
			<span class="spark s3">·</span>
		</div>
	{:else if status === 'waiting_approval' || status === 'waiting_answer'}
		<div class="accessory alert-bubble">
			<span>?</span>
		</div>
	{:else if status === 'done'}
		<div class="accessory confetti">
			<span class="conf c1">✦</span>
			<span class="conf c2">·</span>
			<span class="conf c3">✦</span>
		</div>
	{:else if status === 'failed'}
		<div class="accessory sweat">
			<span class="drop">💧</span>
		</div>
	{:else if status === 'paused'}
		<div class="accessory pause-icon">
			<span>⏸</span>
		</div>
	{/if}

</div>

<style>
	.creature-wrap {
		position: relative;
		width: 36px;
		height: 36px;
		display: flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
	}

	/* ── Blob body ── */
	.blob {
		width: 28px;
		height: 28px;
		border-radius: 50%;
		background: var(--color-island-bg-dark);
		border: 1.5px solid var(--color-border);
		display: flex;
		align-items: center;
		justify-content: center;
		position: relative;
		transition: transform 0.4s ease, background 0.3s ease, border-color 0.3s ease;
	}

	/* State-specific blob styles */
	.state-idle .blob {
		animation: idle-breathe 4s ease-in-out infinite;
	}

	.state-running .blob {
		border-color: var(--color-success);
		animation: run-bounce 0.6s ease-in-out infinite;
	}

	.state-waiting .blob {
		border-color: var(--color-warning);
		animation: wait-rock 1.2s ease-in-out infinite;
	}

	.state-done .blob {
		border-color: var(--color-success);
		animation: done-pop 0.5s cubic-bezier(0.34, 1.56, 0.64, 1) both;
	}

	.state-failed .blob {
		border-color: var(--color-danger);
		animation: fail-shake 0.5s ease-in-out;
	}

	/* ── Face container ── */
	.face {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 2px;
	}

	/* ── Eyes ── */
	.eyes {
		display: flex;
		gap: 6px;
		align-items: center;
		justify-content: center;
	}

	/* Closed eyes (sleeping) */
	.eye-line {
		display: block;
		width: 5px;
		height: 1.5px;
		background: var(--color-text-secondary);
		border-radius: 1px;
	}

	/* Open eyes (dots) */
	.eye-dot {
		display: block;
		width: 3px;
		height: 3px;
		border-radius: 50%;
		background: var(--color-text-primary);
		transition: all 0.2s ease;
	}

	/* Focused eyes (running) - slightly squished */
	.focused .eye-dot {
		width: 3px;
		height: 2.5px;
		border-radius: 1px;
	}

	/* Big eyes (waiting) */
	.big .eye-dot {
		width: 4px;
		height: 4px;
		animation: look-around 2s ease-in-out infinite;
	}

	/* Happy eyes (arcs) */
	.eye-arc {
		display: block;
		width: 5px;
		height: 2.5px;
		border-top: 1.5px solid var(--color-text-primary);
		border-radius: 50% 50% 0 0;
	}

	/* X eyes (failed) */
	.eye-x {
		font-size: 7px;
		font-weight: 800;
		color: var(--color-danger);
		line-height: 1;
		font-family: var(--font-mono);
	}

	/* ── Mouth ── */
	.mouth {
		display: flex;
		justify-content: center;
		margin-top: 1px;
	}

	.mouth-line {
		display: block;
		width: 4px;
		height: 1.5px;
		background: var(--color-text-secondary);
		border-radius: 1px;
		animation: typing-mouth 0.3s steps(2) infinite;
	}

	.mouth-o {
		display: block;
		width: 4px;
		height: 4px;
		border: 1px solid var(--color-text-secondary);
		border-radius: 50%;
	}

	.mouth-smile {
		display: block;
		width: 6px;
		height: 3px;
		border-bottom: 1.5px solid var(--color-text-primary);
		border-radius: 0 0 50% 50%;
	}

	.mouth-wave {
		display: block;
		width: 6px;
		height: 2px;
		border-bottom: 1.5px solid var(--color-danger);
		border-radius: 0;
		animation: wave-mouth 0.4s ease-in-out infinite;
	}

	/* ── Accessories ── */

	/* Zzz (idle) */
	.zzz {
		position: absolute;
		top: -2px;
		right: -4px;
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		font-family: var(--font-mono);
		color: var(--color-text-secondary);
		font-weight: 600;
		line-height: 1;
	}

	.zzz span {
		animation: float-z 3s ease-in-out infinite;
		opacity: 0;
	}
	.zzz span:nth-child(1) { font-size: 6px; animation-delay: 0s; }
	.zzz span:nth-child(2) { font-size: 7px; animation-delay: 0.6s; }
	.zzz span:nth-child(3) { font-size: 8px; animation-delay: 1.2s; }

	/* Sparks (running) */
	.sparks {
		position: absolute;
		inset: -4px;
		pointer-events: none;
	}

	.spark {
		position: absolute;
		font-size: 7px;
		color: var(--color-success);
		animation: spark-pop 1s ease-out infinite;
		opacity: 0;
	}
	.spark:nth-child(1) { top: 0; right: 2px; animation-delay: 0s; }
	.spark.s2 { bottom: 2px; left: 0; animation-delay: 0.4s; font-size: 5px; }
	.spark.s3 { top: 50%; right: -2px; animation-delay: 0.7s; }

	/* Alert bubble (waiting) */
	.alert-bubble {
		position: absolute;
		top: -6px;
		right: -2px;
		width: 14px;
		height: 14px;
		border-radius: 50%;
		background: var(--color-warning);
		display: flex;
		align-items: center;
		justify-content: center;
		font-size: 8px;
		font-weight: 800;
		color: #fff;
		font-family: var(--font-ui);
		animation: bubble-bounce 1s ease-in-out infinite;
	}

	/* Confetti (done) */
	.confetti {
		position: absolute;
		inset: -6px;
		pointer-events: none;
	}

	.conf {
		position: absolute;
		font-size: 8px;
		animation: confetti-burst 0.8s cubic-bezier(0.34, 1.56, 0.64, 1) both;
		opacity: 0;
	}
	.c1 { top: -4px; left: 50%; color: var(--color-success); animation-delay: 0.1s; }
	.c2 { bottom: 0; right: -2px; color: var(--color-accent); animation-delay: 0.2s; }
	.c3 { top: 30%; left: -4px; color: var(--color-warning); animation-delay: 0.3s; font-size: 6px; }

	/* Sweat drop (failed) */
	.sweat {
		position: absolute;
		top: 2px;
		right: -2px;
		pointer-events: none;
	}

	.drop {
		font-size: 8px;
		animation: drip 1.5s ease-in infinite;
	}

	/* ══════════════════════════════════════════
	   KEYFRAMES
	   ══════════════════════════════════════════ */

	@keyframes idle-breathe {
		0%, 100% { transform: scale(1) translateY(0); }
		50%       { transform: scale(1.03) translateY(-1px); }
	}

	@keyframes run-bounce {
		0%, 100% { transform: translateY(0) scaleY(1); }
		50%       { transform: translateY(-2px) scaleY(0.95); }
	}

	@keyframes wait-rock {
		0%, 100% { transform: rotate(0deg); }
		25%       { transform: rotate(-4deg); }
		75%       { transform: rotate(4deg); }
	}

	@keyframes done-pop {
		from { transform: scale(0.8); }
		to   { transform: scale(1); }
	}

	@keyframes fail-shake {
		0%, 100% { transform: translateX(0); }
		20%       { transform: translateX(-3px); }
		40%       { transform: translateX(3px); }
		60%       { transform: translateX(-2px); }
		80%       { transform: translateX(2px); }
	}

	@keyframes look-around {
		0%, 100% { transform: translateX(0); }
		30%       { transform: translateX(-1.5px); }
		70%       { transform: translateX(1.5px); }
	}

	@keyframes typing-mouth {
		0%  { width: 4px; }
		50% { width: 6px; }
	}

	@keyframes wave-mouth {
		0%, 100% { transform: scaleX(1); }
		50%       { transform: scaleX(0.6); }
	}

	@keyframes float-z {
		0%   { opacity: 0; transform: translate(0, 0) scale(0.5); }
		30%  { opacity: 0.7; }
		100% { opacity: 0; transform: translate(4px, -10px) scale(1); }
	}

	@keyframes spark-pop {
		0%   { opacity: 0; transform: scale(0); }
		40%  { opacity: 1; transform: scale(1.2); }
		100% { opacity: 0; transform: scale(0.5) translateY(-4px); }
	}

	@keyframes bubble-bounce {
		0%, 100% { transform: scale(1); }
		50%       { transform: scale(1.15); }
	}

	@keyframes confetti-burst {
		0%   { opacity: 0; transform: scale(0) translateY(0); }
		50%  { opacity: 1; transform: scale(1.3) translateY(-6px); }
		100% { opacity: 0; transform: scale(0.8) translateY(-10px); }
	}

	@keyframes drip {
		0%   { opacity: 0; transform: translateY(0); }
		20%  { opacity: 1; }
		100% { opacity: 0; transform: translateY(8px); }
	}

	/* ── Paused state ── */
	.state-paused .blob {
		background: radial-gradient(circle at 40% 35%,
			rgba(10, 132, 255, 0.25) 0%,
			var(--color-accent) 100%);
		animation: blob-breathe 4s ease-in-out infinite;
		filter: hue-rotate(200deg) brightness(0.9);
	}

	.paused-eyes {
		display: flex;
		gap: 6px;
		justify-content: center;
	}

	.eye-half {
		width: 5px;
		height: 2px;
		border-radius: 2px 2px 0 0;
		background: var(--color-text-primary);
		opacity: 0.6;
	}

	.paused-mouth .mouth-line {
		animation: none;
		opacity: 0.3;
	}

	.pause-icon {
		position: absolute;
		top: -2px;
		right: -4px;
		font-size: 8px;
		color: #0a84ff;
		animation: float-pause 2s ease-in-out infinite;
	}

	@keyframes float-pause {
		0%, 100% { transform: translateY(0); opacity: 0.7; }
		50%       { transform: translateY(-3px); opacity: 1; }
	}
</style>
