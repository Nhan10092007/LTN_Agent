---
name: daemon-and-devops
description: >-
  Guide for ltn-daemon 24/7 operations and production DevOps. Use when guiding
  or reviewing Tier-0 watchers, Proactive Heartbeat, Durable Execution (SQLite
  WAL), Crystallize and Self-Healing workflows, Git Worktree .worktreeinclude
  sandboxes, 3-OS GitHub Actions CI/CD, multi-stage Docker builds, cargo-dist
  releases, or tracing observability.
---

# 24/7 Daemon & Production DevOps Playbook

Use this skill for Chặng 1 CI (`Bài 1`), Chặng 3 Daemon/Docker (`Bài 10–13`), Chặng 4 Crystallize/Sandbox (`Bài 14–15`), and Chặng 5 Release (`Bài 17`).

## 1. 24/7 Orca-Style Multi-Bot Fleet, External Bot Bridges & Durable Execution (SQLite WAL)
- **Tier-0 `$0-Token` First:** Cron timers, filesystem watchers (`notify`), and HTTP/RSS diff pollers MUST run natively in Rust on `tokio::select!` without calling any LLM until a trigger condition actually matches.
- **24/7 Multi-Bot Fleet (`BotFleetSupervisor`):** Treat the 24/7 daemon as an Orca-style control plane managing N independent bots (`Idle = 0MB RAM`, spawned on demand behind a `Semaphore`) — each with isolated `memory_namespace`, workspace/worktree, `PolicyConfig`, and `BudgetGovernor`. Bots run independently 24/7 and only escalate to a short-lived `/swarm` DAG when tackling complex multi-part tasks.
- **Heterogeneous External Bot Bridges & Zero-Trust Guard:** Support unifying external open-source and cloud bots (`A2A`, `Remote MCP`, `Webhook`, `ExternalCli`/`ACP`, and `SurfaceBridge` via Email/Slack/Discord/Notion for closed cloud bots like Grok Bot / Claude Duet) behind `trait BotAdapter: Send + Sync`. Tag all external outputs with `TrustLevel::ExternalAgent` so they NEVER auto-execute `RequiresApproval` tools and MUST pass `PermissionFirewall` + Bidirectional Acceptance Gate to prevent Cross-Agent Prompt Injection.
- **Durable Step State Machine (Mini-Temporal in SQLite):**
  - Persist workflow runs and each step's `(run_id, step_idx, status, input_json, output_json, updated_at)` in SQLite with `PRAGMA journal_mode = WAL;`.
  - Valid step states: `pending -> running -> completed | failed | waiting_approval`.
  - On daemon restart (power loss, laptop sleep, network drop), scan for `running` / `pending` runs and resume from the first non-`completed` step instead of replaying finished steps.
- **Proactive Heartbeat & "Dreaming" Memory Consolidation:** Schedule a periodic low-cost scan (Tier-1 local/fast model) across connected sources to surface conflicts, missed follow-ups, or anomalies into `brief_items` (respecting Quiet Hours in the Notification Hub), and run idle background consolidation ("dreaming") to deduplicate `memory/YYYY-MM-DD.md` into `MEMORY.md` while validating write-time provenance.

## 2. Crystallize, Self-Healing & Git Worktree Sandbox
- **Crystallize (`/crystallize`):** Convert a proven interactive sequence into a versioned deterministic workflow artifact under `.ltn/workflows/` executed at `$0` token cost.
- **Self-Healing Fallback:** On non-zero exit or schema mismatch, capture bounded error logs, wake Tier-2 LLM with the workflow + error, validate the patch with a dry-run/test, and record the heal event in `flight_log` (cap auto-heal retries via Circuit Breaker!).
- **Git Worktree Isolation:**
  - Background code tasks run in a dedicated branch/worktree (`git worktree add`) so the user's main working tree is never dirtied overnight.
  - Parse `.worktreeinclude` (gitignore-style patterns) to copy essential untracked local files (e.g., `.env.local`) into new worktrees automatically.

## 3. Cross-Platform CI/CD & Supply Chain Security
- **3-OS CI Matrix (`.github/workflows/ci.yml`):**
  - Matrix: `[ubuntu-latest, macos-latest, windows-latest]`.
  - Use Rust toolchain caching (`Swatinem/rust-cache@v2`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
- **Release Pipeline (`.github/workflows/release.yml`):**
  - Trigger on version tags (`v*.*.*`), run `cargo-audit` / `cargo-deny`, and build optimized (`lto = true`, `strip = true`) binaries for Linux (`x86_64`/`aarch64`), macOS (`x86_64`/`arm64`), and Windows (`x86_64`) via `cargo-dist`, publishing SHA256 checksums and Cosign signatures.

## 4. Ultra-Light Docker (`<30MB`) & Observability
- **Multi-stage `Dockerfile`:**
  - Builder stage: compile release binary with `rustls-tls` + `bundled` SQLite (static `musl` target when targeting `scratch`/`distroless`).
  - Runtime stage: `gcr.io/distroless/cc-debian12` or `scratch` with non-root user and CA certs; verify final image size stays `<30MB`.
- **Structured Observability (`tracing`):**
  - Support `--log-format json` via `tracing-subscriber` (`env-filter` + `json` feature).
  - Emit structured spans with `session_id`, `agent_id`, `provider`, `model`, `latency_ms`, `tokens_in`, `tokens_out`, and `tool_name` (never log secret values!) so Prometheus/OpenTelemetry exporters plug in cleanly later.
