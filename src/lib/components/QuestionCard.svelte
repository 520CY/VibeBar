<script lang="ts">
    import type { AgentSession, PendingInteraction } from '../types';
    import { HelpCircle, Send } from 'lucide-svelte';
    import { sessionStore } from '../store.svelte';

    let { session }: { session: AgentSession } = $props();

    let interaction  = $derived(session.pending_interaction as PendingInteraction);
    let event        = $derived(interaction.event);
    let questionText = $derived(event.tool_input?.question ?? 'No question provided.');

    let answer = $state('');

    async function submit() {
        if (!answer.trim()) return;
        await sessionStore.resolveInteraction(session.id, {
            hookSpecificOutput: {
                hookEventName: event.hook_event_name ?? 'PreToolUse',
                decision: {
                    behavior: 'allow'
                }
            },
            // Flat fields for compatibility
            status: 'answered',
            answer: answer.trim(),
            decision: 'allow',
            behavior: 'allow'
        });
        answer = '';
    }

    function onKeydown(e: KeyboardEvent) {
        if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); submit(); }
    }
</script>

<div class="q-card">
    <div class="q-header flex items-center gap-2">
        <HelpCircle size={14} color="var(--color-accent)" />
        <span class="text-sm" style="font-weight:600">Agent Question</span>
    </div>

    <div class="question-box text-xs">{questionText}</div>

    <div class="input-row">
        <textarea
            bind:value={answer}
            onkeydown={onKeydown}
            placeholder="Type your answer… (↵ to send)"
            rows="2"
            aria-label="Answer"
        ></textarea>
        <button class="btn btn-primary send-btn" onclick={submit} disabled={!answer.trim()} aria-label="Send">
            <Send size={13} />
        </button>
    </div>
</div>

<style>
    .q-card { display: flex; flex-direction: column; gap: 10px; }

    .question-box {
        background: rgba(255,255,255,0.05);
        border: 1px solid rgba(255,255,255,0.07);
        border-radius: 8px;
        padding: 8px 10px;
        color: var(--color-text-primary);
        line-height: 1.5;
    }

    .input-row {
        display: flex;
        gap: 8px;
        align-items: flex-end;
    }

    textarea {
        flex: 1;
        background: rgba(0,0,0,0.35);
        border: 1px solid rgba(255,255,255,0.1);
        border-radius: 8px;
        color: var(--color-text-primary);
        font-family: -apple-system, BlinkMacSystemFont, sans-serif;
        font-size: 13px;
        padding: 7px 10px;
        resize: none;
        outline: none;
        transition: border-color 0.2s;
    }
    textarea:focus { border-color: var(--color-accent); }
    textarea::placeholder { color: var(--color-text-secondary); }

    .send-btn {
        height: 36px;
        width: 36px;
        padding: 0;
        border-radius: 8px;
        flex-shrink: 0;
    }
</style>
