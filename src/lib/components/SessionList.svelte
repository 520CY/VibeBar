<script lang="ts">
    import { sessionStore } from '../store.svelte';
    import StatusDot from './StatusDot.svelte';
    import LiveTranscript from './LiveTranscript.svelte';
    import TimelinePanel from './TimelinePanel.svelte';
    import { ArrowUpRight, Clock, History, X } from 'lucide-svelte';
    import { formatElapsed, formatDuration } from '../utils';
    import { fly } from 'svelte/transition';

    let sessions = $derived(sessionStore.sessions);
    let viewTimelineId = $state<string | null>(null);

    // Tick every second to drive elapsed time updates
    let now = $state(new Date());
    $effect(() => {
        const id = setInterval(() => { now = new Date(); }, 1000);
        return () => clearInterval(id);
    });

    // Today's stats
    let todayStats = $derived(() => {
        const today = new Date().toDateString();
        const todaySessions = sessions.filter(s => new Date(s.started_at).toDateString() === today);
        const totalSecs = todaySessions.reduce((acc, s) => {
            const start = new Date(s.started_at).getTime();
            const end = s.status === 'done' || s.status === 'failed'
                ? new Date(s.last_event_at).getTime()
                : now.getTime();
            return acc + (end - start) / 1000;
        }, 0);
        return { count: todaySessions.length, duration: formatDuration(totalSecs) };
    });

    function formatTime(iso: string) {
        return new Date(iso).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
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

    function agentLabel(type: string): string {
        switch (type) {
            case 'codex':       return 'Codex';
            case 'gemini':      return 'Gemini';
            case 'cursor':      return 'Cursor';
            case 'opencode':    return 'OpenCode';
            case 'claude_code':
            default:            return 'Claude';
        }
    }
</script>

<div class="session-list">
    {#if sessions.length > 0}
        <div class="today-stats">
            <Clock size={11} />
            <span>{todayStats().count} session{todayStats().count !== 1 ? 's' : ''} today</span>
            <span class="stats-sep">·</span>
            <span>{todayStats().duration}</span>
        </div>
    {/if}
    {#if sessions.length === 0}
        <div class="empty-state">
            <div class="pulse-ring"></div>
            <p class="empty-title">System Idle</p>
            <p class="empty-desc text-xs text-muted">
                Agent hooks are active.<br/> Waiting for tasks from Claude Code, Codex, Gemini or OpenCode.
            </p>
        </div>
    {:else}
        {#each sessions as s, i (s.id)}
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div class="session-container" in:fly={{ y: 10, duration: 300, delay: i * 60 }}>
                {#if viewTimelineId === s.id}
                    <div class="timeline-header flex items-center justify-between px-2 pb-2">
                        <span class="text-xs text-muted flex items-center gap-1">
                            <History size={11} /> 
                            Session History
                        </span>
                        <button class="nav-btn" onclick={() => viewTimelineId = null} title="Back to summary">
                            <X size={12} />
                        </button>
                    </div>
                    <TimelinePanel events={s.timeline ?? []} />
                {:else}
                    <div
                        class="session-row"
                        onclick={() => sessionStore.jumpToTerminal(s.id)}
                        title="Jump to terminal"
                    >
                <div class="status-wrap">
                    <StatusDot status={s.status} />
                </div>
                <div class="session-info flex-1">
                    <p class="text-sm truncate session-title">{s.title}</p>
                    <p class="text-xs text-muted truncate flex gap-1 items-center">
                        <span class="agent-badge">{agentIcon(s.agent_type)} {agentLabel(s.agent_type)}</span>
                        {#if s.current_step}
                            <span class="step-sep">·</span>
                            <span>{s.current_step}</span>
                        {/if}
                    </p>
                </div>
                <div class="session-meta flex flex-col items-end gap-1 text-xs text-muted">
                    <div class="flex items-center gap-2">
                        {#if Array.isArray(s.timeline) && s.timeline.length > 0}
                            <button 
                                class="timeline-trigger hint-text"
                                onclick={(e) => { e.stopPropagation(); viewTimelineId = s.id; }}
                            >
                                <History size={12} />
                            </button>
                        {/if}
                        <span class="elapsed-badge" class:elapsed-active={s.status === 'running'}>{formatElapsed(s.started_at, now)}</span>
                        <ArrowUpRight size={12} class="hint-text" />
                    </div>
                </div>
                </div>
                {#if s.status === 'running' || s.status === 'done'}
                    <LiveTranscript sessionId={s.id} isDone={s.status === 'done'} />
                {/if}
            {/if}
        </div>
        {/each}
    {/if}
</div>

<style>
    .session-list {
        display: flex;
        flex-direction: column;
        gap: 6px;
    }

    .today-stats {
        display: flex;
        align-items: center;
        gap: 5px;
        padding: 4px 10px;
        font-size: 11px;
        font-family: var(--font-mono);
        color: var(--color-text-secondary);
        opacity: 0.8;
    }

    .stats-sep {
        opacity: 0.4;
    }

    .elapsed-badge {
        font-family: var(--font-mono);
        font-size: 10px;
        font-weight: 600;
        padding: 1px 5px;
        border-radius: 4px;
        background: var(--input-bg);
        border: 1px solid var(--color-border);
        color: var(--color-text-secondary);
        font-variant-numeric: tabular-nums;
        min-width: 36px;
        text-align: center;
    }

    .elapsed-active {
        color: var(--color-success);
        border-color: var(--color-success);
        background: rgba(48, 209, 88, 0.08);
    }

    .session-container {
        display: flex;
        flex-direction: column;
        gap: 2px;
    }

    .empty-state {
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        text-align: center;
        padding: 30px 14px;
        background: var(--card-bg);
        border: var(--card-border);
        border-radius: var(--btn-radius, 8px);
        box-shadow: var(--card-shadow);
        position: relative;
        overflow: hidden;
    }

    .pulse-ring {
        width: 12px;
        height: 12px;
        border-radius: 50%;
        background: var(--color-idle);
        margin-bottom: 12px;
        position: relative;
    }
    .pulse-ring::after {
        content: '';
        position: absolute;
        inset: -4px;
        border-radius: 50%;
        border: 1px solid var(--color-idle);
        opacity: 0;
        animation: ring-pulse 3s infinite cubic-bezier(0.2, 0.8, 0.2, 1);
    }
    @keyframes ring-pulse {
        0% { transform: scale(0.8); opacity: 0.8; }
        100% { transform: scale(2.5); opacity: 0; }
    }

    .empty-title {
        font-family: var(--font-ui);
        font-weight: 600;
        font-size: 15px;
        color: var(--color-text-secondary);
        margin-bottom: 4px;
    }

    .empty-desc {
        line-height: 1.5;
    }

    .session-row {
        display: flex;
        align-items: center;
        gap: 12px;
        padding: 10px 12px;
        border-radius: var(--btn-radius, 8px);
        background: var(--card-bg);
        border: var(--card-border);
        box-shadow: var(--card-shadow);
        cursor: pointer;
        transition: transform 0.15s ease, border-color 0.15s ease, background 0.15s ease;
    }

    .session-row:hover {
        background: var(--color-island-shell);
        border-color: var(--color-accent);
        transform: translateY(-1px);
    }

    .timeline-trigger {
        opacity: 0;
        transform: translateX(10px);
        transition: all 0.2s cubic-bezier(0.175, 0.885, 0.32, 1.275);
        color: var(--color-text-primary);
    }

    .session-row:hover .timeline-trigger {
        opacity: 1;
        transform: translateX(0);
    }
    .timeline-trigger:hover {
        color: var(--color-accent);
        transform: scale(1.15) !important;
    }

    .hint-text {
        opacity: 0.5;
    }

    .timeline-header {
        border-bottom: 1px dashed rgba(255,255,255,0.1);
        margin-bottom: 8px;
    }

    .nav-btn {
        opacity: 0.5;
        transition: opacity 0.2s;
    }
    .nav-btn:hover {
        opacity: 1;
    }

    .status-wrap {
        display: flex;
        align-items: center;
        justify-content: center;
        width: 16px;
        height: 16px;
    }

    .session-info {
        display: flex;
        flex-direction: column;
        gap: 3px;
        min-width: 0;
    }

    .session-title {
        font-weight: 600;
        font-family: var(--font-ui);
        color: var(--color-text-primary);
    }

    .session-meta {
        font-family: var(--font-mono);
        color: var(--color-text-secondary);
    }

    .agent-badge {
        font-family: var(--font-mono);
        font-variant-numeric: tabular-nums;
        font-size: 11px;
        padding: 2px 6px;
        background: var(--input-bg);
        border: 1px solid var(--color-border);
        border-radius: 4px;
        display: inline-flex;
        align-items: center;
        white-space: nowrap;
    }

    .step-sep {
        opacity: 0.4;
    }
</style>
