<script lang="ts">
    import { sessionStore } from '../store.svelte';
    import StatusDot from './StatusDot.svelte';
    import { Terminal, Clock } from 'lucide-svelte';

    let sessions = $derived(sessionStore.sessions);

    function formatTime(isoString: string): string {
        const d = new Date(isoString);
        return d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
    }
</script>

<div class="session-list">
    <div class="list-header text-xs text-muted flex justify-between items-center">
        <span>Active Sessions</span>
        <span>{sessions.length} running</span>
    </div>

    {#if sessions.length === 0}
        <div class="empty-state text-xs text-muted">
            No active agent sessions.
        </div>
    {:else}
        <div class="list-grid">
            {#each sessions as session (session.id)}
                <!-- svelte-ignore a11y_click_events_have_key_events -->
                <!-- svelte-ignore a11y_no_static_element_interactions -->
                <div class="session-item flex items-center justify-between" onclick={() => sessionStore.jumpToTerminal(session.id)}>
                    <div class="flex items-center gap-2">
                        <StatusDot status={session.status} />
                        <div class="flex-col">
                            <span class="text-sm truncate title">{session.title}</span>
                            <span class="text-xs text-muted truncate step">{session.current_step || session.agent_type}</span>
                        </div>
                    </div>
                    <div class="flex items-center gap-2 text-xs text-muted">
                        <span class="flex items-center gap-1"><Clock size={10} /> {formatTime(session.last_event_at)}</span>
                        <button class="btn-jump" aria-label="Jump to terminal" title="Jump to Terminal">
                            <Terminal size={12} />
                        </button>
                    </div>
                </div>
            {/each}
        </div>
    {/if}
</div>

<style>
    .session-list {
        display: flex;
        flex-direction: column;
        gap: 8px;
    }

    .list-header {
        padding: 0 4px;
        text-transform: uppercase;
        font-weight: 600;
        letter-spacing: 0.5px;
    }

    .empty-state {
        padding: 16px;
        text-align: center;
        background-color: rgba(255, 255, 255, 0.05);
        border-radius: 8px;
        border: 1px dashed var(--color-border);
    }

    .list-grid {
        display: flex;
        flex-direction: column;
        gap: 6px;
    }

    .session-item {
        background-color: rgba(255, 255, 255, 0.03);
        border: 1px solid transparent;
        border-radius: 8px;
        padding: 8px 12px;
        cursor: pointer;
        transition: all 0.2s ease;
    }

    .session-item:hover {
        background-color: rgba(255, 255, 255, 0.08);
        border-color: var(--color-border);
    }

    .title {
        max-width: 140px;
        font-weight: 500;
    }

    .step {
        max-width: 140px;
    }

    .btn-jump {
        all: unset;
        display: flex;
        align-items: center;
        justify-content: center;
        width: 24px;
        height: 24px;
        border-radius: 4px;
        background-color: rgba(255, 255, 255, 0.1);
        color: var(--color-text-primary);
        cursor: pointer;
        transition: background-color 0.2s;
    }

    .session-item:hover .btn-jump {
        background-color: var(--color-accent);
        color: white;
    }
</style>
