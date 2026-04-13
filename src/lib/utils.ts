/**
 * Format an elapsed time from a start ISO timestamp to a compact string.
 * Examples: "12s", "3m 45s", "1h 23m"
 */
export function formatElapsed(startIso: string, now?: Date): string {
	const start = new Date(startIso).getTime();
	const current = (now ?? new Date()).getTime();
	const diffSec = Math.max(0, Math.floor((current - start) / 1000));

	if (diffSec < 60) return `${diffSec}s`;
	const m = Math.floor(diffSec / 60);
	const s = diffSec % 60;
	if (m < 60) return `${m}m ${s}s`;
	const h = Math.floor(m / 60);
	const rm = m % 60;
	return `${h}h ${rm}m`;
}

/**
 * Format a duration in seconds to compact string.
 */
export function formatDuration(secs: number): string {
	if (secs < 60) return `${Math.round(secs)}s`;
	const m = Math.floor(secs / 60);
	const s = Math.round(secs % 60);
	if (m < 60) return `${m}m ${s}s`;
	const h = Math.floor(m / 60);
	const rm = m % 60;
	return `${h}h ${rm}m`;
}
