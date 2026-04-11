<script lang="ts">
    import NotchView from '$lib/components/NotchView.svelte';
    import PermissionCard from '$lib/components/PermissionCard.svelte';
    import QuestionCard from '$lib/components/QuestionCard.svelte';
    import SessionList from '$lib/components/SessionList.svelte';
    import Toast from '$lib/components/Toast.svelte';
    import { sessionStore } from '$lib/store';

    let activeSession = $derived(sessionStore.activeSession);
    let pendingInteraction = $derived(activeSession?.pending_interaction);
    
    // We only show the expansive dropdown panel when there's an interaction or we have active sessions AND the user hovers/clicks
    // For simplicity in early access, we will always show the session list below if we have running sessions
    let showPanel = $derived(true); // Tauri NSPanel will manage window visibility size. We render transparently.

    // A simple mock for toast notifications (will be wired to Rust notification event later)
    let activeToast = $state<{title: string, message: string, type: 'info'|'success'|'warning'|'error'} | null>(null);

</script>

<main class="app-container">
    <div class="notch-container">
        <NotchView />
    </div>

    <!-- The Dropdown/Panel Area below the notch -->
    {#if showPanel}
    <div class="panel-container">
        
        {#if activeToast}
            <Toast title={activeToast.title} message={activeToast.message} type={activeToast.type} />
        {/if}

        {#if pendingInteraction}
            {#if pendingInteraction.interaction_type === 'permission'}
                <PermissionCard session={activeSession!} />
            {:else if pendingInteraction.interaction_type === 'question'}
                <QuestionCard session={activeSession!} />
            {/if}
        {/if}

        <div class="mt-4">
            <div class="glass-panel card session-list-wrapper">
                <SessionList />
            </div>
        </div>

    </div>
    {/if}
</main>

<style>
    .app-container {
        display: flex;
        flex-direction: column;
        align-items: center;
        width: 100vw;
        height: 100vh;
        /* Debug border: */
        /* border: 1px solid rgba(255,0,0,0.5); */
    }

    .notch-container {
        width: 100%;
        display: flex;
        justify-content: center;
    }

    .panel-container {
        width: 360px;
        margin-top: 12px;
        display: flex;
        flex-direction: column;
        gap: 12px;
    }

    .mt-4 {
        margin-top: 16px;
    }

    .session-list-wrapper {
        padding: 12px;
    }
</style>
