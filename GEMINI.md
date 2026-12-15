# LTN_Agent — Project Rules & Engineering Guide

## 1. Project Overview

**LTN_Agent (`ltn`)** is a cross-platform (**Linux, macOS, Windows**), single-binary, local-first autonomous AI agent written in **Rust (Edition 2024)**. It unifies:

- **Builder Mode (Claude Code style):** Fast terminal CLI (`rustyline`), local files/shell/git tools, slash commands (`/plan`, `/compact`, `/context`, `/rewind`, `/skill`), Lifecycle Hooks, Auto Memory, and LSP integration.
- **24/7 Operator Mode (Grok Bot / Claude Duet style):** Lightweight `<25MB RAM` Rust daemon, Tier-0 `$0-token` watchers, Durable Execution (SQLite WAL), Proactive Heartbeat, `attach/detach` IPC, Smart Notification Hub, Telegram/Discord bridge, Crystallize & Self-Healing workflows, and Embedded Web UI.
- **Modern AI Architecture:** Local Hybrid + Agentic RAG (SQLite FTS5 + Vector + RRF), Multi-Agent Subagents & Parallel Swarm (`/swarm`), and a Smart Reactive MCP Hub (`stdio` / Streamable HTTP + FTS5 Dynamic Tool Router).

Full curriculum and milestone blueprint: [ROADMAP.md](./ROADMAP.md) (read specific milestone sections on demand; do not inline the entire file unnecessarily).

---

## 2. Collaboration & Execution Workflow

1. **Language:** Communicate with the user in **Vietnamese** (concise, direct, practical). Keep standard Rust, systems, and AI terminology in English (`ownership`, `borrowing`, `trait object`, `Send + Sync`, `tokio`, `JSON-RPC`, `MCP`, `FTS5`, `WAL`, `RRF`).
2. **Plan Before Complex Changes:** For new crates, milestones, or multi-file refactors, design interfaces, crate boundaries, and edge cases clearly first (using `feature-planner`) before modifying code.
3. **Production-Grade Implementation:** When asked to implement, scaffold, refactor, or fix code, write idiomatic, well-tested Rust Edition 2024 following `rust-coder` and `tdd-and-testing`, and run the mandatory verification gate (`code-audit`) before finishing.
4. **Roadmap Hygiene:** Only check off `- [x]` items in [ROADMAP.md](./ROADMAP.md) after verifying the implementation exists and passes automated tests.

---

## 3. Engineering Invariants

### Workspace & Toolchain
- **Rust Edition 2024** (`rustc 1.100+`), Cargo Workspace with `resolver = "2"`.
- Centralize shared dependency versions in root `[workspace.dependencies]`; member crates inherit with `.workspace = true`.

### Error Handling
- **Library crates** (`ltn-core`, `ltn-mcp`, `ltn-rag`, `ltn-daemon`) MUST expose typed errors using `thiserror`.
- **Binary crates** (`ltn-cli`) use `anyhow` for top-level error propagation and user-friendly reporting.
- **No `.unwrap()` or `.expect()` in production library code.** Permitted only inside `#[cfg(test)]` or statically provable invariants accompanied by an explicit inline comment explaining why it cannot panic.

### UI-Agnostic Core Separation
- `ltn-core` MUST NEVER depend on presentation or transport UI crates (`rustyline`, `owo-colors`, `ratatui`, `axum`, `clap`).
- Communicate outward strictly via `AgentEvent` streams/callbacks and abstract external boundaries behind `Send + Sync` async traits (`LlmProvider`, `Tool`, `ApprovalHandler`).

### Cross-Platform First (Linux / macOS / Windows)
- **Zero OS C-library dependencies:** Always use `reqwest` with `rustls-tls` (`default-features = false`) and `rusqlite` with `bundled`.
- **Path hygiene:** Always construct paths with `std::path::{Path, PathBuf}` and resolve OS config/data directories with `dirs`. Never hardcode `/`, `\`, or `~`.
- **OS-specific isolation:** Gate shell, process, service, and OS sandbox logic cleanly with `#[cfg(windows)]` and `#[cfg(unix)]` (or `target_os`).

