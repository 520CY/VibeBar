curl -s -X POST -H "Content-Type: application/json" -d '{"session_id":"dummy","cwd":"/","hook_event_name":"PermissionRequest","tool_name":"Bash","tool_input":{"command":"echo dummy"}}' http://localhost:19876/hooks/blocking &
sleep 1
