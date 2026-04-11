<script lang="ts">
    import type { AgentSession, PendingInteraction } from '../types';
    import { Check, X, ShieldAlert, Terminal as TerminalIcon } from 'lucide-svelte';
    import { sessionStore } from '../store.svelte';

    let { session }: { session: AgentSession } = $props();
    
    let interaction = $derived(session.pending_interaction as PendingInteraction);
    let event = $derived(interaction.event);
    
    // Fallback display values
    let toolName = $derived(event.tool_name || 'System Command');
    let toolInput = $derived(event.tool_input ? JSON.stringify(event.tool_input, null, 2) : 'No arguments provided.');
    // Try to guess from the inputs if we're dealing with a bash/shell tool
    let isCommand = $derived(toolName.toLowerCase().includes('bash') || toolName.toLowerCase().includes('shell') || toolName.toLowerCase().includes('cmd'));
    let commandStr = $derived(event.tool_input?.command || toolInput);

    async function handleResponse(approved: boolean) {
        await sessionStore.resolveInteraction(session.id, {
            status: approved ? "approved" : "rejected"
        });
    }
</script>

<div class="card permission-card">
    <div class="header">
        <div class="title-row flex items-center gap-2">
            <ShieldAlert size={16} color="var(--color-warning)" />
            <h3 class="text-sm">Permission Required</h3>
        </div>
        <span class="text-xs text-muted truncate source" title={event.cwd}>{event.cwd}</span>
    </div>

    <div class="content">
        <p class="text-xs text-muted mb-2">
            Claude wants to use <strong style="color: var(--color-text-primary)">{toolName}</strong>.
            Do you want to allow this operation?
        </p>

        <div class="code-block">
            <div class="code-header flex items-center gap-1 text-xs text-muted">
                {#if isCommand}
                    <TerminalIcon size={12} /> Command
                {:else}
                    Arguments
                {/if}
            </div>
            <pre><code>{commandStr}</code></pre>
        </div>
    </div>

    <div class="actions flex gap-2">
        <button class="btn btn-danger flex-1" onclick={() => handleResponse(false)}>
            <X size={14} class="mr-1" /> Deny
        </button>
        <button class="btn btn-success flex-1" onclick={() => handleResponse(true)}>
            <Check size={14} class="mr-1" /> Allow
        </button>
    </div>
</div>

<style>
    .permission-card {
        display: flex;
        flex-direction: column;
        gap: 12px;
    }

    .header {
        display: flex;
        justify-content: space-between;
        align-items: center;
    }

    .source {
        max-width: 150px;
    }

    .mb-2 {
        margin-bottom: 8px;
    }

    .code-block {
        background-color: rgba(0, 0, 0, 0.3);
        border: 1px solid var(--color-border);
        border-radius: 6px;
        overflow: hidden;
    }

    .code-header {
        padding: 4px 8px;
        background-color: rgba(255, 255, 255, 0.05);
        border-bottom: 1px solid var(--color-border);
    }

    pre {
        margin: 0;
        padding: 8px;
        font-size: 11px;
        font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
        overflow-x: auto;
        max-height: 120px;
        white-space: pre-wrap;
        word-break: break-all;
    }

    code {
        color: #e6e6e6;
    }
</style>
