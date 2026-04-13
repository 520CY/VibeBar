<script lang="ts">
    import PermissionCard from '$lib/components/PermissionCard.svelte';
    import QuestionCard from '$lib/components/QuestionCard.svelte';
    import SessionList from '$lib/components/SessionList.svelte';
    import StatusDot from '$lib/components/StatusDot.svelte';
    import VibeSummary from '$lib/components/VibeSummary.svelte';
    import VibeCreature from '$lib/components/VibeCreature.svelte';
    import { sessionStore } from '$lib/store.svelte';
    import { playNotify, setSoundEnabled, setSoundTheme } from '$lib/sound';
    import { formatElapsed } from '$lib/utils';
    import type { CostSummary } from '$lib/types';
    import { invoke } from '@tauri-apps/api/core';
    import { getCurrentWindow } from '@tauri-apps/api/window';
    import { spring } from 'svelte/motion';

    let sessions       = $derived(sessionStore.sessions);
    let activeSession  = $derived(sessionStore.activeSession);
    let pendingInteraction = $derived(activeSession?.pending_interaction);
    let status         = $derived(activeSession?.status ?? 'idle');
    let isRunning      = $derived(sessions.some(s => s.status === 'running' || s.status === 'paused' || s.pending_interaction));
    let hasPending     = $derived(!!pendingInteraction);

    // hover from inside the island area
    let isDragging = $state(false);
    let recentDone = $state(false);
    let hovered    = $state(false);  // mouse inside island → expand
    let showConfetti = $state(false);
    let showConfetti = $state(false);
    let showGlow     = $state(false);

    // Physics spring for dynamic island expansion (0 = collapsed, 1 = expanded)
    const expandSpring = spring(0, { stiffness: 0.08, damping: 0.35 });
    $effect(() => {
        expandSpring.set(expanded ? 1 : 0);
    });

    // Tick every second for elapsed timer
    let now = $state(new Date());
    $effect(() => {
        const id = setInterval(() => { now = new Date(); }, 1000);
        return () => clearInterval(id);
    });

    // Elapsed time for collapsed pill
    let elapsedText = $derived(() => {
        if (!activeSession) return '';
        return formatElapsed(activeSession.started_at, now);
    });

    // Agent switcher state
    let switcherOpen = $state(false);

    // Cost tracking
    let costData = $state<CostSummary | null>(null);
    let costLabel = $derived(() => {
        if (!costData) return '';
        if (costData.estimated_cost_usd === 0) return '$0.00';
        if (costData.estimated_cost_usd < 0.01) return '<$0.01';
        return `$${costData.estimated_cost_usd.toFixed(2)}`;
    });
    let tokenLabel = $derived(() => {
        if (!costData) return '';
        if (costData.total_tokens === 0) return '0';
        const t = costData.total_tokens;
        if (t < 1000) return `${t}`;
        if (t < 1_000_000) return `${(t / 1000).toFixed(1)}K`;
        return `${(t / 1_000_000).toFixed(2)}M`;
    });

    async function refreshCost() {
        try {
            costData = await invoke<CostSummary>('get_cost_summary');
        } catch { /* not fatal */ }
    }

    // Load cost on startup + poll every 30s
    $effect(() => {
        refreshCost();
        const id = setInterval(refreshCost, 30000);
        return () => clearInterval(id);
    });

    // Watch for transition to done — trigger confetti
    $effect(() => {
        if (status === 'done') {
            recentDone = true;
            showConfetti = true;
            const confettiTimer = setTimeout(() => { showConfetti = false; }, 2000);
            const timer = setTimeout(() => {
                recentDone = false;
            }, 10000);
            return () => { clearTimeout(timer); clearTimeout(confettiTimer); };
        } else if (status === 'running') {
            recentDone = false;
        }
    });

    // Watch for pending — trigger glow
    $effect(() => {
        if (hasPending) {
            showGlow = true;
        } else {
            // Fade out glow after a delay
            const t = setTimeout(() => { showGlow = false; }, 500);
            return () => clearTimeout(t);
        }
    });

    let expanded = $derived(hasPending || hovered || (switcherOpen && !hovered));
    let appState = $derived(
        expanded ? 'expanded' : (isRunning || recentDone || status === 'paused' ? 'running' : 'idle')
    );

    // Label shown on collapsed pill
    let collapsedLabel = $derived(() => {
        if (!activeSession) return '';
        if (activeSession.current_step) return activeSession.current_step;
        return activeSession.title;
    });

    // Sync OS window size with island state
    let shrinkTimer: number | undefined;
    $effect(() => {
        const state = appState;
        if (state === 'expanded') {
            clearTimeout(shrinkTimer);
            invoke('set_window_size', { appState: state }).catch(console.error);
        } else {
            shrinkTimer = window.setTimeout(() => {
                invoke('set_window_size', { appState: state }).catch(console.error);
            }, 450);
        }
    });

    // Listen for window move events — debounce and persist position
    $effect(() => {
        let saveTimer: number;
        const appWindow = getCurrentWindow();
        const unlisten = appWindow.onMoved(({ payload: pos }) => {
            isDragging = true;
            clearTimeout(saveTimer);
            saveTimer = window.setTimeout(() => {
                isDragging = false;
                invoke('save_position', { x: pos.x, y: pos.y }).catch(console.error);
            }, 300);
        });
        return () => { unlisten.then(fn => fn()); };
    });

    // Load settings from config on startup
    $effect(() => {
        invoke<number>('get_idle_opacity')
            .then(v => document.documentElement.style.setProperty('--idle-opacity', String(v)))
            .catch(() => {});

        // Load sound + theme settings
        invoke<boolean>('get_sound_enabled').then(v => setSoundEnabled(v)).catch(() => {});
        invoke<string>('get_theme').then(t => setSoundTheme(t)).catch(() => {});

        // Dynamic import to avoid SSR issues
        import('@tauri-apps/api/event').then(({ listen }) => {
            listen<number>('opacity-changed', (ev) => {
                document.documentElement.style.setProperty('--idle-opacity', String(ev.payload));
            });
            listen<number>('width-changed', () => {
                invoke('set_window_size', { appState }).catch(console.error);
            });
            listen<string>('theme-changed', (ev) => {
                setSoundTheme(ev.payload);
                document.documentElement.dataset.theme = ev.payload;
            });
            listen<boolean>('sound-changed', (ev) => {
                setSoundEnabled(ev.payload);
            });
        });
    });

    // Play notification sound when a permission/question arrives
    $effect(() => {
        if (hasPending) {
            playNotify();
        }
    });

    // Call this on mousedown in the pill bar to start window drag.
    // startDragging() directly invokes [NSWindow performWindowDragWithEvent:],
    // which is far more reliable than data-tauri-drag-region (which depends on
    // Tauri's JS injection and is affected by our passthrough polling delay).
    async function startPillDrag(e: MouseEvent) {
        if (e.button !== 0) return;               // left button only
        if ((e.target as HTMLElement).closest('button, [data-no-drag]')) return;
        e.preventDefault();
        try {
            await getCurrentWindow().startDragging();
        } catch (err) {
            console.error('[VibeBar] startDragging failed:', err);
        }
    }

    // ── Right-click context menu ──────────────────────────────────────
    let ctxMenu = $state({ open: false, x: 0, y: 0 });

    function openCtxMenu(e: MouseEvent) {
        e.preventDefault();
        hovered = true;  // keep window expanded while menu is open
        // Anchor menu just below the pill (y=38) instead of at cursor y,
        // so it's always visible regardless of window height.
        ctxMenu = { open: true, x: e.clientX, y: 38 };
    }

    function closeCtxMenu() {
        ctxMenu = { ...ctxMenu, open: false };
        // Release hover a tick later so the window can start collapsing
        // only after the menu is gone.
        setTimeout(() => { hovered = false; }, 50);
    }

    async function ctxSettings() {
        closeCtxMenu();
        await invoke('open_settings').catch(console.error);
    }

    async function ctxReinject() {
        closeCtxMenu();
        await invoke('inject_hooks', { port: 19876 }).catch(console.error);
    }

    function ctxQuit() {
        closeCtxMenu();
        invoke('quit_app').catch(() => window.close());
    }

    // Agent switcher
    function openSwitcher() {
        if (sessions.length > 1) {
            switcherOpen = !switcherOpen;
        }
    }

    function switchToSession(idx: number) {
        if (idx >= 0 && idx < sessions.length) {
            sessionStore.focusSession(sessions[idx].id);
            switcherOpen = false;
        }
    }

    function agentIcon(type: string): string {
        switch (type) {
            case 'codex':       return '⧡';
            case 'gemini':      return '✴';
            case 'cursor':      return '⊙';
            case 'opencode':    return '⎔';
            case 'claude_code':
            default:            return '▲';
        }
    }

    // Pause / Resume
    let isPaused = $derived(activeSession?.status === 'paused');

    async function togglePause() {
        if (!activeSession) return;
        if (isPaused) {
            await invoke('resume_session', { sessionId: activeSession.id });
        } else if (status === 'running') {
            await invoke('pause_session', { sessionId: activeSession.id });
            invoke('haptic_feedback', { pattern: 'levelChange' }).catch(() => {});
        }
    }
