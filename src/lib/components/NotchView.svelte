<script lang="ts">
    import { invoke } from '@tauri-apps/api/core';
    import { sessionStore } from '../store.svelte';
    import StatusDot from './StatusDot.svelte';

    let hasNotch = $state(true);
    let isHovered = $state(false);

    // Get screen info from Rust to know whether we have a physical notch
    async function updateScreenInfo() {
        try {
            const info = await invoke<{has_notch: boolean}>('get_screen_info');
            hasNotch = info.has_notch;
        } catch(e) {
            console.error(e);
        }
    }

    $effect(() => {
        updateScreenInfo();
    });

    let activeSession = $derived(sessionStore.activeSession);
    let status = $derived(activeSession?.status || 'idle');
    let hasPending = $derived(!!activeSession?.pending_interaction);

    let expanded = $derived(isHovered || hasPending);
</script>

<div 
    class="notch-view flex items-center justify-center {expanded ? 'expanded' : ''}"
    onmouseenter={() => isHovered = true}
    onmouseleave={() => isHovered = false}
    aria-label="AgentBar Status"
    role="button"
    tabindex="0"
>
    <!-- Background pill for non-notch Macs to create a fake notch -->
    {#if !hasNotch}
        <div class="virtual-notch"></div>
    {/if}

    <!-- Content inside the notch area -->
    <div class="notch-content flex items-center justify-between">
        {#if activeSession}
            {#if expanded}
                <div class="session-info flex items-center gap-2" style="opacity: 1">
                    <span class="step text-xs text-muted truncate">{activeSession.current_step || activeSession.title}</span>
                </div>
            {/if}
            <div class={expanded ? "" : "absolute-center"}>
                <StatusDot {status} />
            </div>
        {:else}
            <!-- Empty state (no active sessions) -->
            {#if expanded}
                 <span class="text-xs text-muted">VibeBar Ready</span>
            {/if}
            <div class={expanded ? "" : "absolute-center"} style="opacity: {expanded ? 0 : 1}">
                <div class="idle-dot"></div>
            </div>
        {/if}
    </div>
</div>

<style>
    .notch-view {
        position: relative;
        height: 38px;
        width: 100%;
        color: white;
        transition: all 0.3s cubic-bezier(0.25, 0.8, 0.25, 1);
        z-index: 100;
        cursor: default;
    }

    .virtual-notch {
        position: absolute;
        top: 0;
        left: 50%;
        transform: translateX(-50%);
        width: 200px;
        height: 36px;
        background-color: black;
        border-bottom-left-radius: 12px;
        border-bottom-right-radius: 12px;
        z-index: -1;
    }

    .notch-content {
        position: absolute;
        top: 0;
        left: 50%;
        transform: translateX(-50%);
        width: 160px;
        height: 38px;
        padding: 0 16px;
        transition: width 0.3s cubic-bezier(0.25, 0.8, 0.25, 1);
        box-sizing: border-box;
    }

    .expanded .notch-content {
        width: 300px;
    }

    .absolute-center {
        position: absolute;
        left: 50%;
        top: 50%;
        transform: translate(-50%, -50%);
    }

    .session-info {
        flex: 1;
        overflow: hidden;
        margin-right: 8px;
    }

    .step {
        max-width: 100%;
    }

    .idle-dot {
        width: 6px;
        height: 6px;
        border-radius: 50%;
        background-color: rgba(255,255,255,0.2);
    }
</style>
