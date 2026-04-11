<script lang="ts">
    import type { AgentSession, PendingInteraction } from '../types';
    import { HelpCircle, Send } from 'lucide-svelte';
    import { sessionStore } from '../store.svelte';

    let { session }: { session: AgentSession } = $props();
    
    let interaction = $derived(session.pending_interaction as PendingInteraction);
    let event = $derived(interaction.event);
    
    // Fallback display values
    let questionText = $derived(event.tool_input?.question || 'No question provided by Agent.');
    
    let answerText = $state("");

    async function handleSubmit() {
        if (!answerText.trim()) return;
        
        await sessionStore.resolveInteraction(session.id, {
            status: "answered",
            answer: answerText
        });
        answerText = "";
    }

    function handleKeydown(e: KeyboardEvent) {
        if (e.key === 'Enter' && !e.shiftKey) {
            e.preventDefault();
            handleSubmit();
        }
    }
</script>

<div class="card question-card">
    <div class="header">
        <div class="title-row flex items-center gap-2">
            <HelpCircle size={16} color="var(--color-accent)" />
            <h3 class="text-sm">Agent Question</h3>
        </div>
        <span class="text-xs text-muted truncate source" title={event.cwd}>{event.cwd}</span>
    </div>

    <div class="content">
        <div class="question-box">
            <p class="text-xs m-0">{questionText}</p>
        </div>

        <div class="input-area">
            <textarea
                bind:value={answerText}
                onkeydown={handleKeydown}
                placeholder="Type your answer... (Press Enter to send)"
                rows="2"
                aria-label="Answer input"
            ></textarea>
            <button 
                class="btn btn-primary" 
                disabled={!answerText.trim()} 
                onclick={handleSubmit}
                aria-label="Send Answer"
            >
                <Send size={14} />
            </button>
        </div>
    </div>
</div>

<style>
    .question-card {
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

    .question-box {
        background-color: rgba(255, 255, 255, 0.05);
        border: 1px solid var(--color-border);
        border-radius: 6px;
        padding: 10px;
        margin-bottom: 12px;
    }

    .m-0 {
        margin: 0;
    }

    .input-area {
        position: relative;
        display: flex;
        align-items: flex-end;
        gap: 8px;
    }

    textarea {
        flex: 1;
        background-color: rgba(0, 0, 0, 0.3);
        border: 1px solid var(--color-border);
        border-radius: 6px;
        color: var(--color-text-primary);
        padding: 8px;
        font-family: inherit;
        font-size: 13px;
        resize: none;
        outline: none;
        transition: border-color 0.2s;
    }

    textarea:focus {
        border-color: var(--color-accent);
    }

    textarea::placeholder {
        color: var(--color-text-secondary);
    }

    button {
        padding: 8px 12px;
        height: 100%;
        min-height: 34px;
        margin-bottom: 2px;
    }

    button:disabled {
        opacity: 0.5;
        cursor: not-allowed;
    }
</style>
