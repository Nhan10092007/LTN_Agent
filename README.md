# LTN_Agent (`ltn`)

> **Cross-platform (Linux, macOS, Windows), single-binary, local-first autonomous AI agent written in Rust (Edition 2024).**

**Status:** Active development — **Stage 1 (`v0.1` Core Engine & Interactive CLI)** in progress.

---

## Why `LTN_Agent`?

Modern AI agents are split into two disconnected worlds:

| Capability | Interactive Coding Agents *(Claude Code, Codex)* | 24/7 Cloud Agents *(Grok Bot, Claude Duet)* | **`LTN_Agent` (`ltn`)** |
| :--- | :--- | :--- | :--- |
| **Execution Model** | Reactive; stops when terminal closes | Always-on in heavy cloud VMs | **Dual-mode:** Seamless `Interactive ↔ 24/7 Daemon` (`attach`/`detach`) |
| **Footprint & Privacy** | Local to workspace | Cloud-locked credentials & data | **Local-first single binary (`<25MB RAM`)**, pure-Rust deps (`rustls`, bundled SQLite) |
| **Token Cost at 24/7** | Per-session interactive spend | Continuous LLM polling & retries | **Tiered Brain + Crystallize:** `$0`-token watchers & self-healing deterministic workflows |
| **Extensibility** | MCP Client | Closed connectors / slow browsers | **Built-in Rust tools + MCP Client (`stdio`/HTTP) + FTS5 Dynamic Tool Router** |

---

## Key Capabilities (Current & Planned)

- **Dual-Mode Runtime (`Interactive ↔ 24/7 Daemon`):** Pair-work directly in a fast terminal CLI (`rustyline`), then `/daemonize` tasks to a lightweight background daemon and `ltn attach` anytime like `tmux`.
- **Local-First AI & Seamless Failover:** Built on OpenAI-compatible SSE streaming with first-class support for **Ollama**, LM Studio, and `llama.cpp`, plus multi-provider automatic failover (`HTTP 429` / outage resilience).
- **Tiered Brain, Crystallize & Self-Healing:** Run Tier-0 Rust watchers and crystallized deterministic workflows at **$0 token cost**, waking LLMs only on real events or to self-heal broken workflows.
- **Deterministic Guardrails & Time-Travel:**
  - Granular glob `PermissionFirewall` (`ReadOnly` / `ReversibleWrite` / `RequiresApproval`).
  - Hard Invariants (anti-rule-amnesia), Lifecycle Hooks (`PreToolUse`, `PostToolUse`, `Stop`), Loop Circuit Breaker, Budget Governor, and Proof-of-Work Verifier Gate.
  - Durable Execution (SQLite WAL), Context Surgery (`/context`), `/compact`, `/plan`, and Time-Travel Checkpoints (`/rewind`).
- **Local Hybrid & Agentic RAG + Multi-Agent Swarm:** Embedded SQLite FTS5 + Vector + Reciprocal Rank Fusion (`/research`) and isolated Subagents / Parallel Swarm (`/swarm`) — zero external vector database required.
- **Smart Reactive MCP Hub:** Built-in local Rust tools + spec-compliant MCP Client (`stdio` & Streamable HTTP) + SQLite FTS5 Dynamic Tool Router to plug in dozens of apps without prompt bloat.

---

## Architecture & Workspace Layout

```text
  [CLI REPL]        [Embedded Web UI]        [Telegram / Desktop Notify]
       \                    |                           /
        +-------------------+--------------------------+
                            | (/api/v1/ws & AgentEvent)
                            v
  +-------------------------------------------------------------------+
  |  LTN_Agent Binary (Rust Edition 2024 — Linux / macOS / Windows)   |
  |  ltn-core (ReAct, Firewall, Hooks, Verifier, SQLite Checkpoints)  |
  |  ltn-rag (FTS5 + Vector + RRF)  |  ltn-daemon (24/7 WAL & IPC)    |
  +---------------------------------+---------------------------------+
                                    |
          +-------------------------+-------------------------+
          v                                                   v
  [Built-in Rust Tools]                              [ltn-mcp Hub]
  (FS Jail, Shell, Git)                    (External MCPs & Native rmcp)
```

### Cargo Workspace Crates

| Path | Role | Stage |
| :--- | :--- | :--- |
| `crates/ltn-core` | UI-agnostic agent engine: config, LLM streaming, `Tool` trait, ReAct loop, firewall, SQLite memory | Stage 1 (Active) |
| `crates/ltn-cli` | `ltn` binary: interactive Claude-Code-style REPL, slash commands, headless pipe mode (`ltn -p`) | Stage 1 (Active) |
| `crates/ltn-mcp` | JSON-RPC 2.0 MCP client (`stdio` / HTTP), `McpToolAdapter`, FTS5 Dynamic Tool Router | Stage 1–4 (Planned) |
| `crates/ltn-rag` | Local Hybrid RAG (SQLite FTS5 + Embeddings + RRF) and Agentic RAG (`/research`) | Stage 2 (Planned) |
| `crates/ltn-daemon` | 24/7 background daemon, Durable SQLite WAL, `/api/v1/ws` IPC, Crystallize, Git Worktree sandbox | Stage 3–4 (Planned) |
| `crates/ltn-web` | Embedded local Web Dashboard (`axum` + `rust-embed`) | Stage 5 (Planned) |
| `mcps/*` | Standalone open-source Native Rust MCP servers (`rmcp`) | Stage 5 (Planned) |

---

## Development & Verification

### Prerequisites
- **Rust `1.100+`** (Edition 2024)
- **Optional (Local AI):** [Ollama](https://ollama.com/) running at `http://localhost:11434/v1` (or any OpenAI-compatible server such as LM Studio or `llama.cpp`).

### Build, Lint & Test Gate
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

---

## Roadmap & License

- Full 6-stage, 19-milestone roadmap & architecture notes: [ROADMAP.md](./ROADMAP.md)
- Dual-licensed under **MIT** or **Apache-2.0**, at your option.
