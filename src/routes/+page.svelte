<script lang="ts">
    import NotchView from '$lib/components/NotchView.svelte';
    import PermissionCard from '$lib/components/PermissionCard.svelte';
    import QuestionCard from '$lib/components/QuestionCard.svelte';
    import SessionList from '$lib/components/SessionList.svelte';
    import Toast from '$lib/components/Toast.svelte';
    import { sessionStore } from '$lib/store.svelte';

    let activeSession = $derived(sessionStore.activeSession);
    let pendingInteraction = $derived(activeSession?.pending_interaction);
    let sessionCount = $derived(sessionStore.sessions.length);
    
    let showPanel = $derived(true);
    let activeToast = $state<{title: string, message: string, type: 'info'|'success'|'warning'|'error'} | null>(null);
</script>

<main class="app-container">
    <!-- DEBUG STATUS BAR: Remove after confirming events work -->
    <div class="debug-bar">
        VibeBar DEBUG | Sessions: {sessionCount} | Pending: {pendingInteraction ? 'YES ⚡' : 'no'}
    </div>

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

    /* DEBUG: remove after confirming rendering */
    .debug-bar {
        width: 100%;
        padding: 8px 12px;
        background: rgba(255, 200, 0, 0.9);
        color: black;
        font-size: 12px;
        font-weight: bold;
        box-sizing: border-box;
        text-align: center;
    }
</style>
