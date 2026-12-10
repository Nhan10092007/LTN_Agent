---
name: feature-planner
description: >-
  Technical planning and architecture breakdown workflow for LTN_Agent. Activate
  when planning a milestone from ROADMAP.md, designing a new crate or module,
  or scoping complex multi-file feature changes before coding.
---

# Feature Planner (`LTN_Agent`)

Use this skill before implementing a new milestone, crate, or non-trivial architectural change so every implementation starts from a crisp, verified Rust design.

## Planning Workflow

### 1. Ground Against `ROADMAP.md` & Existing Code
- Read only the relevant milestone/lesson section in `ROADMAP.md` (do not dump the entire file unnecessarily).
- Inspect existing `Cargo.toml` manifests and public module interfaces in `crates/` so new types align with actual names, errors, and traits already in the repo.

### 2. Enforce Crate & Layer Boundaries
- Keep `ltn-core` strictly **UI-agnostic**: never introduce `rustyline`, `owo-colors`, `ratatui`, `clap`, or `axum` into `ltn-core`.
- Place transport/presentation code in dedicated crates (`ltn-cli`, `ltn-daemon`, `ltn-web`, `ltn-mcp`, `ltn-rag`, `mcps/*`).
- Check whether new functionality belongs as a **built-in `Tool`** (core local primitives), an **external MCP client integration**, or an optional **`rmcp` standalone server**.

### 3. Specify Exact Rust Interfaces First
Every technical plan must explicitly list:
- **Files to create or modify** (grouped by crate, dependencies first).
- **Public types & async traits:** exact `struct` / `enum` definitions, `Send + Sync` bounds, `AgentEvent` variants, and `thiserror` error variants.
- **Config & schema deltas:** new fields in `AppConfig` / `ltn.example.toml` (always preserving sensible `Default` values) and any SQLite migration tables/indexes.
- **Dependency additions:** declare shared versions in root `[workspace.dependencies]` and inherit via `.workspace = true`.

### 4. Cross-Platform & Security Design Review
Before finalizing any plan, verify:
- **Portability (Linux / macOS / Windows):** pure-Rust `rustls-tls` & `rusqlite` `bundled`, `PathBuf` + `dirs`, `#[cfg(windows)]` / `#[cfg(unix)]` isolation, and Windows `\\?\` / `.cmd` edge cases.
- **Security:** explicit `RiskTier` (`ReadOnly`, `ReversibleWrite`, `RequiresApproval`) for every tool, workspace path jailing on file operations, subprocess/HTTP timeouts, output truncation, and zero secret logging.

### 5. Incremental Task & Verification Plan
- Break implementation into small, compiling steps that pass `cargo check` along the way.
- Define exact offline verification commands (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`) and list required offline unit/integration test cases (`MockLlmProvider`, `tempfile::TempDir`, mock `stdio` MCP).
