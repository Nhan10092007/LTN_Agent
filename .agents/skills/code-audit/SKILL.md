---
name: code-audit
description: >-
  Workspace quality gate, security and cross-platform audit, and ROADMAP.md
  milestone verification skill. Activate when reviewing code changes, verifying
  a completed feature or milestone, or checking workspace health before commits
  or releases.
---

# Code Audit & Verification Gate (`LTN_Agent`)

Run this structured audit before committing changes, closing a milestone, or marking items done in `ROADMAP.md`.

## Audit Checklist

### 1. Rust Toolchain & Test Gate
If `Cargo.toml` exists at the repository root, run:
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
Every command must exit `0` with zero warnings.

### 2. Panic & Error-Handling Hygiene
- Scan non-test production code in library crates (`crates/ltn-core`, `crates/ltn-mcp`, `crates/ltn-rag`, `crates/ltn-daemon`) for `.unwrap()` and `.expect()`.
- Verify library crates return typed `thiserror` errors rather than raw `anyhow::Error` or string errors.
- Check for blocking calls (`std::thread::sleep`, synchronous I/O) or `std::sync::MutexGuard` held across `.await` points.

### 3. Architecture & UI Separation
- Inspect `crates/ltn-core/Cargo.toml` to confirm zero dependencies on presentation/transport crates (`rustyline`, `owo-colors`, `ratatui`, `clap`, `axum`).
- Verify `ltn-core` communicates outward via `AgentEvent` and traits (`LlmProvider`, `Tool`, `ApprovalHandler`).

### 4. Cross-Platform Portability (Linux / macOS / Windows)
- Inspect `Cargo.toml` files: `reqwest` must disable default native-tls and enable `rustls-tls`; `rusqlite` must enable `bundled`.
- Scan `crates/` for un-gated Unix shell calls (`"sh"` without `#[cfg(unix)]`) or hardcoded `/` / `~` path string joins instead of `PathBuf` + `dirs`.
- Check Windows `canonicalize` (`\\?\`) handling on path-jail checks and `which` resolution on MCP child spawns.

### 5. Security & Reliability Guardrails
- Confirm every built-in and MCP tool declares an explicit `RiskTier` and routes execution through `PermissionFirewall`.
- Confirm file tools enforce workspace path jailing, shell/network/MCP calls enforce timeouts and UTF-8-safe output truncation, and no API keys/tokens are hardcoded or logged.

### 6. Output Scorecard & Roadmap Sync
- Present a concise pass/fail scorecard table with clickable `file://` links to any finding (`Pass` / `Warn` / `Fail`).
- If requested to sync progress, update `- [ ]` to `- [x]` in `ROADMAP.md` **only** for items verified implemented and passing tests.
