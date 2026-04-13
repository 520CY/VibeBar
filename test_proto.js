const { execSync } = require('child_process');

// Send blocking request AND wait for curl to exit
const proc = require('child_process').spawn('curl', [
  '-s', '-X', 'POST',
  '-d', '{"session_id":"test-claude-proto","cwd":"/","hook_event_name":"PermissionRequest","tool_name":"Bash","tool_input":{"command":"echo test"}}',
  '-H', 'Content-Type: application/json',
  'http://localhost:19876/hooks/blocking'
]);

let out = '';
proc.stdout.on('data', d => out += d);
proc.on('close', () => {
    console.log("CURL RETURNED RAW STRING:", JSON.stringify(out));
});

setTimeout(() => {
    console.log("Faking tauri resolve command...");
    // we just use a small rust CLI to call the HTTP or Svelte to resolve?
    // actually, since I can't click Svelte, let's just write a tiny Deno/Bun script to post to a new endpoint...
    // WAIT, VibeBar doesn't have a resolve endpoint!
    // Tell the user to click it!
    console.log("PLEASE CLICK ALLOW IN VIBEBAR NOW...");
}, 1000);
