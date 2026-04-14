<script lang="ts">
	import { invoke } from '@tauri-apps/api/core';
	import { listen } from '@tauri-apps/api/event';
	import { onMount } from 'svelte';
	import { getCurrentWindow } from '@tauri-apps/api/window';

	const THEMES = [
		{ id: 'retro',  label: 'Retro Mac',  desc: '复古 • VT323 • CRT 绿' },
		{ id: 'dark',   label: 'Dark Modern', desc: '现代黑 • SF Pro • 圆角' },
		{ id: 'latte',  label: 'Latte ☕',    desc: '咖啡暖调 • DM Sans • 米白' },
		{ id: 'kawaii', label: 'Kawaii 🌸',   desc: '贴纸圆点 • Nunito • 粉系' },
		{ id: 'void',   label: 'Void 🌑',    desc: '玻璃拟态 • Inter • 纯黑' },
		{ id: 'msn',    label: 'Messenger 💬', desc: '经典千禧 • Tahoma • 纯蓝' },
		{ id: 'dmx',    label: 'TE-DMX 🎛️',   desc: '硬核工控 • Inter • 状态绿' },
		{ id: 'watercolor', label: 'Watercolor 🎨', desc: '书卷水彩 • Georgia • 墨色' },
	];

	let currentTheme = $state('retro');
	let lastError   = $state('');

	function showError(fn: string, e: unknown) {
		const msg = e instanceof Error ? e.message : String(e);
		lastError = `[${fn}] ${msg}`;
		console.error('[Settings]', fn, e);
	}
	let hookStatus   = $state('checking…');
	let logPath      = $state('');
	let logExists    = $state(false);

	// Position: 0.0 (left) → 0.5 (center, default) → 1.0 (right)
	let barPosition  = $state(0.5);
	let posMoving    = $state(false);
	let posDebounce: number;

	// Idle opacity: 0.0 (fully invisible) → 1.0 (fully visible). Default 0.08
	let idleOpacity  = $state(0.08);
	let opacityDebounce: number;

	// Bar width: expanded panel width
	let barWidth     = $state(396.0);
	let widthDebounce: number;

	// Sound effects
	let soundEnabled = $state(true);

	const PRESETS = [
		{ label: 'Left',   value: 0.08 },
		{ label: 'Center', value: 0.5  },
		{ label: 'Right',  value: 0.92 },
	];

	async function loadInfo() {
		currentTheme = await invoke<string>('get_theme').catch(() => 'retro');
		document.documentElement.dataset.theme = currentTheme;
		barPosition  = await invoke<number>('get_bar_position').catch(() => 0.5);
		idleOpacity  = await invoke<number>('get_idle_opacity').catch(() => 0.08);
		barWidth     = await invoke<number>('get_bar_width').catch(() => 396.0);
		soundEnabled = await invoke<boolean>('get_sound_enabled').catch(() => true);

		try {
			const info = await invoke<{ hook: boolean; log: string; log_exists: boolean }>('get_settings_info');
			hookStatus = info.hook ? 'Active ✓' : 'Not installed';
			logPath    = info.log;
			logExists  = info.log_exists;
		} catch { /* ignore */ }
	}

	async function selectTheme(id: string) {
		try {
			await invoke('set_theme', { theme: id });
			currentTheme = id;
			document.documentElement.dataset.theme = id;
			lastError = '';
		} catch (e) {
			showError('set_theme', e);
		}
	}

	async function openLog() {
		await invoke('open_log_file');
	}

	async function reinject() {
		await invoke('inject_hooks');
		hookStatus = 'Re-injected ✓';
	}

	// Called on every slider input event — moves bar immediately
	async function onPositionInput(e: Event) {
		const v = parseFloat((e.target as HTMLInputElement).value);
		barPosition = v;
		posMoving = true;
		clearTimeout(posDebounce);
		// Move bar live
		await invoke('set_bar_position', { xPercent: v }).catch(console.error);
		// Hide "moving" indicator after settle
		posDebounce = window.setTimeout(() => { posMoving = false; }, 500);
	}

	async function snapTo(value: number) {
		barPosition = value;
		posMoving  = true;
		await invoke('set_bar_position', { xPercent: value }).catch(console.error);
		window.setTimeout(() => { posMoving = false; }, 600);
	}

	// Opacity slider: change is instant, debounce the Rust call by 80ms
	function onOpacityInput(e: Event) {
		const v = parseFloat((e.target as HTMLInputElement).value);
		idleOpacity = v;
		clearTimeout(opacityDebounce);
		opacityDebounce = window.setTimeout(() => {
			invoke('set_idle_opacity', { opacity: v })
				.then(() => { lastError = ''; })
				.catch(e => showError('set_idle_opacity', e));
		}, 80);
	}

	function onWidthInput(e: Event) {
		const v = parseFloat((e.target as HTMLInputElement).value);
		barWidth = v;
		clearTimeout(widthDebounce);
		widthDebounce = window.setTimeout(() => {
			invoke('set_bar_width', { width: v })
				.then(() => { lastError = ''; })
				.catch(e => showError('set_bar_width', e));
		}, 60);
	}

	onMount(async () => {
		await loadInfo();
		// sync theme changes from other windows
		const unlisten = await listen<string>('theme-changed', (ev) => {
			currentTheme = ev.payload;
			document.documentElement.dataset.theme = ev.payload;
		});
		// sync opacity changes (e.g. if multiple settings windows open)
		const unlistenOp = await listen<number>('opacity-changed', (ev) => {
			idleOpacity = ev.payload;
		});
		const unlistenWidth = await listen<number>('width-changed', (ev) => {
			barWidth = ev.payload;
		});
		const unlistenSound = await listen<boolean>('sound-changed', (ev) => {
			soundEnabled = ev.payload;
		});
		return () => { unlisten(); unlistenOp(); unlistenWidth(); unlistenSound(); };
	});
