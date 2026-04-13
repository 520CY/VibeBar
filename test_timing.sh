#!/bin/bash
echo "Start $(date +%s.%N)"
INPUT='{"session_id":"test-timing","cwd":"/","hook_event_name":"PermissionRequest","tool_name":"Bash","tool_input":{"command":"echo test"}}'
RESPONSE=$(curl -s -X POST -H "Content-Type: application/json" -d "$INPUT" http://localhost:19876/hooks/blocking 2>/dev/null)
echo "End $(date +%s.%N) - Output: $RESPONSE"
