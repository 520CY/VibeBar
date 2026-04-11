<script lang="ts">
    import { fade } from 'svelte/transition';
    let { title, message, type = 'info' } = $props();
</script>

<div class="toast {type}" transition:fade={{ duration: 200 }}>
    <div class="toast-indicator"></div>
    <div class="toast-content flex-col gap-1">
        <h4 class="text-sm">{title}</h4>
        <p class="text-xs text-muted m-0">{message}</p>
    </div>
</div>

<style>
    .toast {
        background-color: var(--color-bg-secondary);
        border: 1px solid var(--color-border);
        border-radius: 8px;
        box-shadow: 0 4px 12px rgba(0,0,0,0.3);
        display: flex;
        overflow: hidden;
        margin-top: 8px;
    }

    .toast-indicator {
        width: 4px;
        flex-shrink: 0;
    }

    .info .toast-indicator { background-color: var(--color-accent); }
    .success .toast-indicator { background-color: var(--color-success); }
    .warning .toast-indicator { background-color: var(--color-warning); }
    .error .toast-indicator { background-color: var(--color-danger); }

    .toast-content {
        padding: 10px 12px;
    }

    .m-0 { margin: 0; }
</style>
