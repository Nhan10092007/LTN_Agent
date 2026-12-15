---
name: mcp-and-lsp
description: >-
  Technical playbook for Model Context Protocol (MCP) and Language Server
  Protocol (LSP) in Rust. Use when guiding or reviewing ltn-mcp, mcps/*,
  JSON-RPC 2.0 stdio or Streamable HTTP clients, McpToolAdapter, SQLite FTS5
  DynamicToolRouter, Reactive 24/7 Triggers, standalone rmcp servers, or LSP
  diagnostics and code navigation.
---

# MCP & LSP Protocol Playbook (`ltn-mcp` & `mcps/*`)

Use this skill when implementing or reviewing MCP Client (`Bài 7`), Dynamic Tool Router (`Bài 14`), LSP Client (`Bài 16`), or standalone Native Rust MCP servers (`Bài 17`).

## 1. MCP `stdio` Lifecycle (JSON-RPC 2.0)
Every `StdioMcpClient` MUST follow the exact handshake order before calling tools:
1. Spawn child process with `stdin(Stdio::piped())`, `stdout(Stdio::piped())`, `stderr(Stdio::piped())` (or inherited to debug logs) and `kill_on_drop(true)`.
2. Send JSON-RPC request **`initialize`** (`id: 1`, `protocolVersion`, `capabilities`, `clientInfo`).
3. Wait for `initialize` response and verify no `error` object is returned.
4. Send JSON-RPC notification **`notifications/initialized`** (no `id` field).
5. Call **`tools/list`** to discover available tools, schemas, and descriptions.
6. Invoke **`tools/call`** with `{ "name": ..., "arguments": ... }` when the agent executes a tool.

## 2. Critical Framing & Hygiene Rules
- **MCP `stdio` vs. LSP Framing (Do Not Confuse Them!):**
  - **MCP `stdio`** uses **newline-delimited JSON** (`{...}\n` — one complete JSON-RPC message per line; no embedded raw newlines inside JSON).
  - **LSP `stdio`** uses **HTTP-style `Content-Length: <bytes>\r\n\r\n<json>`** headers! Always parse headers case-insensitively and read exact byte counts.
- **`stdout` Purity Rule:** For both MCP and LSP servers, `stdout` is strictly reserved for JSON-RPC frames. **All logs and tracing MUST write to `stderr`** (`tracing_subscriber::fmt().with_writer(std::io::stderr)`). Any stray `println!` on `stdout` corrupts the protocol stream!
- **Async Request Multiplexing:** Never assume responses arrive strictly in FIFO order when notifications or concurrent calls happen. Use:
  - `AtomicU64` request ID generator.
  - Background reader task dispatching incoming responses by `id` through `Arc<Mutex<HashMap<u64, oneshot::Sender<JsonRpcResponse>>>>`.
  - Wrap every `oneshot::Receiver` in `tokio::time::timeout(...)` and clean up the pending map entry on timeout so memory never leaks.

## 3. Tool Adapter & Dynamic Tool Router (FTS5)
- **`McpToolAdapter`:** Wrap each remote MCP tool behind `ltn_core::Tool`, namespacing tool names as `<server>__<tool>` (avoiding collisions across servers) and defaulting `RiskTier` to `RequiresApproval` unless overridden in config.
- **Dynamic Tool Router (`Bài 14`):**
  - Index `(server_id, tool_name, description, schema_keywords)` into a SQLite `FTS5` virtual table (`mcp_tools_fts`) when servers connect.
  - Per LLM turn, keep the core/base tool prefix sorted and immutable (preserving KV/Prompt Cache hit rates), and append Top-K (default `8`) matching tools plus `ltn_discover_tools(query)` at the tail (or inject discovered tool schemas lazily) so the LLM can pull additional tools on demand without paying prompt-bloat tax across 20–50 servers.

## 4. Reactive 24/7 Triggers & Native `rmcp` Servers
- Standard MCP is pull-only (`Agent -> App`). For 24/7 operation, pair connectors with a Tier-0 `Trigger` (MCP resource subscription, webhook, or lightweight Rust poller) emitting `DaemonEvent`s at `$0` LLM cost.
- When extracting a built-in Rust integration into an open-source **Native Rust MCP** (`mcps/*` in Bài 17), keep core business logic in a pure library crate and add only a thin `rmcp` (`#[tool_router]`, `#[tool]`, `schemars`) wrapper binary so it works identically in `LTN_Agent`, Claude Code, Cursor, and Antigravity.

## 5. Testing Requirement
- Test `ltn-mcp` offline by spawning a tiny mock MCP script or test binary that speaks JSON-RPC 2.0 over `stdio` and verifying `initialize -> tools/list -> tools/call` plus timeout/crash recovery.