</script>

<!-- The OS window IS the island — Dynamic Island style -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
    class="island"
    class:expanded
    class:has-pending={hasPending}
    class:running-state={isRunning && !hasPending && !isPaused}
    class:dragging={isDragging}
    class:glow-effect={showGlow}
    class:paused-state={isPaused}
    style="--spring: {$expandSpring};"
    onmouseenter={() => (hovered = true)}
    onmouseleave={() => { if (!ctxMenu.open && !switcherOpen) hovered = false; }}
>
    <!-- ── ALWAYS VISIBLE HEADER ── -->
    <div class="island-header" class:header-dragging={isDragging} onmousedown={startPillDrag} oncontextmenu={openCtxMenu}>
        <div class="flex items-center gap-2 drag-region">
            <VibeCreature {status} agentType={activeSession?.agent_type ?? ''} />
            <div class="header-text">
                <span class="text-sm truncate pill-label" style="font-weight:600; max-width: 150px;">
                    {#if hasPending}
                        Action Required
                    {:else if activeSession}
                        <!-- svelte-ignore a11y_click_events_have_key_events -->
                        <!-- svelte-ignore a11y_no_static_element_interactions -->
                        <span onclick={openSwitcher} data-no-drag style="cursor: pointer;">{collapsedLabel()}</span>
                    {:else}
                        VibeBar
                    {/if}
                </span>
                <span class="text-xs text-muted">
                    {#if sessions.length > 0}
                        {sessions.length} session{sessions.length !== 1 ? 's' : ''}
                    {:else}
                        Ready
                    {/if}
                </span>
            </div>
        </div>
        <div class="header-badges drag-region">
            {#if activeSession && (status === 'running' || status === 'paused')}
                <button class="pause-btn" class:pause-active={isPaused} onclick={togglePause}
                    title={isPaused ? 'Resume Agent' : 'Pause Agent'}>
                    {isPaused ? '▶' : '⏸'}
                </button>
            {/if}
            {#if costLabel()}
                <span class="header-cost" title="{tokenLabel()} tokens">{costLabel()}</span>
            {/if}
            {#if activeSession && (status === 'running' || status === 'paused' || status === 'waiting_approval' || status === 'waiting_answer')}
                <span class="header-elapsed" class:elapsed-paused={isPaused} class:elapsed-pending={hasPending}>{elapsedText()}</span>
            {/if}
        </div>
    </div>

    <!-- ── EXPANDED BODY ── -->
    <div class="expanded-content">
        <div class="island-body">
            {#if hasPending}
                {#if pendingInteraction!.interaction_type === 'permission'}
                    <PermissionCard session={activeSession!} />
                {:else if pendingInteraction!.interaction_type === 'question'}
                    <QuestionCard session={activeSession!} />
                {/if}
            {:else}
                <SessionList />
            {/if}
        </div>
        <VibeSummary />
    </div>

    <!-- ── Confetti burst on done ── -->
    {#if showConfetti}
        <div class="confetti-burst">
            {#each Array(12) as _, i}
                <span class="confetti-piece" style="--i:{i}">✦</span>
            {/each}
        </div>
    {/if}
</div>

<!-- ── Agent Switcher popup ── -->
{#if switcherOpen}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div class="ctx-backdrop" onmousedown={() => { switcherOpen = false; hovered = false; }}></div>
    <nav class="switcher-menu" role="menu">
        {#each sessions as s, idx (s.id)}
            <button
                class="switcher-item"
                class:switcher-active={activeSession?.id === s.id}
                onclick={() => switchToSession(idx)}
                role="menuitem"
            >
                <span class="switcher-icon">{agentIcon(s.agent_type)}</span>
                <span class="switcher-title truncate">{s.title}</span>
                <StatusDot status={s.status} />
                <kbd class="switcher-key">⌘{idx + 1}</kbd>
            </button>
        {/each}
    </nav>
{/if}

<!-- ── Right-click context menu ── -->
{#if ctxMenu.open}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div class="ctx-backdrop" onmousedown={closeCtxMenu}></div>
    <nav
        class="ctx-menu"
        style="left:{ctxMenu.x}px; top:{ctxMenu.y}px"
        role="menu"
    >
        <button class="ctx-item" onclick={ctxSettings} role="menuitem">
            <span class="ctx-icon">⚙</span>
            <span>Settings</span>
            <kbd>⌘⇧R</kbd>
        </button>
        <button class="ctx-item" onclick={ctxReinject} role="menuitem">
            <span class="ctx-icon">↺</span>
            <span>Re-inject Hooks</span>
        </button>
        <div class="ctx-sep"></div>
        <button class="ctx-item ctx-danger" onclick={ctxQuit} role="menuitem">
            <span class="ctx-icon">⏻</span>
            <span>Quit VibeBar</span>
        </button>
    </nav>
{/if}

<style>
    /* ════════════════════════════════════════════════
       DYNAMIC ISLAND — macOS VibeBar
       Window = visible pill + 8px padding each side
    ════════════════════════════════════════════════ */
    :global(html, body) {
        margin: 0;
        overflow: hidden;
        background: transparent;
    }

    /* ── Keyframes ── */

    /* Running: shimmer light sweeps across the pill left → right */
    @keyframes shimmer-sweep {
        0%   { transform: translateX(-120%); }
        100% { transform: translateX(220%);  }
    }

    /* Pending: amber glow pulses on the pill background */
    @keyframes pending-pulse {
        0%, 100% { background-color: var(--color-island-bg); }
        50%       { background-color: #7a3800; }
    }

    /* Running: tiny breathing scale so it feels alive */
    @keyframes running-breathe {
        0%, 100% { transform: scaleX(1); }
        50%       { transform: scaleX(1.012); }
    }

    /* Expand-in for content */
    @keyframes ripple-in {
        from { transform: scale(0.88); opacity: 0; }
        to   { transform: scale(1);    opacity: 1; }
    }

    /* ── Island container ── */
    .island {
        pointer-events: all;
        position: fixed;
        top: 0; left: 8px; right: 8px;
        height: 46px;
        overflow: hidden;
        cursor: default;
        box-shadow: none;
        border-radius: 100px;

        /* ── STATE 1: Silent (default — no agent running)
           Nearly invisible: opacity controlled by --idle-opacity (default 0.08).
           Appears on hover so user can still interact. */
        background: var(--color-island-bg);
        opacity: var(--idle-opacity, 0.08);

        /* Spring-driven bounds transition using calc() */
        height: calc(46px + var(--spring) * (100vh - 16px - 46px));
        border-radius: calc(100px - var(--spring) * 76px); /* 100px to 24px */
        
        transition: opacity 0.6s ease;
    }

    /* Hover in silent state: reveal pill (capped at max hover opacity) */
    .island:hover:not(.running-state):not(.has-pending) {
        opacity: max(var(--idle-opacity, 0.08), 0.40);
        transition: opacity 0.3s ease;
    }

    /* ── STATE 2: Running — flowing shimmer ── */
    .island.running-state {
        opacity: 1;
        animation: running-breathe 3s ease-in-out infinite;
    }

    /* The shimmer sweep lives in ::before */
    .island.running-state::before {
        content: '';
        position: absolute;
        inset: 0;
        /* gradient: transparent > white highlight > transparent, narrow band */
        background: linear-gradient(
            105deg,
            transparent 20%,
            rgba(255,255,255,0.18) 45%,
            rgba(255,255,255,0.28) 50%,
            rgba(255,255,255,0.18) 55%,
            transparent 80%
        );
        background-size: 60% 100%;
        pointer-events: none;
        border-radius: inherit;
        animation: shimmer-sweep 2.2s cubic-bezier(0.45, 0.05, 0.55, 0.95) infinite;
        /* Delay the second sweep loop for a more organic feel */
        animation-delay: 0.4s;
    }

    /* Particle trail (::after) — subtle secondary sweep */
    .island.running-state::after {
        content: '';
        position: absolute;
        inset: 0;
        background: linear-gradient(
            105deg,
            transparent 20%,
            rgba(255,255,255,0.07) 50%,
            transparent 80%
        );
        background-size: 40% 100%;
        pointer-events: none;
        border-radius: inherit;
        animation: shimmer-sweep 3.5s cubic-bezier(0.45, 0.05, 0.55, 0.95) infinite;
        animation-delay: 1.1s;
    }

    /* ── STATE 3: Pending feedback — amber alert pulse ── */
    .island.has-pending {
        opacity: 1;
        animation: pending-pulse 1.1s ease-in-out infinite;
    }
    /* Amber shimmer for pending */
    .island.has-pending::before {
        content: '';
        position: absolute;
        inset: 0;
        background: linear-gradient(
            105deg,
            transparent 0%,
            rgba(255, 160, 50, 0.22) 45%,
            rgba(255, 200, 80, 0.35) 50%,
            rgba(255, 160, 50, 0.22) 55%,
            transparent 100%
        );
        pointer-events: none;
        border-radius: inherit;
        animation: shimmer-sweep 1.4s ease-in-out infinite;
    }
    .island.has-pending::after { display: none; }

    /* ── Expanded ── */
    .island.expanded {
        opacity: 1;
    }

    /* ── Expanded content body ── */
    .expanded-content {
        display: flex;
        flex-direction: column;
        opacity: 0;
        pointer-events: none;
        flex: 1;
        overflow: hidden;
        transition: opacity 0.12s ease 0s;
    }

    .island.expanded .expanded-content {
        opacity: 1;
        pointer-events: auto;
        transition: opacity 0.28s ease 0.18s;
        animation: ripple-in 0.3s ease-out forwards;
    }

    /* ── Always visible header ── */
    .island-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 5px 14px 5px; /* compact padding for 36px height */
        height: 46px;
        border-bottom: 1px solid var(--color-border);
        background: transparent;
        flex-shrink: 0;
        font-family: var(--font-ui);
        cursor: grab;
    }
    .island-header:active {
        cursor: grabbing;
    }
    .header-dragging {
        transform: scale(1.02);
        transition: transform 0.1s ease;
    }
    .drag-region { pointer-events: none; }
    .drag-region * { pointer-events: auto; }

    .header-text {
        display: flex;
        flex-direction: column;
        gap: 1px;
    }

    .island-body {
        flex: 1;
        overflow-y: auto;
        padding: 12px;
        display: flex;
        flex-direction: column;
        gap: 10px;
    }

    /* ── Theme overrides (glow removed, colors only) ── */
    :global([data-theme="void"]) .island {
        backdrop-filter: blur(24px) saturate(0.7);
        -webkit-backdrop-filter: blur(24px) saturate(0.7);
        background: rgba(10,10,10,0.75);
    }

    /* Kawaii: dot grid inside */
    :global([data-theme="kawaii"]) .island {
        background-image: radial-gradient(#D6D1C5 1px, transparent 1px);
        background-size: 16px 16px;
        background-color: var(--color-island-bg);
    }

    /* ── Right-click context menu ── */
    .ctx-backdrop {
        position: fixed;
        inset: 0;
        z-index: 999;
        /* transparent overlay just to capture clicks */
    }

    .ctx-menu {
        position: fixed;
        z-index: 1000;
        min-width: 190px;
        padding: 5px;
        border-radius: 12px;
        background: rgba(30, 30, 32, 0.92);
        backdrop-filter: blur(20px) saturate(1.4);
        -webkit-backdrop-filter: blur(20px) saturate(1.4);
        border: 1px solid rgba(255,255,255,0.10);
        display: flex;
        flex-direction: column;
        gap: 1px;
        /* Pop in */
        animation: ctx-pop 0.12s cubic-bezier(0.34, 1.56, 0.64, 1) both;
    }
    @keyframes ctx-pop {
        from { opacity: 0; transform: scale(0.9); }
        to   { opacity: 1; transform: scale(1); }
    }

    .ctx-item {
        display: flex;
        align-items: center;
        gap: 9px;
        width: 100%;
        padding: 7px 10px;
        border: none;
        background: transparent;
        color: rgba(255,255,255,0.9);
        font-size: 13px;
        font-family: var(--font-ui, -apple-system, sans-serif);
        border-radius: 8px;
        cursor: default;
        text-align: left;
        transition: background 0.08s ease;
    }
    .ctx-item:hover {
        background: rgba(255,255,255,0.10);
    }

    .ctx-icon {
        font-size: 14px;
        width: 18px;
        text-align: center;
        flex-shrink: 0;
        opacity: 0.7;
    }

    .ctx-item kbd {
        margin-left: auto;
        font-family: var(--font-mono, monospace);
        font-size: 11px;
        color: rgba(255,255,255,0.4);
        letter-spacing: 0.5px;
    }

    .ctx-sep {
        height: 1px;
        background: rgba(255,255,255,0.08);
        margin: 3px 6px;
    }

    .ctx-danger {
        color: #ff6b6b;
    }
    .ctx-danger .ctx-icon {
        opacity: 1;
    }
    .ctx-danger:hover {
        background: rgba(255, 80, 80, 0.15);
    }

    /* ── Elapsed Timer Pill (collapsed bar) ── */
    .elapsed-pill {
        font-family: var(--font-mono);
        font-size: 10px;
        font-weight: 600;
        font-variant-numeric: tabular-nums;
        padding: 1px 6px;
        border-radius: 99px;
        background: rgba(255,255,255,0.08);
        color: var(--color-text-secondary);
        white-space: nowrap;
        min-width: 32px;
        text-align: center;
        letter-spacing: 0.02em;
    }

    .elapsed-pending {
        color: var(--color-warning);
        background: rgba(255, 160, 50, 0.15);
        animation: elapsed-blink 1.2s ease-in-out infinite;
    }

    @keyframes elapsed-blink {
        0%, 100% { opacity: 1; }
        50%       { opacity: 0.4; }
    }

    /* ── Header Elapsed (expanded) ── */
    /* ── Header Badges (cost + elapsed) ── */
    .header-badges {
        display: flex;
        align-items: center;
        gap: 6px;
        flex-shrink: 0;
    }

    .header-cost {
        font-family: var(--font-mono);
        font-size: 11px;
        font-weight: 600;
        font-variant-numeric: tabular-nums;
        color: var(--color-accent);
        padding: 2px 8px;
        border-radius: 6px;
        background: rgba(10, 132, 255, 0.1);
        border: 1px solid rgba(10, 132, 255, 0.2);
        white-space: nowrap;
        cursor: default;
    }

    .header-elapsed {
        font-family: var(--font-mono);
        font-size: 11px;
        font-weight: 600;
        font-variant-numeric: tabular-nums;
        color: var(--color-success);
        padding: 2px 8px;
        border-radius: 6px;
        background: rgba(48, 209, 88, 0.1);
        border: 1px solid rgba(48, 209, 88, 0.2);
        white-space: nowrap;
    }

    .elapsed-paused {
        color: var(--color-accent);
        background: rgba(10, 132, 255, 0.1);
        border-color: rgba(10, 132, 255, 0.2);
        animation: elapsed-blink 1.5s ease-in-out infinite;
    }

    /* ── Pause Button ── */
    .pause-btn {
        all: unset;
        display: flex;
        align-items: center;
        justify-content: center;
        width: 22px;
        height: 22px;
        border-radius: 6px;
        font-size: 10px;
        cursor: pointer;
        background: rgba(255,255,255,0.06);
        border: 1px solid rgba(255,255,255,0.12);
        color: var(--color-text-secondary);
        transition: all 0.15s ease;
        flex-shrink: 0;
    }

    .pause-btn:hover {
        background: rgba(255,255,255,0.12);
        color: var(--color-text-primary);
    }

    .pause-active {
        color: var(--color-success);
        border-color: rgba(48, 209, 88, 0.3);
        background: rgba(48, 209, 88, 0.1);
    }

    /* ── Paused Island State ── */
    .island.paused-state {
        border-color: rgba(10, 132, 255, 0.3);
        box-shadow:
            0 0 12px 2px rgba(10, 132, 255, 0.15),
            inset 0 0 6px rgba(10, 132, 255, 0.08);
    }

    /* ── Glow Effect (pending attention) ── */
    .island.glow-effect {
        box-shadow:
            0 0 15px 3px rgba(255, 160, 50, 0.3),
            0 0 30px 6px rgba(255, 160, 50, 0.15),
            inset 0 0 8px rgba(255, 160, 50, 0.1);
        transition: box-shadow 0.4s ease;
    }

    /* ── Confetti Burst (done celebration) ── */
    .confetti-burst {
        position: absolute;
        top: 50%;
        left: 50%;
        pointer-events: none;
        z-index: 50;
    }

    .confetti-piece {
        position: absolute;
        font-size: 10px;
        animation: confetti-fly 1.5s cubic-bezier(0.22, 0.61, 0.36, 1) forwards;
        opacity: 0;
        --angle: calc(var(--i) * 30deg);
        --dist: calc(30px + var(--i) * 5px);
    }

    .confetti-piece:nth-child(3n)   { color: var(--color-success); }
    .confetti-piece:nth-child(3n+1) { color: var(--color-accent);  }
    .confetti-piece:nth-child(3n+2) { color: var(--color-warning); }

    @keyframes confetti-fly {
        0% {
            opacity: 1;
            transform: translate(0, 0) scale(0) rotate(0deg);
        }
        30% {
            opacity: 1;
            transform:
                translate(
                    calc(cos(var(--angle)) * var(--dist)),
                    calc(sin(var(--angle)) * var(--dist) - 20px)
                )
                scale(1.3)
                rotate(calc(var(--i) * 45deg));
        }
        100% {
            opacity: 0;
            transform:
                translate(
                    calc(cos(var(--angle)) * var(--dist) * 1.5),
                    calc(sin(var(--angle)) * var(--dist) + 30px)
                )
                scale(0.5)
                rotate(calc(var(--i) * 120deg));
        }
    }

    /* ── Agent Switcher Menu ── */
    .switcher-menu {
        position: fixed;
        top: 40px;
        left: 50%;
        transform: translateX(-50%);
        z-index: 1000;
        min-width: 220px;
        max-width: 320px;
        padding: 5px;
        border-radius: 12px;
        background: rgba(30, 30, 32, 0.92);
        backdrop-filter: blur(20px) saturate(1.4);
        -webkit-backdrop-filter: blur(20px) saturate(1.4);
        border: 1px solid rgba(255,255,255,0.10);
        display: flex;
        flex-direction: column;
        gap: 1px;
        animation: ctx-pop 0.12s cubic-bezier(0.34, 1.56, 0.64, 1) both;
    }

    .switcher-item {
        display: flex;
        align-items: center;
        gap: 8px;
        width: 100%;
        padding: 7px 10px;
        border: none;
        background: transparent;
        color: rgba(255,255,255,0.85);
        font-size: 12px;
        font-family: var(--font-ui, -apple-system, sans-serif);
        border-radius: 8px;
        cursor: default;
        text-align: left;
        transition: background 0.08s ease;
    }

    .switcher-item:hover {
        background: rgba(255,255,255,0.10);
    }

    .switcher-active {
        background: rgba(255,255,255,0.06);
        border: 1px solid rgba(255,255,255,0.12);
    }

    .switcher-icon {
        font-size: 13px;
        width: 16px;
        text-align: center;
        flex-shrink: 0;
        opacity: 0.7;
    }

    .switcher-title {
        flex: 1;
        min-width: 0;
    }

    .switcher-key {
        font-family: var(--font-mono, monospace);
        font-size: 10px;
        color: rgba(255,255,255,0.35);
        letter-spacing: 0.3px;
        flex-shrink: 0;
    }
</style>
