<div align="center">

<h1>
  <img src="src-tauri/icons/128x128.png" width="48" height="48" alt="VibeBar icon" style="vertical-align:middle; margin-right:10px"/>
  VibeBar
</h1>

**A living Dynamic Island for your AI coding agents — built natively for macOS.**

[![macOS](https://img.shields.io/badge/macOS-12%2B-black?logo=apple&logoColor=white)](https://www.apple.com/macos/)
[![Tauri](https://img.shields.io/badge/Tauri-v2-24C8DB?logo=tauri&logoColor=white)](https://tauri.app)
[![Svelte](https://img.shields.io/badge/Svelte-5-FF3E00?logo=svelte&logoColor=white)](https://svelte.dev)
[![Rust](https://img.shields.io/badge/Rust-2021-CE422B?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

</div>

---

## What is VibeBar?

VibeBar is a **native macOS menu-bar utility** that gives your AI coding agents a face. It sits unobtrusively at the top of your screen — a sleek, translucent pill that expands into a full control panel the moment your agent needs attention.

When Claude Code, Codex CLI, Gemini CLI, OpenCode, or Cursor is working, VibeBar comes alive with shimmer animations and an animated **VibeCreature** that reflects the agent's emotional state. When the agent asks for permission or has a question, the pill flares amber and waits for your decision — no terminal window hunting required.

Think of it as the **Dynamic Island for your AI workflow**.

---

## ✨ Key Features

| Feature | Description |
|---|---|
| 🌊 **Dynamic Island UI** | Spring-physics expansion that feels native to macOS; collapses to a ~220px pill when idle |
| 🐾 **VibeCreature** | An animated SVG organic form that adapts its mood — idle shimmer, thinking pulse, alert flash, success celebration |
| ⚡ **Real-time Agent Events** | Rust-powered local HTTP server (Axum) captures all hook events with sub-millisecond latency |
| 🔐 **Blocking Approvals** | Intercepts `PermissionRequest` / `BeforeTool` / `AskUserQuestion` events and suspends the agent until you approve or deny — right from the pill |
| 🗂️ **Multi-Session Management** | Track and switch between concurrent agent sessions with a lightning-fast agent switcher |
| ⏱️ **Timeline Machine** | Chronological event log for every session — see exactly what your agent did and when |
| 💰 **Cost Tracker** | Live token usage and estimated USD cost per session, shown inline on the pill |
| ⏸️ **Pause / Resume** | Soft-pause an agent mid-task without killing the process |
| 🔔 **Vibe Summary Toast** | A beautiful completion notification summarises what the agent accomplished |
| 🎵 **Contextual Audio** | Subtle sound feedback for approvals, denials, and task completion (toggleable) |
| ⌨️ **Global Shortcut** | `⌘⇧R` opens Settings from anywhere; right-click the pill for quick actions |
| 🔌 **Zero-Config Hook Injection** | Automatically writes hooks into Claude Code, Codex CLI, Gemini CLI, OpenCode, and Cursor on every launch |

---

## 🤖 Supported AI Agents

VibeBar integrates with the hook/plugin systems of the following agents out of the box:

| Agent | Hook Mechanism |
|---|---|
| **Claude Code** | `~/.claude/settings.json` hooks |
| **Codex CLI** | `~/.codex/hooks.json` + `config.toml` |
| **Gemini CLI** | `~/.gemini/settings.json` hooks |
| **OpenCode** | `~/.config/opencode/plugins/vibebar.ts` TypeScript plugin |
| **Cursor** | `~/.cursor/hooks.json` hooks |

All agents share a single shell bridge script (`~/.agentbar/bin/vibebar-hook`) that routes events into VibeBar's local HTTP server on `localhost:19876`.

---

## 📐 Architecture

```
┌─────────────────────────────────────────┐
│            macOS Menu Bar               │
│  ┌─────────────────────────────────┐    │
│  │        VibeBar Pill (NSPanel)   │    │
│  │  VibeCreature · Status · Cost   │    │
│  └─────────────────────────────────┘    │
└─────────────────────────────────────────┘
            ▲ Tauri IPC (invoke/emit)
            │
┌───────────────────────────────────────────────┐
│                  Rust Backend                  │
│  ┌──────────────┐  ┌────────────────────────┐ │
│  │  Hook Server │  │   Session Manager       │ │
│  │  Axum HTTP   │  │   (State Machine)       │ │
│  │  :19876      │◄─┤   idle → running →      │ │
│  │              │  │   waiting → done        │ │
│  └──────┬───────┘  └────────────────────────┘ │
│         │                                      │
│  ┌──────▼────────┐  ┌────────────────────────┐ │
│  │ Hook Injector │  │   Cost Tracker          │ │
│  │ (auto-injects │  │   Terminal Jumper       │ │
│  │  agent hooks) │  │   Screen Helper         │ │
│  └───────────────┘  └────────────────────────┘ │
└───────────────────────────────────────────────┘
            ▲ HTTP POST (vibebar-hook script)
            │
┌───────────────────────┐
│   AI Agent Process    │
│  (Claude / Codex /    │
│   Gemini / OpenCode)  │
└───────────────────────┘
```

**Event flow:**
1. Agent fires a hook → `vibebar-hook` shell bridge runs.
2. Bridge enriches the payload (terminal app, agent source, tty) and POSTs to `localhost:19876`.
3. Rust `HookServer` (Axum) routes to `handle_async_event` or `handle_blocking_event`.
4. `SessionManager` updates state; a snapshot is emitted via Tauri `emit()` to the Svelte frontend.
5. For blocking events, the server **suspends the agent via oneshot channel** until the user responds in the pill UI.

---

## 🚀 Getting Started

### Prerequisites

| Tool | Version |
|---|---|
| macOS | 12 Monterey or later |
| Xcode Command Line Tools | latest |
| [Rust](https://rustup.rs/) | stable (1.78+) |
| [Bun](https://bun.sh/) | 1.x |

### Install

```bash
git clone https://github.com/changyuan/vibebar.git
cd vibebar
bun install
```

### Run in development

```bash
bun run tauri dev
```

### Build for production

```bash
bun run tauri build
```

The signed `.app` bundle will appear in `src-tauri/target/release/bundle/macos/`.

---

## ⚙️ Configuration

VibeBar persists its settings to `~/.agentbar/config.json`. You can adjust everything from the Settings window (`⌘⇧R`):

| Setting | Description |
|---|---|
| **Bar position** | Horizontal position of the pill (drag to reposition, saved automatically) |
| **Bar width** | Pill width in logical pixels |
| **Idle opacity** | Transparency when no agent is running (0.0 – 1.0) |
| **Theme** | `default` · `void` · `kawaii` — changes pill colour palette and sound pack |
| **Sound** | Enable/disable contextual audio feedback |

### Hook management

VibeBar auto-injects its hooks on every launch. If you need manual control:

- **Re-inject:** Tray icon → *Re-inject Hooks* (or right-click pill → *↺ Re-inject Hooks*)
- **Uninstall:** Tray icon → *Uninstall Hooks* (restores your original agent configs from backup)

---

## 🏗️ Tech Stack

| Layer | Technology |
|---|---|
| **UI Framework** | Svelte 5 (runes API) + SvelteKit |
| **Desktop Shell** | Tauri v2 (Rust runtime) |
| **Windowing** | `tauri-nspanel` — renders VibeBar as an `NSPanel` floating above all windows |
| **HTTP Server** | [Axum](https://github.com/tokio-rs/axum) 0.8 — async event receiver inside the Rust process |
| **Async Runtime** | Tokio |
| **Serialisation** | Serde / serde_json |
| **macOS Native API** | `objc2` / `objc2-app-kit` — direct Cocoa calls for mouse passthrough and window level |
| **Animation** | Svelte `spring()` + CSS keyframe animations |
| **Build Tooling** | Vite 6, Bun |

---

## 📁 Project Structure

```
VibeBar/
├── src/                        # Svelte frontend
│   ├── app.css                 # Global design tokens & utilities
│   ├── app.html                # HTML shell
│   ├── routes/
│   │   ├── +page.svelte        # Dynamic Island main view
│   │   └── settings/           # Settings window
│   └── lib/
│       ├── components/
│       │   ├── VibeCreature.svelte   # Animated AI avatar
│       │   ├── PermissionCard.svelte # Blocking approval card
│       │   ├── QuestionCard.svelte   # Agent question card
│       │   ├── SessionList.svelte    # Active sessions panel
│       │   ├── VibeSummary.svelte    # Task completion toast
│       │   ├── TimelinePanel.svelte  # Session event timeline
│       │   ├── StatusDot.svelte      # Inline status indicator
│       │   ├── LiveTranscript.svelte # Live transcript viewer
│       │   ├── NotchView.svelte      # Notch layout helper
│       │   └── Toast.svelte          # Generic toast
│       ├── store.svelte.ts     # Reactive session state (Svelte runes)
│       ├── types.ts            # Shared TypeScript types
│       ├── sound.ts            # Audio feedback engine
│       └── utils.ts            # Formatting helpers
└── src-tauri/                  # Rust backend
    ├── src/
    │   ├── lib.rs              # App bootstrap, NSPanel, tray, global shortcut
    │   ├── main.rs             # Entry point
    │   ├── hook_server.rs      # Axum HTTP server (async + blocking routes)
    │   ├── hook_injector.rs    # Auto-inject hooks into all supported agents
    │   ├── session_manager.rs  # Session state machine
    │   ├── cost_tracker.rs     # Token & cost accumulation
    │   ├── terminal_jumper.rs  # Focus the originating terminal window
    │   ├── screen_helper.rs    # macOS screen geometry + mouse tracking
    │   ├── commands.rs         # All Tauri `invoke` command handlers
    │   └── models/
    │       ├── hook_event.rs   # HookEvent deserialization
    │       └── session.rs      # Session data model
    ├── Cargo.toml
    ├── tauri.conf.json
    └── icons/
```

---

## 🛡️ Privacy & Security

- **100% local** — VibeBar never sends any data to external servers. All communication is over `localhost:19876`.
- **No telemetry.** No analytics. No accounts.
- **Hook safety** — orignal agent config files are backed up (`.agentbar-backup` extension) before any modification. Uninstall restores them atomically.
- **Minimal permissions** — the app requests only what macOS requires for an NSPanel overlay (no Accessibility permissions needed).

---

## 🤝 Contributing

Pull requests are welcome. For significant changes, please open an issue first to discuss what you would like to change.

```bash
# Run type checking
bun run check

# Run in dev mode with hot-reload
bun run tauri dev
```

---

## 📄 License

[MIT](LICENSE) © changyuan
