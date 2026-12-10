---
name: tdd-and-testing
description: >-
  Deterministic offline unit and integration testing guide for LTN_Agent.
  Activate when writing tests, building mock LLM or MCP harnesses, testing
  SQLite or filesystem tools, or debugging failing cargo test runs.
---

# TDD & Offline Testing Guide (`LTN_Agent`)

All tests in `LTN_Agent` must be **100% deterministic, offline-capable, and cross-platform** so `cargo test --workspace` passes reliably on `ubuntu-latest`, `macos-latest`, and `windows-latest` without Ollama or internet access.

## 1. Mocking `LlmProvider` & SSE Streaming
- Implement a scripted `MockLlmProvider` (under `#[cfg(test)]` or a test-support module) backed by `Mutex<VecDeque<MockTurn>>`.
- Cover these core cases in unit/integration tests:
  - Plain text streaming split across arbitrary TCP chunk boundaries (including mid-line and multi-event chunks).
  - Multi-chunk streamed `tool_calls` delta assembly keyed by `index`, verifying valid JSON argument reconstruction.
  - Multi-step ReAct loops (`user -> tool_call -> tool_result -> final answer`).
  - Failure & guardrail paths: `ApprovalDecision::Deny` prevents execution, repeated identical errors trigger `AgentEvent::LoopDetected`, `BudgetExceeded` halts before calling LLM, `VerifierFailed` loops back for retry, and HTTP `429`/`5xx` triggers failover.

## 2. Filesystem, Path-Jail & Shell Tool Tests
- Always isolate file tests inside `tempfile::TempDir` — never write test artifacts into the repository root.
- Include explicit **negative security tests**:
  - Attempting `../` traversal or symlink escapes outside `TempDir` must return `Err(LtnError::PolicyDenied(_))` or a path-jail error on both Unix and Windows.
  - `edit_file` handles missing target strings and preserves UTF-8 content cleanly.
- For `run_command`:
  - Use portable commands (`#[cfg(windows)]` vs `#[cfg(unix)]`) for exit-code, stdout/stderr capture, timeout termination, and UTF-8 output truncation tests (including multi-byte Vietnamese/emoji characters at the truncation boundary!).

## 3. SQLite Memory, Checkpoints & FTS5 Tests
- Create temporary SQLite files inside `tempfile::TempDir` (prefer real temp files over `:memory:` when testing `PRAGMA journal_mode = WAL` and restart recovery).
- Test idempotent migrations, session resume, `flight_log` audit recording, `/context prune`, `/rewind` restoring both messages and previous file bytes, and FTS5 + RRF ranking order.

## 4. MCP `stdio` Integration Tests
- Never depend on `npx` or external internet MCP servers in automated tests.
- Spawn a tiny cross-platform mock JSON-RPC 2.0 responder (e.g., an integration-test Rust binary or `std::env::current_exe()` self-invoking helper) to test:
  - Full handshake (`initialize -> notifications/initialized -> tools/list -> tools/call`).
  - Out-of-order responses / concurrent calls via request-ID multiplexing.
  - Malformed JSON lines, child crashes, and request timeouts cleaning up pending map entries.

## 5. Verification Command
```bash
cargo test --workspace -- --nocapture
```
Ensure tests run cleanly in parallel without port collisions (bind ephemeral port `127.0.0.1:0` in HTTP/WebSocket tests) or shared filesystem paths.
