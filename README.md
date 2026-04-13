<div align="center">
<br/>

# VibeBar

**Your AI agents, finally visible.**

A Dynamic Island for Claude Code, Codex, Gemini CLI, OpenCode & Cursor —  
built with Tauri + Svelte + Rust, native on macOS.

[![Release](https://img.shields.io/github/v/release/520CY/VibeBar?color=black&label=download&logo=apple)](https://github.com/520CY/VibeBar/releases/latest)
[![macOS](https://img.shields.io/badge/macOS-12%2B-black)](https://www.apple.com/macos/)
[![License: MIT](https://img.shields.io/badge/license-MIT-black)](LICENSE)

<br/>
</div>

---

VibeBar sits at the very top of your screen — a translucent pill that breathes, pulses, and glows with whatever your AI agent is doing right now.

When everything's running: shimmer.  
When it needs you: the pill flares amber, expands, and waits.  
When it's done: confetti, a summary toast, and back to silence.

No windows. No notifications. No context switching.

---

## What it does

- **Blocks + intercepts** `PermissionRequest`, `BeforeTool`, `AskUserQuestion` — approve or deny directly in the pill
- **Tracks** multiple concurrent sessions; switch between agents with ⌘1 / ⌘2 / ⌘3
- **Shows** live token cost, elapsed time, and current step — all inline on the collapsed bar
- **Injects hooks automatically** into Claude Code, Codex CLI, Gemini CLI, OpenCode, and Cursor on every launch
- **Jumps** to the originating terminal window when you click in
- **Timeline Machine** — full event log per session so you can see exactly what the agent did
- **Pause / Resume** without killing the process
- **Plays sounds** + haptic feedback that match the moment (toggleable)
- **VibeCreature** — a little animated thing that lives in the pill and reflects the agent's mood

---

## Install

Download [`VibeBar_0.1.0_universal.dmg`](https://github.com/520CY/VibeBar/releases/latest) → drag to `/Applications` → launch.

Universal binary. Runs native on Intel and Apple Silicon.

**First launch on a new Mac:**
```sh
sudo xattr -rd com.apple.quarantine /Applications/VibeBar.app
```

---

## How it works

```
AI Agent  →  vibebar-hook (shell)  →  localhost:19876 (Rust/Axum)
                                             ↓
                                     SessionManager
                                             ↓
                                    Tauri emit → Svelte UI
```

Blocking events suspend the agent via a `tokio::oneshot` channel until you respond. Everything else is fire-and-forget async.

---

## Stack

Tauri v2 · Svelte 5 (runes) · Rust · Axum · tauri-nspanel · objc2

---

## Build from source

```sh
git clone https://github.com/520CY/VibeBar.git && cd VibeBar
bun install
bun run tauri dev                              # dev
bun run tauri build --target universal-apple-darwin   # release
```

Requires: Rust stable, Bun, macOS 12+, Xcode CLT.

---

<div align="center">
<sub>MIT © changyuan</sub>
</div>
