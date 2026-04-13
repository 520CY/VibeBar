#!/bin/bash
NEWEST=$(ls -t ~/.claude/transcripts/*.jsonl | head -n 1)
echo "Newest is $NEWEST"
cat "$NEWEST" | tail -n 5
