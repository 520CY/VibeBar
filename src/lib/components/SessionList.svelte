<script lang="ts">
    import { sessionStore } from '../store.svelte';
    import StatusDot from './StatusDot.svelte';
    import { ArrowUpRight } from 'lucide-svelte';

    let sessions = $derived(sessionStore.sessions);

    function formatTime(iso: string) {
        return new Date(iso).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
    }
</script>

<div class="session-list">
    {#if sessions.length === 0}
        <div class="empty-state text-xs text-muted">
            No active sessions.<br/>
            Start Claude Code to monitor agents here.
        </div>
    {:else}
        {#each sessions as s (s.id)}
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div
                class="session-row"
                onclick={() => sessionStore.jumpToTerminal(s.id)}
                title="Jump to terminal"
            >
                <StatusDot status={s.status} />
                <div class="session-info flex-1">
                    <p class="text-sm truncate session-title">{s.title}</p>
                    <p class="text-xs text-muted truncate">{s.current_step ?? s.agent_type}</p>
                </div>
                <div class="session-meta flex items-center gap-1 text-xs text-muted">
                    <span>{formatTime(s.last_event_at)}</span>
                    <ArrowUpRight size={12} />
                </div>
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

    .empty-state {
        text-align: center;
        padding: 24px 16px;
        line-height: 1.7;
        background: rgba(255,255,255,0.03);
        border: 1px dashed rgba(255,255,255,0.08);
        border-radius: 10px;
    }

    .session-row {
        display: flex;
        align-items: center;
        gap: 10px;
        padding: 9px 10px;
        border-radius: 10px;
        cursor: pointer;
        transition: background 0.15s;
        background: rgba(255,255,255,0.04);
        border: 1px solid transparent;
    }

    .session-row:hover {
        background: rgba(255,255,255,0.09);
        border-color: rgba(255,255,255,0.08);
    }

    .session-info {
        display: flex;
        flex-direction: column;
        gap: 1px;
        min-width: 0;
    }

    .session-title { font-weight: 500; }

    .session-meta { flex-shrink: 0; }
</style>
