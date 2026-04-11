<script lang="ts">
    import PermissionCard from '$lib/components/PermissionCard.svelte';
    import QuestionCard from '$lib/components/QuestionCard.svelte';
    import SessionList from '$lib/components/SessionList.svelte';
    import StatusDot from '$lib/components/StatusDot.svelte';
    import { sessionStore } from '$lib/store.svelte';
    import { invoke } from '@tauri-apps/api/core';

    let sessions       = $derived(sessionStore.sessions);
    let activeSession  = $derived(sessionStore.activeSession);
    let pendingInteraction = $derived(activeSession?.pending_interaction);
    let status         = $derived(activeSession?.status ?? 'idle');
    let isRunning      = $derived(sessions.some(s => s.status === 'running' || s.pending_interaction));
    let hasPending     = $derived(!!pendingInteraction);

    // hover from inside the island area
    let hovered = $state(false);
    let expanded = $derived(hasPending || hovered);

    // Label shown on collapsed pill
    let collapsedLabel = $derived(() => {
        if (!activeSession) return '';
        if (activeSession.current_step) return activeSession.current_step;
        return activeSession.title;
    });

    // Sync OS window size with island state (fixes transparent clicks block)
    let shrinkTimer: number | undefined;
    $effect(() => {
        if (expanded) {
            clearTimeout(shrinkTimer);
            // Grow OS window instantly so CSS animation has room
            invoke('set_window_size', { expanded: true }).catch(console.error);
        } else {
            // Wait for CSS shrink animation (0.45s) before shrinking OS window
            shrinkTimer = window.setTimeout(() => {
                invoke('set_window_size', { expanded: false }).catch(console.error);
            }, 450);
        }
    });
</script>

<!-- Transparent full-window host, click-through when idle -->
<div class="host">
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
        class="island"
        class:expanded
        class:has-pending={hasPending}
        onmouseenter={() => (hovered = true)}
        onmouseleave={() => (hovered = false)}
    >
        <!-- ── COLLAPSED pill bar ── -->
        <div class="pill-bar">
            <div class="pill-left">
                {#if isRunning}
                    <StatusDot {status} />
                {/if}
            </div>
            <!-- If there's an active session, show a tiny label -->
            {#if activeSession}
                <span class="pill-label text-xs text-muted truncate">{collapsedLabel()}</span>
            {/if}
            <div class="pill-right">
                {#if sessions.length > 0}
                    <span class="session-count text-xs">{sessions.length}</span>
                {/if}
            </div>
        </div>

        <!-- ── EXPANDED content ── -->
        <div class="expanded-content">
            <!-- Header stays always visible in expanded -->
            <div class="island-header">
                <div class="flex items-center gap-2">
                    <StatusDot {status} />
                    <span class="text-sm" style="font-weight:600">
                        {hasPending ? 'Action Required' : 'VibeBar'}
                    </span>
                </div>
                <span class="text-xs text-muted">{sessions.length} session{sessions.length !== 1 ? 's' : ''}</span>
            </div>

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
        </div>
    </div>
</div>

<style>
    /* ── Transparent full-viewport host ── */
    .host {
        width: 100vw;
        height: 100vh;
        display: flex;
        justify-content: center;
        align-items: flex-start;
        background: transparent;
        pointer-events: none; /* let clicks pass through transparent areas */
    }

    /* ── The island pill ── */
    .island {
        pointer-events: all; /* capture events on the island itself */
        background: var(--color-island-bg);
        position: relative;
        overflow: hidden;
        cursor: default;

        /* Collapsed: notch-pill shape */
        width: 180px;
        height: 38px;
        border-radius: 0 0 24px 24px;   /* flat top (merges with physical notch), curved bottom */

        /* Smooth expand/collapse */
        transition:
            width  0.45s cubic-bezier(0.34, 1.56, 0.64, 1),
            height 0.45s cubic-bezier(0.34, 1.56, 0.64, 1),
            border-radius 0.35s ease;

        /* Inset shadow to give it depth */
        box-shadow: 0 0 0 1px rgba(255,255,255,0.06) inset,
                    0 8px 32px rgba(0,0,0,0.6);
    }

    /* ── Expanded state ── */
    .island.expanded {
        width: 360px;
        height: 500px;
        border-radius: 24px;
    }

    /* If there's a pending interaction flash a subtle ring */
    .island.has-pending {
        box-shadow:
            0 0 0 2px rgba(255, 214, 10, 0.35),
            0 0 0 1px rgba(255,255,255,0.06) inset,
            0 8px 32px rgba(0,0,0,0.6);
    }

    /* ── Inside items are absolutely positioned to avoid layout shifts ── */
    
    /* ── Collapsed pill bar ── */
    .pill-bar {
        position: absolute;
        top: 0; left: 0; right: 0;
        height: 38px;
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 0 12px;
        gap: 8px;
        /* Visible when collapsed */
        opacity: 1;
        pointer-events: auto;
        transition: opacity 0.2s ease 0.15s; /* delay fade in when collapsing */
    }

    .island.expanded .pill-bar {
        opacity: 0;
        pointer-events: none;
        transition: opacity 0.1s ease 0s; /* fade out immediately when expanding */
    }

    .pill-left, .pill-right {
        display: flex;
        align-items: center;
        flex-shrink: 0;
    }

    .pill-label {
        flex: 1;
        text-align: center;
        max-width: 100px;
    }

    .session-count {
        background: rgba(255,255,255,0.15);
        color: rgba(255,255,255,0.8);
        padding: 1px 6px;
        border-radius: 10px;
        font-weight: 600;
    }

    /* ── Expanded content ── */
    .expanded-content {
        position: absolute;
        top: 0; left: 0; right: 0; bottom: 0;
        display: flex;
        flex-direction: column;
        /* Hidden when collapsed */
        opacity: 0;
        pointer-events: none;
        transition: opacity 0.1s ease 0s; /* fade out immediately when collapsing */
    }

    .island.expanded .expanded-content {
        opacity: 1;
        pointer-events: auto;
        transition: opacity 0.25s ease 0.15s; /* delay fade in when expanding */
    }

    .island-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 14px 16px 10px;
        border-bottom: 1px solid rgba(255,255,255,0.06);
        flex-shrink: 0;
    }

    .island-body {
        flex: 1;
        overflow-y: auto;
        padding: 12px;
        display: flex;
        flex-direction: column;
        gap: 10px;
    }
</style>