### Security & Reliability Guardrails
- Every built-in and MCP tool MUST declare a `RiskTier` (`ReadOnly`, `ReversibleWrite`, `RequiresApproval`) enforced through `PermissionFirewall` (supporting glob `allow / ask / deny` rules).
- File tools MUST enforce workspace path jailing (`canonicalize` / traversal prevention, handling Windows `\\?\` prefixes safely).
- Shell, network, and MCP calls MUST enforce execution timeouts and UTF-8-safe output truncation.
- Never hardcode, log, or echo API keys, OAuth tokens, or secrets.

### Mandatory Verification Gate
Before completing any coding task or milestone, verify:
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

---

## 4. Workspace Skills (`.agents/skills/`)

Antigravity automatically discovers every skill below for both progressive on-demand activation and direct `/<skill-name>` invocation:

| Skill | Path | Purpose |
| :--- | :--- | :--- |
| `feature-planner` | [.agents/skills/feature-planner/SKILL.md](./.agents/skills/feature-planner/SKILL.md) | Milestone scoping, crate boundaries, public Rust traits/types, and verification planning before coding. |
| `rust-coder` | [.agents/skills/rust-coder/SKILL.md](./.agents/skills/rust-coder/SKILL.md) | Idiomatic Rust Edition 2024 implementation, `tokio` async safety, error discipline, and post-edit verification. |
| `tdd-and-testing` | [.agents/skills/tdd-and-testing/SKILL.md](./.agents/skills/tdd-and-testing/SKILL.md) | Deterministic offline unit/integration tests (`MockLlmProvider`, mock MCP `stdio`, `TempDir`, SQLite WAL). |
| `code-audit` | [.agents/skills/code-audit/SKILL.md](./.agents/skills/code-audit/SKILL.md) | Full quality gate, no-unwrap scan, UI-isolation, cross-platform/security audit, and `ROADMAP.md` sync. |
| `rust-agent-core` | [.agents/skills/rust-agent-core/SKILL.md](./.agents/skills/rust-agent-core/SKILL.md) | `ltn-core` & `ltn-cli`: Ollama SSE, `Tool` trait, ReAct, Firewall, Hooks, Circuit Breaker, Verifier, SQLite, `/plan`, `/compact`, `/rewind`. |
| `cross-platform-rust` | [.agents/skills/cross-platform-rust/SKILL.md](./.agents/skills/cross-platform-rust/SKILL.md) | Linux/macOS/Windows paths, shell spawning, `which`, IPC `/api/v1/ws`, services, notifications, and pure-Rust deps. |
| `mcp-and-lsp` | [.agents/skills/mcp-and-lsp/SKILL.md](./.agents/skills/mcp-and-lsp/SKILL.md) | JSON-RPC 2.0 `stdio`/HTTP MCP client, `stdout` hygiene, FTS5 `DynamicToolRouter`, `rmcp` servers, and LSP client. |
| `rag-and-multi-agent` | [.agents/skills/rag-and-multi-agent/SKILL.md](./.agents/skills/rag-and-multi-agent/SKILL.md) | `ltn-rag` 3-Tier RAG (Hybrid + Local GraphRAG + Agentic RAG), Subagents, Orca-style Fleet, and `JoinSet` Parallel Swarm `/swarm`. |
| `daemon-and-devops` | [.agents/skills/daemon-and-devops/SKILL.md](./.agents/skills/daemon-and-devops/SKILL.md) | 24/7 daemon, Durable SQLite WAL, Heartbeat, Crystallize/Self-Healing, Git Worktrees, 3-OS CI/CD, `<30MB` Docker, `tracing`. |
| `scalability-and-arch` | [.agents/skills/scalability-and-arch/SKILL.md](./.agents/skills/scalability-and-arch/SKILL.md) | Ports & Adapters traits, lazy-start/idle-shutdown, `tokio` backpressure & `Semaphore`, SQLite WAL tuning, and Cloud Open-Core scaling. |
