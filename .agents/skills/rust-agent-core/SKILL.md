---
name: rust-agent-core
description: >-
  Reference architecture and review guide for ltn-core and ltn-cli. Use when
  designing or reviewing the OpenAI-compatible Ollama SSE streaming client,
  Tool trait, ReAct loop, AgentEvent observer bus, glob PermissionFirewall,
  Lifecycle Hooks, Circuit Breaker, Proof-of-Work Verifier Gate, SQLite
  sessions/checkpoints, /plan, /compact, /context, or /rewind.
---

# Rust Agent Core Architecture (`ltn-core` & `ltn-cli`)

Reference playbook for Chặng 1 (Bài 2–6). Always preserve strict separation: **`ltn-core` knows nothing about terminal/web/Telegram UIs**.

## 1. Core Trait Boundaries
Keep all external boundaries behind `Send + Sync` async traits so `ltn-core` works identically in CLI, Daemon, Web UI, and offline unit tests:
- `LlmProvider`: accepts `&[Message]`, `&[ToolDefinition]`, and an `mpsc::Sender<StreamEvent>` (or returns a stream), returning the final assembled `LlmResponse` (text + `Vec<ToolCall>` + token usage).
- `Tool`: exposes `name()`, `description()`, `parameters_schema() -> serde_json::Value`, `risk_tier() -> RiskTier`, and `execute(args: serde_json::Value, ctx: &ToolContext) -> Result<ToolOutput, LtnError>`.
- `ApprovalHandler`: async callback returning `ApprovalDecision { AllowOnce, AllowForSession, Deny(Option<String>) }`.
- `AgentEvent`: enum emitted by `Agent::run_turn` (`Token`, `ToolRequested`, `ToolApproved`, `ToolDenied`, `ToolResult`, `HookTriggered`, `LoopDetected`, `VerifierFailed`, `Done`).

## 2. Ollama / OpenAI-Compatible SSE Streaming Pitfalls
When guiding or reviewing `crates/ltn-core/src/llm/openai_compat.rs`:
- **Partial TCP chunks:** A single `reqwest` bytes chunk may split mid-SSE line or contain multiple `data: ...` lines. Always accumulate into a line buffer and split on `\n` (stripping trailing `\r`).
- **Stream termination:** Stop cleanly on `data: [DONE]` and ignore blank lines or SSE comment lines starting with `:`.
- **Streamed `tool_calls` assembly:** OpenAI-compatible streams emit `delta.tool_calls` incrementally keyed by `index: usize` (the first chunk carries `id` and `function.name`, subsequent chunks append slices of `function.arguments` JSON string). Merge into a `BTreeMap<usize, PartialToolCall>` before parsing arguments after stream completion.
- **Offline unit tests:** Require tests parsing raw JSON/SSE fixtures (both plain text and multi-chunk `tool_calls`) so CI passes without Ollama running.

## 3. Guardrails, Hooks, Circuit Breaker & Verifier Gate
- **Granular Glob Firewall:** Evaluate rules in deterministic priority: `deny` > `ask` > `allow` > `RiskTier` default. Format match targets consistently, e.g. `Shell(<cmd>)`, `Read(<path>)`, `Write(<path>)`, `Mcp(<server>:<tool>)`.
- **Hard Invariants (Anti-Rule-Amnesia):** Keep `pinned_constraints: Vec<String>` in session state and inject them dynamically at the tail of the prompt context (never rely solely on turn-0 system prompt).
- **Lifecycle Hooks (`PreToolUse`, `PostToolUse`, `Stop`, `SessionStart`):** Pass structured JSON metadata on `stdin`; treat non-zero blocking exit code (e.g., exit code `2`) as a deterministic rejection/veto with `stderr` fed back to the agent.
- **Circuit Breaker (Loop Detector):** Hash `(tool_name, canonicalized_args_json, normalized_error_signature)`. If the same failure hash occurs `>= 2` consecutive or `>= 3` total times in a turn, emit `AgentEvent::LoopDetected` and inject a directive forcing strategy change or escalation.
- **Budget Governor:** Track cumulative `steps`, `tokens_in + tokens_out`, and estimated `cost_usd` inside an `Arc` / shared atomic struct (later shared across subagents) and return `LtnError::BudgetExceeded` before starting an over-budget LLM call.
- **Proof-of-Work Verifier Gate:** Before returning `Done`, run configured verifier command(s) or file/schema assertions; on failure, append failure output as a feedback turn and continue loop (subject to `max_steps`).

## 4. SQLite Memory, `/context`, `/compact`, `/rewind` & `/plan`
- **SQLite + Tokio:** `rusqlite::Connection` is `!Sync`. Wrap access in a dedicated `MemoryStore` behind `Arc<tokio::sync::Mutex<Connection>>` or offload heavy queries via `tokio::task::spawn_blocking`. Enable `PRAGMA journal_mode = WAL;` and `PRAGMA foreign_keys = ON;`.
- **Checkpoints for `/rewind <step>`:** Before any `write_file` / `edit_file` mutates disk, record the file's previous bytes (or `None` if newly created) linked to the current `checkpoint_id` in SQLite so `/rewind` restores both conversation rows and file contents cleanly.
- **Context Surgery (`/context`):** Estimate token counts per block (system prompt, `LTN.md`, tool schemas, each message/tool output) and support `/context prune <msg_id>` to replace bulky tool outputs with a short placeholder without wiping the session.
- **Planning Mode (`/plan`):** Restrict `ToolRegistry` to `RiskTier::ReadOnly` (plus writing the plan artifact only if explicitly permitted), enforce generating `plan.md`, and wait for explicit user approval before restoring write/shell tools.
- **Deterministic Testing:** Always test `Agent::run_turn` with a scripted `MockLlmProvider` queue verifying multi-step tool loops, `Deny` blocking, loop detection, and verifier retries.