</script>

<div class="settings-root">
	<header class="settings-header">
		<span class="logo">⬡ VibeBar</span>
		<span class="version text-muted">v0.1.0</span>
	</header>

	{#if lastError}
		<div class="error-bar">{lastError}</div>
	{/if}



	<!-- Position picker -->
	<section class="section">
		<h2 class="section-title">Bar Position</h2>
		<!--  Visual mini-screen mockup  -->
		<div class="pos-preview">
			<div class="pos-screen">
				<!-- Moving pill indicator -->
				<div
					class="pos-pill"
					class:pos-pill-moving={posMoving}
					style="left: calc({barPosition * 100}% - 22px)"
				></div>
			</div>
		</div>
		<!-- Slider -->
		<input
			type="range"
			class="pos-slider"
			min="0" max="1" step="0.01"
			value={barPosition}
			oninput={onPositionInput}
		/>
		<!-- Snap presets -->
		<div class="pos-presets">
			{#each PRESETS as p}
				<button
					class="pos-preset"
					class:active={Math.abs(barPosition - p.value) < 0.03}
					onclick={() => snapTo(p.value)}
				>{p.label}</button>
			{/each}
		</div>
	</section>

	<!-- Idle Opacity picker -->
	<section class="section">
		<h2 class="section-title">Idle Opacity
			<span class="opacity-value">{Math.round(idleOpacity * 100)}%</span>
		</h2>
		<p class="section-hint">When no agent is running, how visible the bar is</p>
		<input
			type="range"
			class="pos-slider"
			min="0" max="1" step="0.01"
			value={idleOpacity}
			oninput={onOpacityInput}
		/>
		<div class="pos-presets">
			<button class="pos-preset" class:active={idleOpacity < 0.01} onclick={() => { idleOpacity = 0; invoke('set_idle_opacity', { opacity: 0 }); }}>Hidden</button>
			<button class="pos-preset" class:active={Math.abs(idleOpacity - 0.08) < 0.02} onclick={() => { idleOpacity = 0.08; invoke('set_idle_opacity', { opacity: 0.08 }); }}>Stealth</button>
			<button class="pos-preset" class:active={Math.abs(idleOpacity - 0.25) < 0.03} onclick={() => { idleOpacity = 0.25; invoke('set_idle_opacity', { opacity: 0.25 }); }}>Subtle</button>
			<button class="pos-preset" class:active={idleOpacity > 0.8} onclick={() => { idleOpacity = 1.0; invoke('set_idle_opacity', { opacity: 1.0 }); }}>Visible</button>
		</div>
	</section>

	<!-- Bar Width picker -->
	<section class="section">
		<h2 class="section-title">Expanded Width
			<span class="opacity-value">{Math.round(barWidth)}px</span>
		</h2>
		<p class="section-hint">Size of the panel when displaying active tasks</p>
		<input
			type="range"
			class="pos-slider"
			min="200" max="800" step="4"
			value={barWidth}
			oninput={onWidthInput}
		/>
		<div class="pos-presets">
			<button class="pos-preset" class:active={barWidth === 236} onclick={() => { barWidth = 236; invoke('set_bar_width', { width: 236 }); }}>Mini</button>
			<button class="pos-preset" class:active={barWidth === 396} onclick={() => { barWidth = 396; invoke('set_bar_width', { width: 396 }); }}>Default</button>
			<button class="pos-preset" class:active={barWidth === 520} onclick={() => { barWidth = 520; invoke('set_bar_width', { width: 520 }); }}>Wide</button>
			<button class="pos-preset" class:active={barWidth === 800} onclick={() => { barWidth = 800; invoke('set_bar_width', { width: 800 }); }}>Max</button>
		</div>
	</section>

	<!-- Theme picker -->
	<section class="section">
		<h2 class="section-title">Theme</h2>
		<div class="theme-grid">
			{#each THEMES as t}
				<button
					class="theme-card"
					class:active={currentTheme === t.id}
					data-theme-preview={t.id}
					onclick={() => selectTheme(t.id)}
				>
					<div class="theme-swatch" data-theme={t.id}>
						<div class="swatch-bar"></div>
						<div class="swatch-pill"></div>
					</div>
					<div class="theme-info">
						<span class="theme-name">{t.label}</span>
						<span class="theme-desc">{t.desc}</span>
					</div>
					{#if currentTheme === t.id}
						<span class="active-badge">✓</span>
					{/if}
				</button>
			{/each}
		</div>
	</section>

	<!-- Sound Toggle -->
	<section class="section">
		<h2 class="section-title">Sound Effects</h2>
		<div class="toggle-row">
			<span class="toggle-label">Play sounds on events</span>
			<button
				class="toggle-switch"
				class:toggle-on={soundEnabled}
				onclick={() => { soundEnabled = !soundEnabled; invoke('set_sound_enabled', { enabled: soundEnabled }); }}
				role="switch"
				aria-checked={soundEnabled}
			>
				<span class="toggle-knob"></span>
			</button>
		</div>
		<p class="section-hint">Plays notification tones when agents need attention or finish tasks. Tone varies by theme.</p>
	</section>

	<!-- Status -->
	<section class="section">
		<h2 class="section-title">Status</h2>
		<div class="info-rows">
			<div class="info-row">
				<span class="info-label">Hook server</span>
				<span class="info-value mono">Port 19876</span>
			</div>
			<div class="info-row">
				<span class="info-label">Hooks</span>
				<span class="info-value">{hookStatus}</span>
			</div>
			{#if logPath}
				<div class="info-row">
					<span class="info-label">Permission log</span>
					<span class="info-value mono truncate">{logPath}</span>
				</div>
			{/if}
		</div>
	</section>

	<!-- Actions -->
	<section class="section actions-row">
		<button class="btn btn-secondary" onclick={reinject}>Re-inject Hooks</button>
		{#if logExists}
			<button class="btn btn-secondary" onclick={openLog}>Open Log</button>
		{/if}
	</section>
</div>

<style>
	:global(html, body) {
		margin: 0;
		overflow: hidden;
		background: var(--color-island-bg);
	}

	.settings-root {
		width: 100vw;
		height: 100vh;
		background: var(--color-island-bg);
		color: var(--color-text-primary);
		font-family: var(--font-ui);
		display: flex;
		flex-direction: column;
		gap: 0;
		overflow-y: auto;
		padding: 24px 20px 20px;
		box-sizing: border-box;
	}

	.settings-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-bottom: 20px;
		padding-bottom: 12px;
		border-bottom: 1px solid var(--color-border);
	}

	.error-bar {
		background: rgba(255, 60, 60, 0.15);
		border: 1px solid rgba(255, 60, 60, 0.4);
		color: #ff6b6b;
		font-size: 11px;
		font-family: var(--font-mono);
		padding: 6px 10px;
		border-radius: 6px;
		margin-bottom: 12px;
		word-break: break-all;
	}

	.logo {
		font-size: 18px;
		font-weight: 700;
		font-family: var(--font-ui);
		letter-spacing: 0.05em;
	}

	.version {
		font-size: 12px;
		font-family: var(--font-mono);
	}

	.section {
		margin-bottom: 20px;
	}

	.section-title {
		font-size: 11px;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.1em;
		color: var(--color-text-secondary);
		margin-bottom: 10px;
	}

	/* Theme grid */
	.theme-grid {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.theme-card {
		all: unset;
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 9px 12px;
		border-radius: var(--btn-radius, 6px);
		border: 1px solid var(--color-border);
		background: var(--card-bg);
		cursor: pointer;
		transition: background 0.15s, border-color 0.15s;
		position: relative;
	}

	.theme-card:hover {
		background: var(--color-island-shell);
		border-color: var(--color-text-secondary);
	}

	.theme-card.active {
		border-color: var(--color-accent);
		background: var(--color-island-shell);
	}

	/* Mini theme swatch preview */
	.theme-swatch {
		width: 36px;
		height: 28px;
		border-radius: 4px;
		overflow: hidden;
		flex-shrink: 0;
		position: relative;
		border: 1px solid rgba(0,0,0,0.15);
	}

	/* Use data-theme on the swatch to show each theme's colors inline */
	.theme-swatch[data-theme="retro"] { background: #D8D4C6; }
	.theme-swatch[data-theme="dark"]  { background: #000; }
	.theme-swatch[data-theme="latte"] { background: #F4F0EA; }
	.theme-swatch[data-theme="kawaii"]{ background: #F8F6F0; }
	.theme-swatch[data-theme="void"]  { background: #050505; }
	.theme-swatch[data-theme="msn"]   { background: #FCFCFC; }
	.theme-swatch[data-theme="dmx"]   { background: #080809; }
	.theme-swatch[data-theme="watercolor"] { background: #fef5f5; }

	.swatch-bar {
		position: absolute;
		top: 0; left: 0; right: 0;
		height: 7px;
	}
	.theme-swatch[data-theme="retro"]  .swatch-bar { background: #C4C0B3; }
	.theme-swatch[data-theme="dark"]   .swatch-bar { background: #1c1c1e; }
	.theme-swatch[data-theme="latte"]  .swatch-bar { background: #E0CDBD; }
	.theme-swatch[data-theme="kawaii"] .swatch-bar { background: #EDE8DF; }
	.theme-swatch[data-theme="void"]   .swatch-bar { background: rgba(255,255,255,0.05); }
	.theme-swatch[data-theme="msn"]    .swatch-bar { background: #0054E3; }
	.theme-swatch[data-theme="dmx"]    .swatch-bar { background: #141416; }
	.theme-swatch[data-theme="watercolor"] .swatch-bar { background: #f8ebeb; }

	.swatch-pill {
		position: absolute;
		top: 50%; left: 50%;
		transform: translate(-50%, -30%);
		width: 18px;
		height: 6px;
		border-radius: 3px;
	}
	.theme-swatch[data-theme="retro"]  .swatch-pill { background: #0f0f0f; }
	.theme-swatch[data-theme="dark"]   .swatch-pill { background: #0a84ff; }
	.theme-swatch[data-theme="latte"]  .swatch-pill { background: #8A9DB0; }
	.theme-swatch[data-theme="kawaii"] .swatch-pill { background: #FF8FA3; }
	.theme-swatch[data-theme="void"]   .swatch-pill { background: rgba(255,255,255,0.35); }
	.theme-swatch[data-theme="msn"]    .swatch-pill { background: #7DDA3F; }
	.theme-swatch[data-theme="dmx"]    .swatch-pill { background: #73A881; }
	.theme-swatch[data-theme="watercolor"] .swatch-pill { background: #c93f32; }

	.theme-info {
		display: flex;
		flex-direction: column;
		gap: 2px;
		flex: 1;
		min-width: 0;
	}

	.theme-name {
		font-size: 14px;
		font-weight: 600;
		color: var(--color-text-primary);
	}

	.theme-desc {
		font-size: 11px;
		color: var(--color-text-secondary);
		font-family: var(--font-mono);
	}

	.active-badge {
		font-size: 13px;
		color: var(--color-accent);
		font-weight: 700;
		flex-shrink: 0;
	}

	/* Info rows */
	.info-rows {
		display: flex;
		flex-direction: column;
		gap: 0;
		border: 1px solid var(--color-border);
		border-radius: var(--btn-radius, 4px);
		overflow: hidden;
		background: var(--card-bg);
	}

	.info-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 8px 12px;
		gap: 12px;
		border-bottom: 1px solid var(--color-border);
	}

	.info-row:last-child { border-bottom: none; }

	.info-label {
		font-size: 13px;
		color: var(--color-text-secondary);
		flex-shrink: 0;
	}

	.info-value {
		font-size: 13px;
		color: var(--color-text-primary);
		text-align: right;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.mono { font-family: var(--font-mono); font-size: 12px; }

	.actions-row {
		display: flex;
		gap: 8px;
		flex-wrap: wrap;
	}

	/* ── Position picker ── */
	.pos-preview {
		background: rgba(0,0,0,0.15);
		border-radius: 8px;
		padding: 10px 8px 8px;
		margin-bottom: 10px;
		border: 1px solid var(--color-border);
	}

	/* Mini screen bar that shows where the pill sits */
	.pos-screen {
		position: relative;
		height: 18px;
		background: rgba(255,255,255,0.05);
		border-radius: 4px;
		overflow: visible;
	}

	/* The moving pill representation */
	.pos-pill {
		position: absolute;
		top: 2px;
		width: 44px;
		height: 14px;
		border-radius: 99px;
		background: var(--color-accent, rgba(255,255,255,0.7));
		transition: left 0.18s cubic-bezier(0.34, 1.56, 0.64, 1);
		opacity: 0.9;
	}
	.pos-pill.pos-pill-moving {
		opacity: 1;
		box-shadow: 0 0 8px 2px var(--color-accent, rgba(255,255,255,0.4));
	}

	/* Range input — custom cross-browser */
	.pos-slider {
		-webkit-appearance: none;
		appearance: none;
		width: 100%;
		height: 4px;
		border-radius: 99px;
		background: rgba(255,255,255,0.15);
		outline: none;
		cursor: pointer;
		margin-bottom: 10px;
	}
	.pos-slider::-webkit-slider-thumb {
		-webkit-appearance: none;
		width: 18px;
		height: 18px;
		border-radius: 50%;
		background: var(--color-accent, #fff);
		cursor: grab;
		transition: transform 0.15s ease;
		box-shadow: 0 1px 4px rgba(0,0,0,0.4);
	}
	.pos-slider::-webkit-slider-thumb:active {
		cursor: grabbing;
		transform: scale(1.2);
	}

	/* Snap preset buttons */
	.pos-presets {
		display: flex;
		gap: 6px;
	}
	.pos-preset {
		flex: 1;
		padding: 5px 0;
		border: 1px solid var(--color-border);
		border-radius: 6px;
		background: var(--card-bg);
		color: var(--color-text-secondary);
		font-size: 12px;
		cursor: pointer;
		transition: all 0.15s ease;
		font-family: var(--font-ui);
	}
	.pos-preset:hover {
		background: var(--color-island-shell);
		color: var(--color-text-primary);
	}
	.pos-preset.active {
		border-color: var(--color-accent);
		color: var(--color-accent);
		background: var(--color-island-shell);
		font-weight: 600;
	}

	/* Opacity section */
	.opacity-value {
		float: right;
		font-size: 12px;
		font-weight: 500;
		color: var(--color-accent);
		font-family: var(--font-mono);
		letter-spacing: 0;
		text-transform: none;
	}

	.section-hint {
		font-size: 11px;
		color: var(--color-text-secondary);
		margin: -6px 0 10px;
		line-height: 1.4;
	}

	/* Toggle switch */
	.toggle-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 8px 0;
	}

	.toggle-label {
		font-size: 13px;
		color: var(--color-text-primary);
	}

	.toggle-switch {
		all: unset;
		position: relative;
		width: 40px;
		height: 22px;
		border-radius: 99px;
		background: var(--color-idle);
		cursor: pointer;
		transition: background 0.2s ease;
		flex-shrink: 0;
	}

	.toggle-switch.toggle-on {
		background: var(--color-success);
	}

	.toggle-knob {
		position: absolute;
		top: 2px;
		left: 2px;
		width: 18px;
		height: 18px;
		border-radius: 50%;
		background: #fff;
		box-shadow: 0 1px 3px rgba(0,0,0,0.3);
		transition: transform 0.2s cubic-bezier(0.34, 1.56, 0.64, 1);
	}

	.toggle-on .toggle-knob {
		transform: translateX(18px);
	}
</style>
