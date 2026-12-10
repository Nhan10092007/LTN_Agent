---
name: rust-coder
description: >-
  Production Rust (Edition 2024) implementation, refactoring, and debugging
  playbook for LTN_Agent. Activate whenever writing, scaffolding, modifying, or
  fixing Rust code in Cargo.toml, crates/*, or mcps/*.
---

# Rust Coder (`LTN_Agent`)

Production coding standards for implementing, refactoring, and debugging Rust across the `LTN_Agent` workspace.

## 1. Cargo Workspace & Dependencies
- Target **Rust Edition 2024** (`resolver = "2"`).
- Centralize all shared crate versions in root `[workspace.dependencies]`; member crates inherit with `.workspace = true`.
- Enforce zero native OS C-library deps:
  - `reqwest = { version = "0.12", default-features = false, features = ["json", "stream", "rustls-tls"] }`
  - `rusqlite = { version = "0.32", features = ["bundled"] }`
- Keep `ltn-core` free of UI/CLI/HTTP-server crates (`rustyline`, `owo-colors`, `ratatui`, `clap`, `axum`).

## 2. Idiomatic Ownership & API Design
- Accept borrowed views (`&str`, `&Path`, `&[Message]`) when ownership is unnecessary; avoid gratuitous `.clone()` inside hot loops or message pipelines.
- Use `Arc<dyn Trait>` (with `Send + Sync`) for shared runtime components (`LlmProvider`, `Tool`, `ApprovalHandler`, `BudgetGovernor`).
- Favor small, composable modules with clear visibility (`pub` only for intentional cross-crate APIs, `pub(crate)` for internal sharing).

## 3. Error Handling Discipline
- **Library crates** (`ltn-core`, `ltn-mcp`, `ltn-rag`, `ltn-daemon`): define structured errors with `thiserror::Error`; propagate cleanly with `?` and contextual variants.
- **Binary crate** (`ltn-cli`): use `anyhow::Result` and `.with_context(|| ...)` for actionable user-facing error chains.
- **No `.unwrap()` or `.expect()` in production library code.** Permitted only in `#[cfg(test)]` or statically provable invariants with an explicit inline justification comment.

## 4. Async (`tokio`) & Systems Safety
- **Never hold a `std::sync::MutexGuard` across an `.await` point.** Scope synchronous locks tightly or use `tokio::sync::Mutex` / channels.
- Offload heavy synchronous SQLite or filesystem work via `tokio::task::spawn_blocking` (or a dedicated serialized store) so async executor threads never stall.
- Wrap all external network calls, subprocesses, and MCP RPCs in `tokio::time::timeout(...)`; set `.kill_on_drop(true)` on child processes.
- Never slice a Rust `&str` at an arbitrary byte index — always truncate on valid UTF-8 character boundaries.

## 5. Mandatory Post-Edit Gate
After every coding or refactoring change, run and resolve all issues from:
```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
Never leave compiler warnings, dead code, or skipped tests behind.
