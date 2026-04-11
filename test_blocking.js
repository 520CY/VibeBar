const { execSync } = require('child_process');

// Start the request in background
const proc = require('child_process').spawn('curl', [
  '-s', '-X', 'POST',
  '-H', 'Content-Type: application/json',
  '-d', '{"session_id":"test-claude","cwd":"/tmp","hook_event_name":"PermissionRequest","tool_name":"Bash","tool_input":{"command":"echo Hello"}}',
  'http://localhost:19876/hooks/blocking'
]);

let output = '';
proc.stdout.on('data', d => output += d);
proc.on('close', () => console.log('CURL OUTPUT:', output));
