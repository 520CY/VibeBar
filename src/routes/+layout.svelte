<script lang="ts">
	import '../app.css';
	import { invoke } from '@tauri-apps/api/core';
	import { listen } from '@tauri-apps/api/event';
	import { onMount } from 'svelte';

	let { children } = $props();

	function applyTheme(theme: string) {
		document.documentElement.dataset.theme = theme;
	}

	onMount(async () => {
		// Load persisted theme
		const saved = await invoke<string>('get_theme').catch(() => 'retro');
		applyTheme(saved);

		// Live-update when changed from Settings
		const unlisten = await listen<string>('theme-changed', (ev) => {
			applyTheme(ev.payload);
		});
		return unlisten;
	});
</script>

{@render children()}
