<script lang="ts">
    import type { AgentSession, PendingInteraction } from '../types';
    import { HelpCircle, Send } from 'lucide-svelte';
    import { sessionStore } from '../store.svelte';
    import { fly } from 'svelte/transition';

    let { session }: { session: AgentSession } = $props();

    let interaction  = $derived(session.pending_interaction as PendingInteraction);
    let event        = $derived(interaction.event);

    // Recursively extract 'question' and 'options' values from deeply nested JSON (e.g. OpenCode payloads)
    function extractDeep(obj: any, targetKey: string): any {
        if (!obj || typeof obj !== 'object') return undefined;
        if (targetKey in obj) return obj[targetKey];
        if (Array.isArray(obj)) {
            for (let item of obj) {
                let res = extractDeep(item, targetKey);
                if (res !== undefined) return res;
            }
        } else {
            for (let key in obj) {
                let res = extractDeep(obj[key], targetKey);
                if (res !== undefined) return res;
            }
        }
        return undefined;
    }

    let extractedQuestion = $derived(extractDeep(event.tool_input, 'question') ?? extractDeep(event.tool_input, 'message') ?? extractDeep(event.tool_input, 'prompt'));
    let extractedOptions  = $derived(extractDeep(event.tool_input, 'options'));

    let questionText = $derived(extractedQuestion ?? `Debug: ${JSON.stringify(event.tool_input)}`);
    let options      = $derived(Array.isArray(extractedOptions) ? extractedOptions : []);

    let answer = $state('');

    async function submit(selectedAnswer?: string) {
        let finalAnswer = selectedAnswer ?? answer.trim();
        if (!finalAnswer) return;
        await sessionStore.resolveInteraction(session.id, {
            hookSpecificOutput: {
                hookEventName: event.hook_event_name ?? 'PreToolUse',
                decision: {
                    behavior: 'allow'
                }
            },
            // Flat fields for compatibility
            status: 'answered',
            answer: finalAnswer,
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

    {#if options.length > 0}
        <div class="options-list">
            {#each options as opt, i}
                {@const isObj = typeof opt === 'object' && opt !== null}
                {@const optLabel = typeof opt === 'string' ? opt : (opt?.label || opt?.text || opt?.name || opt?.title || opt?.value || JSON.stringify(opt))}
                {@const optDesc = isObj ? (opt?.description ?? opt?.detail ?? opt?.hint ?? '') : ''}
                {@const optValue = typeof opt === 'string' ? opt : (opt?.value !== undefined ? opt.value : optLabel)}
                <button class="option-btn" in:fly={{ y: 5, duration: 250, delay: i * 40 }} onclick={() => submit(optValue)}>
                    <div class="opt-label">{optLabel}</div>
                    {#if optDesc}
                        <div class="opt-desc">{optDesc}</div>
                    {/if}
                </button>
            {/each}
        </div>
    {/if}

    <div class="input-row">
        <textarea
            bind:value={answer}
            onkeydown={onKeydown}
            placeholder="Type your answer… (↵ to send)"
            rows="2"
            aria-label="Answer"
        ></textarea>
        <button class="btn btn-primary send-btn" onclick={() => submit()} disabled={!answer.trim()} aria-label="Send">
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

    .options-list {
        display: flex;
        flex-direction: column;
        gap: 6px;
    }

    .option-btn {
        background: rgba(255,255,255,0.05);
        border: 1px solid rgba(255,255,255,0.1);
        border-radius: 6px;
        padding: 8px 10px;
        color: var(--color-text-primary);
        font-size: 13px;
        text-align: left;
        cursor: pointer;
        transition: all 0.2s;
        display: flex;
        flex-direction: column;
        gap: 3px;
    }
    .option-btn:hover {
        background: rgba(255,255,255,0.1);
        border-color: var(--color-accent);
    }

    .opt-label {
        font-weight: 500;
        white-space: pre-wrap;
    }

    .opt-desc {
        color: rgba(255,255,255,0.5);
        font-size: 11px;
        white-space: pre-wrap;
        line-height: 1.4;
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
