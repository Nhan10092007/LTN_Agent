---
name: scalability-and-arch
description: >-
  Scalability and systems architecture guide for LTN_Agent across codebase
  extensibility (Ports & Adapters), local Rust/tokio/SQLite performance, and
  Open-Core Cloud horizontal scaling. Activate when designing core traits,
  storage abstractions, concurrency limits, MCP/Bot lifecycles, SQLite tuning,
  or cloud microservices.
---

# Scalability & Systems Architecture (`LTN_Agent`)

Keep `LTN_Agent` effortless to evolve from a single-user `<25MB RAM` local binary to a 100k-user Open-Core platform **without premature infrastructure bloat**.

## 1. Codebase & Feature Scale (Modular Monolith + Ports & Adapters)
- **Local Edge = Modular Monolith:** Split responsibilities cleanly across Cargo workspace crates (`ltn-core`, `ltn-rag`, `ltn-mcp`, `ltn-daemon`, `ltn-computer`, `ltn-studio`, `ltn-web`) while compiling into one lightweight binary. Isolate external processes only for **MCP servers** and **external CLI workers** (crash isolation & zero-recompile extensibility).
- **Abstract Volatile Boundaries Behind `Send + Sync` Traits:**
  - `LlmProvider` — swap/failover across Ollama, OpenAI-compat, Anthropic, Gemini without touching ReAct logic.
  - `MemoryStore` & `RagStore` — default to embedded **SQLite** locally; allow enterprise adapters (**PostgreSQL + pgvector / Qdrant**) later without changing agent logic.
  - `Tool`, `ExecutionBackend` (`Local`/`Worktree`/`Docker`/`SSH`), `ApprovalHandler`, `ChatChannel`, `BotAdapter` / `AgentWorker` (`Native`, `ExternalCli`/`ACP`, `A2A`, `RemoteMcp`, `Webhook`, `SurfaceBridge` with `TrustLevel`), `TtsProvider` — plug in new backends, channels (Telegram, Discord, WhatsApp, Zalo), or external bots/workers (`claude -p`, `codex`, OpenClaw, Grok Bot/Claude Duet bridges) as standalone adapter modules.
- **Data-Driven Extensibility (Zero Recompile):** Define Bots (`.ltn/bots/*.toml`), `agentskills.io` Skills (`SKILL.md`), YAML Recipes & Subrecipes, MCP servers (`ltn.toml`), Domain Packs, and Evals (`evals/*.toml`) declaratively so scaling to 100+ bots/skills requires zero Rust edits.

## 2. Local Runtime & Performance Scale (`tokio` & SQLite)
- **Lazy-Start & Idle-Shutdown Lifecycle:**
  - Idle Bot profiles consume `0MB` RAM until triggered.
  - Spawn external `stdio` MCP servers **lazily on first tool call** (after indexing metadata) and shut down idle child processes after a configurable TTL (e.g., 10 min) to keep memory footprint `<25MB`.
- **Backpressure & Bounded Concurrency:**
  - Prefer **bounded channels** (`tokio::sync::mpsc::channel(256)`) over `unbounded_channel` to prevent memory runaway under heavy log/SSE bursts.
  - Gate concurrent LLM, embedding, and Swarm worker calls behind a shared `tokio::sync::Semaphore` so local Ollama VRAM is not exhausted and cloud providers do not trip `HTTP 429`.
  - Enforce `BudgetGovernor` atomically across parent + all subagents/external workers.
- **SQLite High-Throughput Tuning:**
  - Enable `PRAGMA journal_mode = WAL;`, `PRAGMA synchronous = NORMAL;`, `PRAGMA busy_timeout = 5000;`, and `PRAGMA foreign_keys = ON;`.
  - Serialize writes through a single writer task/mutex while allowing concurrent readers; offload heavy FTS5/vector/chunk indexing via `tokio::task::spawn_blocking`.

## 3. Open-Core Cloud Scale (Chặng 5–6 Microservices)
Apply distributed infrastructure **only** in the paid Cloud Control Plane — never require it for local open-source users:
- **Split by Workload Profile:**
  - `relay-service` (stateful Rust E2EE WebSockets), `oauth-proxy-service` & `auth-billing-service` (stateless horizontal replicas), `push-gateway-service`, and `standby-orchestrator`.
- **Peak-Load Smoothing:** Decouple scheduled bursts (e.g., 7:00 AM Morning Brief spikes) with a durable queue (**NATS JetStream** or **Redis Streams**) plus randomized cron jitter and per-tenant rate limits.
- **Scale-to-Zero Cloud Standby:** Leverage the `<25MB RAM` / `<50ms` startup Rust binary on **Firecracker microVMs / Fly.io Machines** — sleep idle user daemons to `$0` compute and wake on incoming webhook/mobile events in `<300ms`.
