/**
 * VibeBar Sound Engine
 * Pure Web Audio API synthesis — zero external audio files.
 * Each theme maps to a distinct tonal palette.
 */

let ctx: AudioContext | null = null;
let enabled = true;
let currentTheme = 'retro';

function getCtx(): AudioContext {
	if (!ctx) ctx = new AudioContext();
	return ctx;
}

export function setSoundEnabled(v: boolean) { enabled = v; }
export function isSoundEnabled() { return enabled; }
export function setSoundTheme(t: string) { currentTheme = t; }

// ── Tone palettes per theme ─────────────────────────────────────────────

interface TonePalette {
	notify:   { freq: number; type: OscillatorType; dur: number; };
	complete: { freq: number; type: OscillatorType; dur: number; };
	error:    { freq: number; type: OscillatorType; dur: number; };
	tick:     { freq: number; type: OscillatorType; dur: number; };
}

const palettes: Record<string, TonePalette> = {
	retro: {
		notify:   { freq: 880,  type: 'square',   dur: 0.12 },
		complete: { freq: 1320, type: 'square',   dur: 0.18 },
		error:    { freq: 220,  type: 'square',   dur: 0.25 },
		tick:     { freq: 660,  type: 'square',   dur: 0.04 },
	},
	dark: {
		notify:   { freq: 740,  type: 'sine',     dur: 0.15 },
		complete: { freq: 987,  type: 'sine',     dur: 0.22 },
		error:    { freq: 330,  type: 'triangle', dur: 0.30 },
		tick:     { freq: 587,  type: 'sine',     dur: 0.05 },
	},
	latte: {
		notify:   { freq: 698,  type: 'triangle', dur: 0.14 },
		complete: { freq: 880,  type: 'triangle', dur: 0.20 },
		error:    { freq: 294,  type: 'triangle', dur: 0.28 },
		tick:     { freq: 523,  type: 'triangle', dur: 0.04 },
	},
	kawaii: {
		notify:   { freq: 1047, type: 'sine',     dur: 0.10 },
		complete: { freq: 1397, type: 'sine',     dur: 0.16 },
		error:    { freq: 440,  type: 'sine',     dur: 0.20 },
		tick:     { freq: 784,  type: 'sine',     dur: 0.03 },
	},
	void: {
		notify:   { freq: 587,  type: 'sine',     dur: 0.25 },
		complete: { freq: 784,  type: 'sine',     dur: 0.35 },
		error:    { freq: 196,  type: 'sine',     dur: 0.40 },
		tick:     { freq: 440,  type: 'sine',     dur: 0.06 },
	},
	msn: {
		notify:   { freq: 800,  type: 'square',   dur: 0.08 },
		complete: { freq: 1200, type: 'square',   dur: 0.12 },
		error:    { freq: 300,  type: 'square',   dur: 0.18 },
		tick:     { freq: 600,  type: 'square',   dur: 0.03 },
	},
	dmx: {
		notify:   { freq: 660,  type: 'sawtooth', dur: 0.10 },
		complete: { freq: 880,  type: 'sawtooth', dur: 0.15 },
		error:    { freq: 220,  type: 'sawtooth', dur: 0.25 },
		tick:     { freq: 440,  type: 'sawtooth', dur: 0.04 },
	},
	watercolor: {
		notify:   { freq: 523,  type: 'sine',     dur: 0.20 },
		complete: { freq: 698,  type: 'sine',     dur: 0.30 },
		error:    { freq: 262,  type: 'sine',     dur: 0.35 },
		tick:     { freq: 392,  type: 'sine',     dur: 0.05 },
	},
};

function getPalette(): TonePalette {
	return palettes[currentTheme] || palettes.dark;
}

// ── Core synth ──────────────────────────────────────────────────────────

function playTone(freq: number, type: OscillatorType, duration: number, volume = 0.12) {
	if (!enabled) return;
	try {
		const ac = getCtx();
		const osc = ac.createOscillator();
		const gain = ac.createGain();
		osc.type = type;
		osc.frequency.setValueAtTime(freq, ac.currentTime);
		gain.gain.setValueAtTime(volume, ac.currentTime);
		// Soft fade-out to avoid clicks
		gain.gain.exponentialRampToValueAtTime(0.001, ac.currentTime + duration);
		osc.connect(gain);
		gain.connect(ac.destination);
		osc.start(ac.currentTime);
		osc.stop(ac.currentTime + duration);
	} catch {
		// AudioContext not available — silently ignore
	}
}

// ── Public API ──────────────────────────────────────────────────────────

/** Permission request or question arrived — attention needed */
export function playNotify() {
	const p = getPalette().notify;
	playTone(p.freq, p.type, p.dur, 0.10);
	// Second harmonic for a "ding-dong" feel
	setTimeout(() => playTone(p.freq * 1.5, p.type, p.dur * 0.7, 0.06), p.dur * 500);
}

/** Agent session completed successfully */
export function playComplete() {
	const p = getPalette().complete;
	playTone(p.freq * 0.75, p.type, p.dur, 0.08);
	setTimeout(() => playTone(p.freq, p.type, p.dur * 0.8, 0.10), 120);
	setTimeout(() => playTone(p.freq * 1.25, p.type, p.dur * 0.6, 0.07), 240);
}

/** Agent session failed or errored */
export function playError() {
	const p = getPalette().error;
	playTone(p.freq, p.type, p.dur, 0.12);
	setTimeout(() => playTone(p.freq * 0.8, p.type, p.dur, 0.10), 180);
}

/** Subtle tick — e.g. tool invocation */
export function playTick() {
	const p = getPalette().tick;
	playTone(p.freq, p.type, p.dur, 0.04);
}
