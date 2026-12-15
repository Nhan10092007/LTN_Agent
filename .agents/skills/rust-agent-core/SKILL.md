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
- `ExecutionBackend`: async command-execution abstraction (`LocalBackend` in Bài 4; extensible to `Worktree`, `Docker`, and `SSH` backends without touching `ltn-core` ReAct logic).
- `ApprovalHandler`: async callback returning `ApprovalDecision { AllowOnce, AllowForSession, Deny(Option<String>) }`.
- `AgentEvent`: enum emitted by `Agent::run_turn` (`Token`, `ToolRequested`, `ToolApproved`, `ToolDenied`, `ToolResult`, `HookTriggered`, `Steered`, `LoopDetected`, `VerifierFailed`, `Done`).
- **Mid-Turn Steering & Queue:** Accept an optional `tokio::sync::mpsc::Receiver<SteeringMessage>` polled between ReAct steps so callers can steer mid-turn or queue follow-up prompts without cancelling active state.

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
- **SQLite + Transparent Markdown Memory:** `rusqlite::Connection` is `!Sync`. Wrap access in a dedicated `MemoryStore` behind `Arc<tokio::sync::Mutex<Connection>>` or offload heavy queries via `tokio::task::spawn_blocking`. Enable `PRAGMA journal_mode = WAL;` and `PRAGMA foreign_keys = ON;`. Index `messages` with FTS5 for **Cross-Session Search**, sync durable memories to human-readable `SOUL.md` / `USER.md` / `MEMORY.md` / `memory/YYYY-MM-DD.md`, and enforce **Write-Time Provenance** to prevent memory poisoning from untrusted inputs.
- **Per-Tool-Call Checkpoints for `/rewind <step>`:** Before any `write_file` / `edit_file` mutates disk, record the file's previous bytes (or `None` if newly created) linked to the current `checkpoint_id` in SQLite so `/rewind` restores both conversation rows and file contents cleanly.
- **Standards-Compliant Skills & Recipes:** Load skills following the `agentskills.io` `SKILL.md` format and support GitOps-friendly **YAML Recipes & Subrecipes** (`prompt + MCPs + env + params`).
- **Context Surgery (`/context`):** Estimate token counts per block (system prompt, `LTN.md`, tool schemas, each message/tool output) and support `/context prune <msg_id>` to replace bulky tool outputs with a short placeholder without wiping the session.
- **Planning Mode (`/plan`):** Restrict `ToolRegistry` to `RiskTier::ReadOnly` (plus writing the plan artifact only if explicitly permitted), enforce generating `plan.md`, and wait for explicit user approval before restoring write/shell tools.
- **Deterministic Testing:** Always test `Agent::run_turn` with a scripted `MockLlmProvider` queue verifying multi-step tool loops, `Deny` blocking, loop detection, and verifier retries.

## 5. Claude-Code-Grade Harness & Tool Craftsmanship
Apply these high-leverage engineering details across Bài 3–6 so the agent feels fast, sharp, and reliable even on local Ollama models:
- **Precision File & Search Tools:**
  - `read_file` MUST prefix 1-based line numbers (`1: ...`) and support `(start_line, end_line)` ranges to prevent dumping huge files into context.
  - `edit_file` uses exact `(old_str, new_str)` replacement with **uniqueness validation** (reject ambiguous multi-match edits and instruct the LLM to include more surrounding context) and enforces a **Read-Before-Edit** check on files modified during the session.
  - Provide dedicated `grep_search` and `glob_files` tools built on the `ignore` crate (`ripgrep` core) so `.gitignore`, `target/`, and `node_modules/` are skipped automatically instead of relying on noisy shell `find`/`grep`.
- **Prefix KV Cache Stability:** Keep the prompt prefix byte-identical across turns (System Prompt + `LTN.md` + `ToolDefinition` list **sorted deterministically by name** — never iterate an unsorted `HashMap`!). Inject dynamic per-turn state (timestamps, Pinned Constraints, fresh git status) at the **tail** of the conversation so Ollama KV cache and cloud prompt caches stay hot.
- **Head + Tail Output Truncation & Actionable Errors:** Truncate long tool/shell outputs by keeping the first ~40 lines and last ~80 lines (hiding the middle and saving full output to a temp log path under `.ltn/tmp/`). Return actionable error messages telling the LLM what failed and how to recover.
- **Parallel Read-Only Tool Execution:** When the LLM requests multiple `RiskTier::ReadOnly` tools in one turn, run them concurrently (`futures::future::join_all`) while executing write/shell tools sequentially through `PermissionFirewall`.
- **Local Model Resilience (Ollama 7B–32B):** Keep tool JSON schemas flat and minimal, add lightweight JSON repair / validation feedback on malformed tool-call arguments, and trigger Auto-Compact early (70–75% of model context window).
- **Terminal Micro-UX (`ltn-cli`):** Render colored unified diffs (via `similar` + `owo-colors`) directly above `edit_file` `[y/N/a]` approval prompts, and handle `Ctrl+C` (`tokio::signal::ctrl_c`) by cancelling only the active turn/tool call without exiting the REPL.
- **Eval-Driven Iteration (`ltn-eval`):** Validate prompt, tool-schema, and truncation changes against a repeatable headless scenario suite (tracking pass rate, steps, and tokens) rather than tuning by intuition.
