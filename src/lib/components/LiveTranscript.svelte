<script lang="ts">
    import { invoke } from '@tauri-apps/api/core';
    import { onMount, onDestroy } from 'svelte';
    import { Terminal } from 'lucide-svelte';

    let { sessionId, isDone = false } = $props<{ sessionId: string, isDone?: boolean }>();
    
    let transcriptLines = $state<any[]>([]);
    let intervalId: ReturnType<typeof setInterval> | undefined = undefined;
    
    // We flatten the message blocks into displayable lines
    let displayableLines = $derived(() => {
        let lines: any[] = [];
        for (const log of transcriptLines) {
            if (log.type === 'user' || log.type === 'assistant') {
                const content = log.message?.content;
                if (typeof content === 'string') {
                    lines.push({ type: log.message.role || log.type, content });
                } else if (Array.isArray(content)) {
                    for (const block of content) {
                        if (block.type === 'text') {
                            lines.push({ type: log.message.role || log.type, content: block.text });
                        } else if (block.type === 'tool_use') {
                            lines.push({ type: 'tool_use', tool_name: block.name, command: block.input?.command || JSON.stringify(block.input) });
                        } else if (block.type === 'tool_result') {
                            let resContent = block.content;
                            if (typeof resContent !== 'string') resContent = JSON.stringify(resContent);
                            lines.push({ type: 'tool_result', content: resContent });
                        }
                    }
                }
            }
        }
        return lines.slice(-5); // show last 5
    });

    async function fetchTranscript() {
        try {
            transcriptLines = await invoke('read_transcript', { sessionId });
        } catch (e) {
            console.error('Failed to fetch transcript:', e);
        }
    }

    $effect(() => {
        fetchTranscript();
        if (intervalId) clearInterval(intervalId);
        intervalId = setInterval(fetchTranscript, 1500);
        
        return () => {
            if (intervalId) clearInterval(intervalId);
        };
    });
</script>

<div class="live-transcript">
    {#if displayableLines().length === 0}
        <div class="line text-muted flex items-center gap-1">
            <span class="loading-dot"></span> Waiting for terminal stream...
        </div>
    {:else}
        {#each displayableLines() as line}
            <div class="line">
                {#if line.type === 'user'}
                    <span class="prefix user">You:</span> <span class="content block truncate max-w-[280px]">{line.content}</span>
                {:else if line.type === 'tool_use'}
                    <span class="prefix tool flex items-center gap-1">
                        <Terminal size={10} /> {line.tool_name}
                    </span> 
                    <span class="muted-cmd truncate block">{line.command || 'Running...'}</span>
                {:else if line.type === 'tool_result'}
                    <span class="prefix sys">Result:</span> <span class="content sys block truncate max-w-[280px]">{line.content}</span>
                {:else if line.type === 'assistant'}
                    <span class="prefix claude">Claude:</span> <span class="content block truncate max-w-[280px]">{line.content}</span>
                {/if}
            </div>
        {/each}
        {#if displayableLines().length > 0 && displayableLines()[displayableLines().length - 1].type !== 'tool_result' && !isDone}
            <div class="line text-muted flex items-center gap-1">
                <span class="loading-dot"></span> Thinking...
            </div>
        {/if}
    {/if}
</div>

<style>
    .live-transcript {
        margin-top: 5px;
        background: var(--color-crt-bg);
        border: 1px solid var(--color-border);
        border-radius: var(--btn-radius, 4px);
        padding: 8px 10px;
        font-family: var(--font-mono);
        font-size: 13px;
        display: flex;
        flex-direction: column;
        gap: 3px;
        position: relative;
        overflow: hidden;
    }
    .line {
        color: var(--color-text-on-crt);
        line-height: 1.4;
        display: flex;
        gap: 6px;
        position: relative;
        z-index: 2;
    }
    .prefix {
        font-weight: 600;
        flex-shrink: 0;
        opacity: 0.8;
    }
    .content {
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
        color: var(--color-text-primary);
        opacity: 0.9;
    }
    .user { color: var(--color-accent); }
    .claude { color: var(--color-text-on-crt); }
    .tool { color: var(--color-warning); align-items: center; }
    .sys { color: var(--color-crt-dim); }
    .muted-cmd {
        color: var(--color-text-secondary);
        max-width: 200px;
    }
    .loading-dot {
        display: inline-block;
        width: 6px;
        height: 12px;
        background: var(--color-text-on-crt);
        animation: blink-cursor 1s step-end infinite;
        position: relative;
        z-index: 2;
        margin-right: 4px;
        border-radius: 1px;
    }
    @keyframes blink-cursor {
        0%, 100% { opacity: 1; }
        50% { opacity: 0; }
    }
</style>
