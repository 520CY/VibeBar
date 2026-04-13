<script lang="ts">
    import type { TimelineEvent } from '../types';
    import { fly } from 'svelte/transition';
    import { CheckCircle2, CircleDashed, TerminalSquare, AlertCircle, MessageSquare } from 'lucide-svelte';

    let { events }: { events: TimelineEvent[] } = $props();

    function formatTime(iso: string) {
        return new Date(iso).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' });
    }

    function getIconProps(type: string) {
        switch (type) {
            case 'tool': return { component: CheckCircle2, color: '#4ade80' }; // green
            case 'tool_intent': return { component: CircleDashed, color: '#facc15' }; // yellow
            case 'permission': return { component: AlertCircle, color: '#f87171' }; // red
            case 'question': return { component: MessageSquare, color: '#60a5fa' }; // blue
            case 'decision': return { component: TerminalSquare, color: '#c084fc' }; // purple
            default: return { component: CircleDashed, color: '#9ca3af' }; // gray
        }
    }
</script>

<div class="timeline-container">
    {#if events.length === 0}
        <div class="empty flex items-center justify-center p-4 text-xs text-muted">
            No events recorded yet.
        </div>
    {:else}
        <div class="track-line"></div>
        {#each events as ev, i}
            {@const icon = getIconProps(ev.event_type)}
            <div class="timeline-item" in:fly={{ y: 20, duration: 400, delay: i * 50 }}>
                <div class="time-col">{formatTime(ev.timestamp)}</div>
                <div class="icon-col">
                    <div class="node-bg" style="background-color: {icon.color}20">
                        <svelte:component this={icon.component} size={13} color={icon.color} />
                    </div>
                </div>
                <div class="content-col">
                    <div class="title">{ev.title}</div>
                    {#if ev.description}
                        <div class="desc">{ev.description}</div>
                    {/if}
                </div>
            </div>
        {/each}
    {/if}
</div>

<style>
    .timeline-container {
        position: relative;
        padding: 5px 0 10px;
        display: flex;
        flex-direction: column;
        gap: 12px;
    }

    .track-line {
        position: absolute;
        left: 65px;
        top: 15px;
        bottom: 10px;
        width: 1px;
        background: linear-gradient(to bottom, transparent, rgba(255,255,255,0.1) 10%, rgba(255,255,255,0.1) 90%, transparent);
        z-index: 0;
    }

    .timeline-item {
        display: flex;
        align-items: flex-start;
        gap: 10px;
        position: relative;
        z-index: 1;
    }

    .time-col {
        width: 45px;
        text-align: right;
        font-family: 'VT323', monospace;
        font-size: 13px;
        color: rgba(255,255,255,0.5);
        padding-top: 3px;
    }

    .icon-col {
        width: 20px;
        display: flex;
        justify-content: center;
        margin-top: 1px;
    }

    .node-bg {
        width: 20px;
        height: 20px;
        border-radius: 50%;
        display: flex;
        align-items: center;
        justify-content: center;
        border: 1px solid rgba(255,255,255,0.05);
        backdrop-filter: blur(4px);
    }

    .content-col {
        flex: 1;
        background: rgba(255,255,255,0.03);
        border: 1px solid rgba(255,255,255,0.05);
        border-radius: 8px;
        padding: 6px 10px;
        margin-top: -2px;
    }

    .title {
        font-family: var(--font-ui);
        font-size: 12px;
        font-weight: 500;
        color: var(--color-text-primary);
        line-height: 1.3;
    }

    .desc {
        font-family: var(--font-ui);
        font-size: 11px;
        color: rgba(255,255,255,0.6);
        margin-top: 3px;
        line-height: 1.4;
        white-space: pre-wrap;
    }
</style>
