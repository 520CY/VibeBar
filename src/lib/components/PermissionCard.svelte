<script lang="ts">
    import type { AgentSession, PendingInteraction } from '../types';
    import { Check, X, ShieldAlert, Terminal as TermIcon } from 'lucide-svelte';
    import { sessionStore } from '../store.svelte';

    let { session }: { session: AgentSession } = $props();

    let interaction = $derived(session.pending_interaction as PendingInteraction);
    let event       = $derived(interaction.event);
    let toolName    = $derived(event.tool_name || 'System Command');
    let isCommand   = $derived(['bash','shell','cmd','run'].some(k => toolName.toLowerCase().includes(k)));
    let commandStr  = $derived(event.tool_input?.command || (event.tool_input ? JSON.stringify(event.tool_input, null, 2) : '—'));

    async function respond(approved: boolean) {
        // Claude Code PermissionRequest hook expects {"behavior": "allow" | "deny"}
        await sessionStore.resolveInteraction(session.id, { behavior: approved ? 'allow' : 'deny' });
    }
</script>

<div class="perm-card">
    <div class="pc-header">
        <div class="flex items-center gap-2">
            <ShieldAlert size={14} color="var(--color-warning)" />
            <span class="text-sm" style="font-weight:600">Permission Required</span>
        </div>
        <span class="text-xs text-muted truncate">{toolName}</span>
    </div>

    <div class="pc-context text-xs text-muted truncate">{event.cwd}</div>

    <div class="code-block">
        <div class="code-header flex items-center gap-1 text-xs text-muted">
            {#if isCommand}
                <TermIcon size={11} /> Shell Command
            {:else}
                Arguments
            {/if}
        </div>
        <pre class="monospace"><code>{commandStr}</code></pre>
    </div>

    <div class="pc-actions">
        <button class="btn btn-danger flex-1" onclick={() => respond(false)}>
            <X size={13} /> Deny
        </button>
        <button class="btn btn-success flex-1" onclick={() => respond(true)}>
            <Check size={13} /> Allow
        </button>
    </div>
</div>

<style>
    .perm-card {
        display: flex;
        flex-direction: column;
        gap: 10px;
    }

    .pc-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 6px;
    }

    .pc-context {
        padding: 4px 0;
        max-width: 100%;
    }

    .code-block {
        background: rgba(0,0,0,0.4);
        border: 1px solid rgba(255,255,255,0.07);
        border-radius: 8px;
        overflow: hidden;
    }

    .code-header {
        padding: 5px 10px;
        background: rgba(255,255,255,0.04);
        border-bottom: 1px solid rgba(255,255,255,0.06);
    }

    pre {
        margin: 0;
        padding: 8px 10px;
        font-size: 11px;
        overflow-x: auto;
        max-height: 100px;
        white-space: pre-wrap;
        word-break: break-all;
        color: #e8e8e8;
    }

    code { font-family: inherit; }

    .pc-actions {
        display: flex;
        gap: 8px;
    }
</style>
