<script lang="ts">
    import type { AgentSession, PendingInteraction } from '../types';
    import { Check, X, ShieldAlert, Terminal as TermIcon } from 'lucide-svelte';
    import { sessionStore } from '../store.svelte';
    import { invoke } from '@tauri-apps/api/core';

    let { session }: { session: AgentSession } = $props();

    let interaction = $derived(session.pending_interaction as PendingInteraction);
    let event       = $derived(interaction.event);
    let toolName    = $derived(event.tool_name || 'System Command');
    let isCommand   = $derived(['bash','shell','cmd','run'].some(k => toolName.toLowerCase().includes(k)));
    let commandStr  = $derived(event.tool_input?.command || (event.tool_input ? JSON.stringify(event.tool_input, null, 2) : '—'));

    let feedback = $state('');

    async function respond(approved: boolean) {
        // Haptic feedback on approval action
        invoke('haptic_feedback', { pattern: approved ? 'alignment' : 'levelChange' }).catch(() => {});

        const behavior = approved ? 'allow' : 'deny';
        
        const payload: any = { 
            hookSpecificOutput: {
                hookEventName: 'PermissionRequest',
                decision: {
                    behavior: behavior
                }
            },
            // Flat aliases for Codex / Gemini / OpenCode compatibility
            decision: behavior,
            behavior: behavior
        };

        if (feedback.trim() !== '') {
            payload.feedback = feedback.trim();
        }

        await sessionStore.resolveInteraction(session.id, payload);
        feedback = '';
    }
</script>

<div class="perm-card">
    <div class="pc-header">
        <div class="flex items-center gap-2">
            <ShieldAlert size={14} color="var(--color-warning)" />
            <span class="text-sm" style="font-weight:600">Permission Required</span>
        </div>
        <span class="text-xs truncate">{toolName}</span>
    </div>

    <div class="pc-context text-xs truncate" style="color: rgba(255,255,255,0.7);">{event.cwd}</div>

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

    <div class="pc-feedback">
        <textarea
            bind:value={feedback}
            placeholder="Optional instructions (sends feedback to agent)..."
            rows="1"
        ></textarea>
    </div>

    <div class="pc-actions">
        <button class="btn btn-danger flex-1" onclick={() => respond(false)}>
            <X size={13} /> {feedback.trim() ? 'Reject & Send' : 'Deny'}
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
        gap: 8px;
    }

    .pc-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 6px;
        font-family: 'VT323', monospace;
        font-size: 18px;
        color: var(--color-text-primary);
    }

    .pc-context {
        padding: 3px 0;
        max-width: 100%;
        font-family: 'VT323', monospace;
        font-size: 15px;
        color: var(--color-text-secondary);
    }

    .code-block {
        background: var(--color-crt-bg, #1a1d20);
        border: 2px solid #333;
        border-radius: 0;
        overflow: hidden;
        position: relative;
        /* CRT scanline */
        background-image:
            linear-gradient(rgba(18, 16, 16, 0) 50%, rgba(0, 0, 0, 0.1) 50%);
        background-size: 100% 4px;
    }

    .code-header {
        padding: 4px 10px;
        background: rgba(255,255,255,0.05);
        border-bottom: 1px solid rgba(255,255,255,0.08);
        font-family: 'VT323', monospace;
        font-size: 14px;
        color: rgba(51, 255, 0, 0.5);
    }

    pre {
        margin: 0;
        padding: 6px 10px;
        font-family: 'VT323', 'Courier New', monospace;
        font-size: 14px;
        overflow-x: auto;
        max-height: 90px;
        white-space: pre-wrap;
        word-break: break-all;
        color: var(--color-crt-green, #33ff00);
        text-shadow: 0 0 4px rgba(51, 255, 0, 0.5);
    }

    code { font-family: inherit; }

    .pc-feedback textarea {
        width: 100%;
        background: rgba(0,0,0,0.35);
        border: 1px solid rgba(255,255,255,0.1);
        border-radius: 6px;
        color: var(--color-text-primary);
        font-family: -apple-system, BlinkMacSystemFont, sans-serif;
        font-size: 12px;
        padding: 6px 10px;
        resize: none;
        outline: none;
        transition: border-color 0.2s;
    }
    .pc-feedback textarea:focus {
        border-color: var(--color-accent);
    }
    .pc-feedback textarea::placeholder {
        color: var(--color-text-secondary);
    }

    .pc-actions {
        display: flex;
        gap: 8px;
    }
</style>
