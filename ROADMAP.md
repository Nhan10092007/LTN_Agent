# LTN_Agent — Lộ Trình Chi Tiết Tự Học & Xây Dựng Bằng Rust

> Tài liệu lộ trình tổng thể cho dự án **LTN_Agent (`ltn`)** — một **AI Agent đa nền tảng (Linux / macOS / Windows)** viết bằng **Rust**, kết hợp sức mạnh **Interactive Coding/Computer Agent (kiểu Claude Code)**, **24/7 Proactive Autonomous Agent (kiểu Grok Bot / Claude Duet)**, **Hybrid & Agentic RAG**, **Multi-Agent Swarm**, **Slash Commands / Modes (`/plan`, `/compact`, `/swarm`, `/schedule`, `/learn`)**, hệ sinh thái **MCP** và quy trình **DevOps chuẩn Production**.

---

## 1. Tầm Nhìn, Định Vị & 3 Mục Tiêu Dự Án

### Sự khác biệt cốt lõi (USP)
Thay vì làm một chatbot hay wrapper Python/Node thông thường, `LTN_Agent` đánh thẳng vào khoảng trống giữa hai làn sóng AI Agent hiện nay:

| Đặc điểm | Coding Agents *(Claude Code, Codex)* | 24/7 Cloud Agents *(Grok Bot, Duet)* | **LTN_Agent (Rust)** |
| :--- | :--- | :--- | :--- |
| Chế độ làm việc | Chỉ chạy khi mở terminal | Chạy ngầm 24/7 trên Cloud VM | **Cả hai:** Chuyển mượt `Interactive ↔ 24/7 Daemon` (`attach/detach`) |
| Nơi chạy & Dữ liệu | Local trên máy user | Nhốt trên Cloud VM của hãng | **Local-First (1 binary ~25MB RAM)**, riêng tư tuyệt đối, chạy tốt với **AI Local (Ollama)** |
| Kiến thức & Phối hợp | Đọc file cục bộ, chủ yếu đơn luồng | Trí nhớ khép kín trên cloud | **Local Hybrid + Agentic RAG (FTS5 + Vector)** & **Multi-Agent Subagents / Swarm** |
| Chi phí 24/7 | Tính theo phiên gõ tay | Đốt token LLM liên tục 24/7 | **Tiered Brain + Crystallize:** Đóng băng việc lặp thành script **$0 token**, tự chữa lành (**Self-Healing**) khi lỗi |
| Trải nghiệm & Mở rộng | Slash commands + MCP | Connector đóng / Browser chậm | **Modes & Skills (`/plan`, `/compact`, `/research`, `/swarm`, `/learn`) + Smart MCP Hub** |

### 6 Nỗi Đau Chí Mạng Của AI Agent Hiện Tại Mà `LTN_Agent` Giải Quyết Triệt Để

| Nỗi đau của Agent hiện nay | Giải pháp Native trong `LTN_Agent` (Rust) | Nằm ở bài |
| :--- | :--- | :--- |
| **Rule Amnesia / Context Rot** *(quên luật sau 4–5 lượt chat)* | **Hard Invariants Engine:** Chặn cứng bằng rule deterministic ở Rust Runtime + tự ghim Pinned Constraints mỗi lượt | Bài 5 |
| **Runaway Loops & Cháy tiền** *(lặp lỗi vô hạn, đốt sạch hạn mức)* | **Circuit Breaker & Budget Governor:** Hash `(tool, args, error)` ngắt lặp tự động + trần token/chi phí cứng từng task | Bài 5 |
| **Hallucinated "Done"** *(báo xong khi code/output chưa chạy được)* | **Proof-of-Work Verifier Gate:** Bắt buộc vượt qua kiểm chứng (build/test/file/schema) mới được phép kết thúc | Bài 5 |
| **Hộp đen ngữ cảnh & Không undo được** *(phải `/clear` mất hết)* | **Context Surgery (`/context`), `/compact` & `/rewind`:** Soi % token, tỉa chọn lọc log rác, nén ngữ cảnh & tua ngược phiên/file | Bài 6 |
| **Gãy ngang việc dài** *(rớt mạng/tắt máy mất sạch tiến độ)* | **Durable Execution (SQLite WAL):** Lưu checkpoint từng bước, bật lại chạy nối tiếp đúng bước đang dở | Bài 10 |
| **Vendor Lock-in & Rate Limit 429** *(1 hãng sập là đứng hình)* | **Multi-Provider Auto-Failover:** Tự chuyển mượt giữa `Ollama ↔ Gemini ↔ Claude ↔ OpenAI` giữa phiên không mất ngữ cảnh | Bài 14 |

### Hệ thống Slash Commands, Power UX & Agent Modes (Mở rộng bằng Markdown Skills)
* **UX tốc độ cao kiểu Claude Code:** `@path/to/file` (chèn file nhanh kèm Tab autocomplete), `!command` (chạy shell trực tiếp tốn $0 token & nạp output vào context), `ltn -p "..." --output json` (Headless/Pipe mode cho CI/CD & bash scripts), `LTN.md`/`AGENTS.md` (tự nạp bộ nhớ dự án), Auto Memory (`remember:` & `/memory`), `/effort low|medium|high`, và Status Line (`/cost`).
* `/plan` — **Planning Mode:** Khóa mọi tool ghi/sửa (Read-Only), bắt buộc nghiên cứu & lập file kế hoạch chi tiết trước khi cho phép thực thi.
* `/compact` — **Smart Compaction:** Nén lịch sử dài thành bản tóm tắt giàu ngữ cảnh (giữ nguyên quyết định, file đang làm & Pinned Rules) để giải phóng 70–80% token.
* `/context` & `/rewind` — Soi cấu trúc token đang nạp, tỉa chọn lọc log cũ, hoặc tua ngược hội thoại + file về checkpoint trước.
* `/research` — **Agentic RAG Mode:** Kết hợp tìm kiếm tài liệu/codebase local (Hybrid RAG) + web, tự đánh giá độ liên quan và trả lời kèm trích dẫn.
* `/swarm` *(hoặc `/team`)* — **Multi-Agent Mode:** Chia việc cho đội Subagents chuyên biệt (`researcher`, `builder`, `reviewer`) trao đổi công khai trên Shared Thread và cho phép bạn `@mention` chen ngang chỉ đạo.
* `/schedule` & `ltn record` — Biến câu lệnh tự nhiên thành lịch chạy nền 24/7 trên Daemon hoặc quay thao tác mẫu trên trình duyệt ("Show a Bot").
* `/skill` & `/learn` — Nạp kỹ năng tùy biến từ `.ltn/skills/<ten>/SKILL.md` và tự đúc kết bài học sau khi sửa lỗi thành Skill dùng lại về sau.

### Đáp ứng trọn vẹn 3 mục tiêu
1. **Portfolio Systems + AI Engineering "khét":** Phô diễn thực lực Rust (`tokio`, trait objects, SQLite FTS5 + Vector, IPC, JSON-RPC MCP, Multi-Agent concurrency, sandboxing, embedded web server) + DevOps đa nền tảng (CI matrix 3 OS, Docker ~20MB, Observability, Release Automation).
2. **Open-Source dễ kéo cộng đồng:** Cài 1 binary duy nhất trên Linux/macOS/Windows, dùng miễn phí với Ollama local; tách các kết nối app tự viết thành **Standalone Rust MCPs** để người dùng Claude Code / Cursor tải về dùng (phễu tăng trưởng tự nhiên).
3. **Kiếm tiền bền vững (Mô hình Open-Core):**
   * **Core Open-Source (MIT / Apache-2.0):** Chạy local miễn phí trọn đời (BYOK + Ollama).
   * **Tầng trả phí (Pro / Cloud / Team):** **1-Click OAuth & Managed Webhook Relay**, **Always-On Cloud Standby** (binary Rust ~25MB RAM → chi phí server siêu rẻ, biên lợi nhuận cao), và **Team Edition** (Shared Daemon, RBAC, Audit Log).

---

## 2. Nguyên Tắc Thiết Kế Xuyên Suốt

### 2.1. Cross-Platform First (Linux / macOS / Windows)
* **Không phụ thuộc thư viện C của hệ điều hành:** Dùng `reqwest` với `rustls-tls` (không cần OpenSSL) và `rusqlite` với `bundled` (không cần `libsqlite3-dev`).
* **Đường dẫn & thư mục chuẩn OS:** Luôn dùng `std::path::PathBuf` + crate `dirs` (`~/.config/ltn` trên Linux, `~/Library/Application Support/ltn` trên macOS, `%APPDATA%\ltn` trên Windows).
* **Tách logic đặc thù OS bằng `#[cfg(...)]`:**
  * Shell: `#[cfg(windows)]` (`cmd /C` hoặc `powershell`) vs `#[cfg(unix)]` (`sh -c`).
  * Service nền: `systemd` (Linux) / `launchd` (macOS) / Windows Service (`service-manager`).
  * IPC `attach/detach`: Dùng **Localhost WebSocket + auth token** (chạy đồng nhất trên 3 OS và dùng chung luôn với Web UI) hoặc crate `interprocess` (Unix Socket / Named Pipes).

### 2.2. Phân định Built-in Tool vs. External MCP vs. Native Rust MCP
* **Built-in Tool (`trait Tool` trong Rust):** Dùng cho các công cụ cốt lõi của riêng Agent (`read_file`, `write_file`, `edit_file`, `list_files`, `run_command`, `search_knowledge`, `spawn_subagent`) → nhanh, gọn, ít tầng trung gian.
* **External MCP (qua MCP Client chuẩn `stdio` / `HTTP`):** Cắm ngay hàng nghìn kết nối app có sẵn (GitHub, Notion, Linear, Slack, Postgres...) mà **không cần `cargo build` lại** binary Rust.
* **Native Rust MCP (Chặng 5):** Khi tự viết kết nối app độc đáo (Telegram, Browser CDP, Zalo, Shopee...) và muốn **share Open-Source cho người dùng Claude Code / Cursor**, bọc thêm 1 lớp vỏ `rmcp` (~20 dòng) quanh logic Rust có sẵn.

---

## 3. Kiến Trúc Tổng Thể & Cấu Trúc Thư Mục Mục Tiêu

```mermaid
flowchart TD
    subgraph Surfaces["Giao diện & Kênh Điều Khiển"]
        CLI["CLI REPL (rustyline + /plan, /compact, /swarm, /research)"]
        WEB["Embedded Web UI (axum + rust-embed)"]
        TG["Telegram / Discord & OS Desktop Notifications"]
        DESK["Desktop App (v2.0 - Tauri 2.0: Tray, Hotkey, Cowork Split-Screen)"]
        MOB["Mobile Companion App (v2.0 - Tauri Mobile / E2EE Relay)"]
    end

    subgraph Core["LTN Core Binary (Rust - Cross-Platform)"]
        CORE["ltn-core: ReAct, Modes/Skills, Invariants, Circuit Breaker, Verifier"]
        MULTI["Multi-Agent Pool: Subagents (research/builder/reviewer) & Swarm Bus"]
        RAG["ltn-rag: Hybrid Search (FTS5 + Vector + RRF) & Agentic RAG"]
        MEM["SQLite + WAL: Sessions, Checkpoints (/rewind), Flight Recorder"]
        DAEMON["ltn-daemon: 24/7 Cron/Watchers, Durable WAL, IPC, Crystallize"]
        SAND["Shadow Sandbox: Git Worktree + Path Jail + OS Sandbox"]
    end

    subgraph MCP["MCP Ecosystem"]
        CLIENT["ltn-mcp: JSON-RPC Client (stdio/HTTP) + Dynamic Tool Router"]
        EXT["External MCPs (GitHub, Notion, Slack...)"]
        NAT["Standalone Native Rust MCPs (Browser CDP, Telegram, Local Apps...)"]
    end

    CLI <--> CORE
    WEB <--> DAEMON
    TG <--> DAEMON
    DESK <--> DAEMON
    MOB -. "E2EE WebSocket / Push" .-> DAEMON
    DAEMON <--> CORE
    CORE <--> MULTI
    CORE <--> RAG
    CORE <--> MEM
    CORE <--> SAND
    CORE <--> CLIENT
    MULTI <--> RAG
    MULTI <--> CLIENT
    CLIENT --> EXT
    CLIENT --> NAT
```

### Cấu trúc Cargo Workspace phát triển dần theo từng chặng
```text
LTN_Agent/
├── .github/workflows/
│   ├── ci.yml                 # (Chặng 1) Matrix CI: Linux + macOS + Windows (fmt, clippy, test)
│   └── release.yml            # (Chặng 5) Auto-release binary đa OS (cargo-dist + cargo-audit)
├── Cargo.toml                 # Workspace manifest (edition = "2024")
├── Dockerfile                 # (Chặng 3) Multi-stage static image (~20MB)
├── docker-compose.yml         # (Chặng 3) Chạy nhanh ltn daemon + Ollama
├── ltn.example.toml           # Mẫu cấu hình
├── crates/
│   ├── ltn-core/              # (Bài 1-6, 9) Brain: Config, LLM, Tools, Policy, ReAct, Modes/Skills, Multi-Agent
│   ├── ltn-cli/               # (Bài 1, 6)   Binary `ltn`: CLI kiểu Claude Code + Slash Commands
│   ├── ltn-mcp/               # (Bài 7, 14)  MCP Client (JSON-RPC stdio/HTTP) + Dynamic Tool Router
│   ├── ltn-rag/               # (Bài 8)      Hybrid RAG (FTS5 + Vector + RRF) & Agentic RAG
│   ├── ltn-daemon/            # (Bài 10-15)  24/7 Daemon, Durable WAL, IPC, Telegram, Crystallize, Sandbox
│   └── ltn-web/               # (Bài 16)     Embedded Local Web Dashboard (axum + rust-embed)
└── mcps/                      # (Bài 17)     Các Native Rust MCP Servers tách lẻ để share Open-Source
```

---

## 4. Lộ Trình Thực Hành Chi Tiết (5 Chặng Chính + Chặng 6 Tương Lai)

> **Cách học:** Làm tuần tự từng bài, tự gõ toàn bộ code. Sau khi hoàn thành checklist mỗi bài, nhắn **"review bài X"** để tôi kiểm tra trực tiếp code trong workspace, góp ý Rust idioms và hướng dẫn sang bài kế tiếp.

---

### CHẶNG 1: Agent Tiêu Chuẩn — v0.1 *(Local AI Ollama + CLI kiểu Claude Code + Modes + MCP Client + CI)*

> **Mục tiêu Chặng 1:** Tự tay build xong 1 AI Agent chuẩn mực bằng Rust chạy mượt trên cả Linux/macOS/Windows, dùng **Ollama local**, có guardrails mạnh mẽ, đầy đủ lệnh `/plan`, `/compact`, `/context`, `/rewind`, lưu SQLite và cắm được MCP ngoài.

#### Bài 1: Khởi tạo Cargo Workspace & GitHub Actions CI (3 OS)
* **Kiến thức học được:** Cargo Workspace (`resolver = "2"`, `[workspace.dependencies]`), tách Library (`ltn-core`) vs Binary (`ltn-cli`), **DevOps CI Matrix** trên GitHub Actions.
* **File tự viết:** `Cargo.toml`, `.gitignore`, `crates/ltn-core/src/lib.rs`, `crates/ltn-cli/src/main.rs`, `.github/workflows/ci.yml`.
* **Checklist:**
  * [ ] Chạy `git init`, tạo `crates/ltn-core` (`--lib`) và `crates/ltn-cli` (`--bin`, tên binary `ltn`).
  * [ ] Tạo `Cargo.toml` gốc gom workspace và khai báo các dependency dùng chung.
  * [ ] Cho `ltn-cli` gọi hàm `agent_version()` từ `ltn-core` và chạy thử `cargo run -p ltn-cli`.
  * [ ] Viết `.github/workflows/ci.yml` chạy `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` trên cả `ubuntu-latest`, `macos-latest`, `windows-latest`.
* **Tiêu chí đạt:** Chạy `cargo run -p ltn-cli` in ra `LTN Agent v0.1.0 ready!` và CI xanh trên cả 3 hệ điều hành.

#### Bài 2: Hệ thống Config đa nền tảng, `LTN.md` & Error Handling chuẩn Rust
* **Kiến thức học được:** `serde`, `toml`, `Default` trait, `dirs` (config path chuẩn Linux/macOS/Windows), tự động nạp file quy ước dự án (`LTN.md` / tương thích `AGENTS.md` & `CLAUDE.md`), phân biệt **`thiserror`** (lỗi có cấu trúc cho library) vs **`anyhow`** (lỗi ứng dụng cho CLI).
* **File tự viết:** `crates/ltn-core/src/error.rs`, `crates/ltn-core/src/config.rs`, `ltn.example.toml`.
* **Checklist:**
  * [ ] Tạo `enum LtnError` dùng `thiserror::Error` (`Config`, `Llm`, `Tool`, `Io`, `PolicyDenied`, `BudgetExceeded`).
  * [ ] Tạo `AppConfig` gồm `LlmConfig` (mặc định `base_url = "http://localhost:11434/v1"`, `model = "qwen2.5-coder:7b"`), `AgentConfig` (`max_steps = 15`, `effort = "medium"`), `PolicyConfig` (hỗ trợ danh sách glob `allow / ask / deny`).
  * [ ] Hỗ trợ thứ tự ưu tiên: Biến môi trường (`LTN_BASE_URL`, `LTN_MODEL`, `LTN_API_KEY`) > `./ltn.toml` > Config hệ thống (`dirs::config_dir()`) > `Default`.
  * [ ] Viết bộ nạp `ProjectInstructions`: tự tìm và nạp `LTN.md` (hoặc `AGENTS.md` / `CLAUDE.md`) theo cấu trúc thư mục hiện tại vào system prompt.
  * [ ] Viết unit test kiểm tra parse TOML, glob rules và default config.
* **Tiêu chí đạt:** `cargo test --workspace` pass 100%, chạy được cả khi chưa có file `ltn.toml`.

#### Bài 3: Kết nối AI Local Ollama (HTTP, JSON & Streaming SSE)
* **Kiến thức học được:** `tokio` async runtime, `reqwest` (`rustls-tls`), mô hình hóa OpenAI-compatible API bằng `serde`, đọc luồng **Server-Sent Events (SSE)** với `futures_util::StreamExt`.
* **File tự viết:** `crates/ltn-core/src/llm/mod.rs`, `crates/ltn-core/src/llm/openai_compat.rs`.
* **Checklist:**
  * [ ] Thiết kế `Message` (đủ 4 role: `system`, `user`, `assistant`, `tool`), `ToolCall`, `ToolDefinition`, `trait LlmProvider`.
  * [ ] Bước 3a: Implement gọi `/chat/completions` dạng thường (non-streaming) với Ollama.
  * [ ] Bước 3b: Nâng cấp hỗ trợ **streaming SSE** (`stream: true`) in từng token real-time, đồng thời lắp ráp đúng các chunk `tool_calls`.
  * [ ] Viết unit test parse JSON mẫu (cả text lẫn `tool_calls`) để test offline được trong CI.
* **Tiêu chí đạt:** Hỏi 1 câu bất kỳ tới Ollama local (hoặc LM Studio / llama.cpp), chữ chảy mượt từng token trong terminal.

#### Bài 4: Thiết kế `Tool` Trait & Bộ Built-in Tools đa nền tảng
* **Kiến thức học được:** Dynamic dispatch với `Arc<dyn Tool>`, `#[async_trait]`, `HashMap` Registry, bảo mật đường dẫn (`PathBuf::canonicalize` chống path traversal), `tokio::process::Command` + `timeout`, biên dịch có điều kiện `#[cfg(windows)]` / `#[cfg(unix)]`.
* **File tự viết:** `crates/ltn-core/src/tool.rs`, `crates/ltn-core/src/tools/mod.rs`, `crates/ltn-core/src/tools/fs.rs`, `crates/ltn-core/src/tools/shell.rs`.
* **Checklist:**
  * [ ] Định nghĩa `enum RiskTier { ReadOnly, ReversibleWrite, RequiresApproval }` và `trait Tool: Send + Sync`.
  * [ ] Viết `ToolRegistry` quản lý đăng ký tool, lọc tool theo chế độ (VD: chỉ cấp `ReadOnly` khi đang ở `/plan`), và gọi thực thi tool theo tên.
  * [ ] Tự viết 5 built-in tools: `read_file`, `write_file`, `edit_file`, `list_files`, `run_command`.
  * [ ] Cho `run_command` tự chọn `cmd /C` trên Windows và `sh -c` trên Unix, hỗ trợ **Background Shell Tasks (`run_in_background` / `Ctrl+B`)** để chạy dev server/test dài không treo chat, kèm timeout (60s) và cắt gọn output quá dài.
  * [ ] Viết unit test cho cả 5 tool trong thư mục tạm (`tempfile::TempDir`).
* **Tiêu chí đạt:** `cargo test` chứng minh đọc/ghi/sửa file, chặn đọc ngoài workspace, và timeout lệnh shell hoạt động chuẩn trên mọi OS.

#### Bài 5: Agent Loop (ReAct), Glob Policy, Lifecycle Hooks, Circuit Breaker & Verifier Gate
* **Kiến thức học được:** Vòng lặp suy luận ReAct nhiều bước, Observer Pattern (`enum AgentEvent`), `trait ApprovalHandler`, thiết kế **Guardrails & Lifecycle Hooks deterministic trong Rust** (không phụ thuộc trí nhớ LLM).
* **File tự viết:** `crates/ltn-core/src/policy.rs`, `crates/ltn-core/src/hooks.rs`, `crates/ltn-core/src/guard.rs`, `crates/ltn-core/src/agent.rs`.
* **Checklist:**
  * [ ] **Granular Glob Permission Firewall & Hard Invariants:** Phân quyền mịn dạng glob (`allow = ["Shell(cargo test *)"]`, `ask = ["Shell(git push *)"]`, `deny = ["Read(.env*)"]`); tự động ghim `pinned_constraints` vào cuối context để chống Rule Amnesia.
  * [ ] **Lifecycle Hooks (`PreToolUse`, `PostToolUse`, `Stop`, `SessionStart`):** Chạy script ngoài tự động không tốn token (VD: `PostToolUse` tự chạy `cargo fmt`/`prettier` sau khi sửa file; `PreToolUse`/`Stop` trả về exit code chặn hành động nguy hiểm hoặc chặn kết thúc sớm).
  * [ ] **Circuit Breaker (Loop Detector) & Budget Cap:** Hash `(tool_name, args, error_signature)` — nếu lặp cùng lỗi quá 2 lần thì tự ngắt và ép đổi chiến lược; giới hạn cứng `max_steps`, `max_tokens`, `max_cost_usd` cho từng tác vụ.
  * [ ] **Proof-of-Work Verifier Gate:** Cho phép cấu hình verifier tùy chọn (VD: lệnh `cargo check` / kiểm tra file output tồn tại) — chưa pass verifier thì không cho kết thúc `Done`, trả lỗi lại để agent tự sửa tiếp.
  * [ ] Viết vòng lặp `Agent::run_turn(user_input)` phát ra các `AgentEvent` (`Token`, `ToolRequested`, `ToolApproved`, `ToolDenied`, `ToolResult`, `HookTriggered`, `LoopDetected`, `VerifierFailed`, `Done`).
  * [ ] Viết integration test dùng `MockLlmProvider` kiểm thử: gọi nhiều vòng, glob rules, hooks chặn, ngắt vòng lặp vô hạn, và Verifier fail.
* **Tiêu chí đạt:** Agent tự đọc/sửa file nhiều bước, tuân thủ glob rules + hooks tự động, không lặp vô hạn khi lỗi và vượt qua Verifier mới báo xong.

#### Bài 6: SQLite Memory, Auto Memory, Power CLI UX (`@file`, `!cmd`, `ltn -p`) & Slash Commands
* **Kiến thức học được:** Embedded SQLite (`rusqlite` bundled), Flight Recorder & Session Checkpoints, **Auto Memory**, **Headless/Pipe Mode**, **Agent Modes** & **Custom Markdown Skills**, CLI (`clap`), REPL (`rustyline` + custom completer), ANSI (`owo-colors`).
* **File tự viết:** `crates/ltn-core/src/memory.rs`, `crates/ltn-core/src/context.rs`, `crates/ltn-core/src/commands.rs`, `crates/ltn-cli/src/main.rs`, `crates/ltn-cli/src/repl.rs`, `crates/ltn-cli/src/ui.rs`.
* **Checklist:**
  * [ ] Tạo SQLite DB (`.ltn/ltn.db`) lưu: `sessions`, `messages`, `checkpoints`, `auto_memories`, `flight_log`.
  * [ ] **Power CLI UX kiểu Claude Code:**
    * `@path/to/file` (kèm Tab autocomplete trong `rustyline`) để tiêm chính xác file vào prompt.
    * `!command` (Bash Escape: chạy thẳng lệnh shell tốn $0 token và nạp output vào context).
    * **Headless & Unix Pipe Mode:** Hỗ trợ `git diff | ltn -p "Review PR" --output json` để nhúng vào CI/CD & bash script.
    * **Status Line & `/cost` + `/effort`:** Hiển thị gọn `Model · % Context · Token/Cost` và đổi mức suy luận `/effort low|medium|high`.
  * [ ] **Auto Memory (`remember:` & `/memory`):** Tự ghi nhận thói quen/lời sửa của user theo từng project xuyên phiên và cho phép xem/sửa qua `/memory`.
  * [ ] **Context Surgery (`/context`), `/compact` & `/rewind <step>`:** Soi % token từng khối, tỉa log rác (`/context prune <id>`), nén thông minh giữ nguyên Pinned Rules, và tua ngược hội thoại + file về checkpoint trước.
  * [ ] **Modes & Custom Skills Engine:** `/plan` (Read-Only Planning Mode xuất `plan.md`), `/skill <name>` (đọc `.ltn/skills/<name>/SKILL.md`), cùng `/help`, `/model`, `/tools`, `/pin`, `/clear`, `/new`, `/sessions`, `/exit`, `ltn --resume`.
* **Tiêu chí đạt:** Hoàn thiện **v0.1** — trải nghiệm CLI tiệm cận Claude Code (có `@file`, `!bash`, `ltn -p`, `/plan`, `/compact`, `/rewind`, `/memory`) chạy 100% bằng AI local!

#### Bài 7: Tự viết MCP Client (JSON-RPC 2.0 qua `stdio`)
* **Kiến thức học được:** Bản chất giao thức **Model Context Protocol (MCP)**: JSON-RPC 2.0 (`initialize`, `notifications/initialized`, `tools/list`, `tools/call`), async `stdin`/`stdout` child process, tìm executable đa OS (`which`, xử lý `npx.cmd` trên Windows), Adapter Pattern.
* **File tự viết:** `crates/ltn-mcp/Cargo.toml`, `crates/ltn-mcp/src/protocol.rs`, `crates/ltn-mcp/src/client.rs`, `crates/ltn-mcp/src/adapter.rs`.
* **Checklist:**
  * [ ] Thêm crate `crates/ltn-mcp` vào Cargo workspace.
  * [ ] Viết `StdioMcpClient` spawn tiến trình MCP server, bắt tay `initialize`, lấy danh sách tools và thực thi `tools/call`.
  * [ ] Viết `McpToolAdapter` implement `ltn_core::Tool` (mặc định `RiskTier::RequiresApproval`) để đăng ký thẳng vào `ToolRegistry`.
  * [ ] Hỗ trợ khai báo `[[mcp_servers]]` trong `ltn.toml` và lệnh `/mcp` trên CLI.
  * [ ] Viết integration test spawn 1 mock MCP server kiểm thử toàn bộ vòng đời JSON-RPC.
* **Tiêu chí đạt:** Cắm thử 1 External MCP ngoài cộng đồng vào `ltn.toml` và thấy agent gọi mượt mà.

---

### CHẶNG 2: Hybrid RAG, Agentic RAG & Multi-Agent Swarm — v0.2 *(Hấp Thụ Trọn Bộ AI Trends Hiện Nay)*

> **Mục tiêu Chặng 2:** Nâng cấp trí tuệ của Agent với kho tri thức local (RAG + Agentic RAG không cần cài Vector DB rời) và kiến trúc đa tác nhân (Subagents + Parallel Swarm).

#### Bài 8: Local Hybrid RAG & Agentic RAG (`crates/ltn-rag` + lệnh `/research`)
* **Kiến thức học được:** Ingestion & Smart Chunking (Markdown, TXT, PDF, và Code-Aware Chunking bằng `tree-sitter`), Local Embeddings qua Ollama (`/api/embeddings` với `nomic-embed-text`) hoặc `fastembed`, **Hybrid Search (SQLite FTS5 BM25 + Vector Cosine Similarity + Reciprocal Rank Fusion)**, và vòng lặp **Agentic RAG (CRAG / Self-RAG)**.
* **File tự viết:** `crates/ltn-rag/Cargo.toml`, `crates/ltn-rag/src/chunker.rs`, `crates/ltn-rag/src/embedder.rs`, `crates/ltn-rag/src/store.rs`, `crates/ltn-rag/src/agentic.rs`.
* **Checklist:**
  * [ ] Lệnh `ltn index <dir>` (hoặc `/index`): tự động quét & cắt chunk tài liệu/codebase lưu vào SQLite (cập nhật tăng dần theo file hash để không re-index lại file cũ).
  * [ ] Implement **Hybrid Search** kết hợp từ khóa chính xác (**SQLite FTS5**) + ngữ nghĩa (**Vector Embedding**) trộn bằng thuật toán **RRF** — không cần cài Qdrant/Pinecone/Chroma rời!
  * [ ] **Agentic RAG Tool (`search_knowledge`):** Thay vì Naive RAG nhồi mù quáng vào prompt, Agent tự quyết định lúc nào cần tra cứu, tự viết lại truy vấn (**Query Rewrite**), tự chấm điểm độ liên quan (**Document Grader**), và tự tìm thêm nếu thiếu thông tin — trả về câu trả lời có **trích dẫn chính xác file & dòng**.
  * [ ] Thêm lệnh `/research <chủ đề>` chuyên cho nghiên cứu sâu kết hợp Local RAG + Web.
* **Tiêu chí đạt:** Index toàn bộ thư mục tài liệu/code lớn, hỏi các câu hỏi chuyên sâu bằng `/research` và nhận câu trả lời chính xác có nguồn trích dẫn.

#### Bài 9: Multi-Agent Engine — Subagents, Parallel Swarm & Shared Board (lệnh `/swarm`)
* **Kiến thức học được:** Kiến trúc Multi-Agent thực chiến với `tokio::task::JoinSet`, `tokio::sync::mpsc` / `broadcast`, cô lập ngữ cảnh & quyền riêng cho từng Subagent, chia sẻ chung `BudgetGovernor` (tổng chi phí cả đội không vượt trần).
* **File tự viết:** `crates/ltn-core/src/multi_agent/mod.rs`, `crates/ltn-core/src/multi_agent/subagent.rs`, `crates/ltn-core/src/multi_agent/swarm.rs`.
* **Checklist:**
  * [ ] Xây dựng 3 vai trò Subagent chuyên biệt có **System Prompt + bộ Tool giới hạn riêng**:
    * `researcher` (*Read-Only:* đọc file, chạy RAG, tra cứu → trả tóm tắt gọn cho Parent để không làm bẩn context chính).
    * `builder` (*Write/Shell:* thực thi code/công việc trong phạm vi được giao).
    * `reviewer` (*Read-Only + Test:* kiểm tra độc lập kết quả của `builder` trước khi bàn giao).
  * [ ] Thêm built-in tool `invoke_subagent(role, task)` để Main Agent tự biết giao việc con khi gặp bài toán phức tạp.
  * [ ] **Parallel Swarm (`/swarm`):** Pattern **Fan-Out / Map-Reduce** — tách 1 nhiệm vụ lớn (VD: phân tích 5 module hoặc 5 nguồn tài liệu) → chạy song song N subagent bằng `JoinSet` → tổng hợp kết quả qua Coordinator + **Shared Bot Thread** (nơi các bot trao đổi công khai để bạn theo dõi và `@mention` chen ngang chỉ đạo bất kỳ bot nào).
  * [ ] Đảm bảo mọi subagent chia sẻ chung **Budget Cap** & **Flight Recorder** (ghi rõ `agent_id` nào làm hành động nào).
* **Tiêu chí đạt:** Gõ `/swarm` giao 1 tác vụ đa mảng, thấy nhiều subagent chạy song song trong terminal, có bước Reviewer phản biện độc lập và tổng hợp kết quả cuối sạch sẽ.

---

### CHẶNG 3: Agent 24/7 — v0.3 *(Chất Grok Bot + Telegram + Docker & Observability)*

> **Mục tiêu Chặng 3:** Agent thức 24/7 trong nền chỉ tốn `<25MB RAM`, chạy bền bỉ chống rớt mạng, chuyển mượt `attach/detach`, điều khiển qua Telegram và đóng gói Docker chuẩn DevOps.

#### Bài 10: Background Daemon, Proactive Heartbeat, Durable Execution (WAL), `/schedule` & Multi-OS Service
* **Kiến thức học được:** `crates/ltn-daemon`, `tokio::select!`, Cron scheduler, File/Web watcher chạy ở tốc độ Rust tốn **$0 token** khi chưa có sự kiện; **Proactive Heartbeat** (chất Claude Duet); **Durable Execution (SQLite WAL)**; cài dịch vụ chạy cùng OS (`systemd` Linux / `launchd` macOS / Windows Service với `service-manager`).
* **Checklist:**
  * [ ] Lệnh `ltn daemon start | stop | status | install-service` và slash command `/schedule`.
  * [ ] Xây dựng Cron Trigger + Web/File Change Watcher đẩy sự kiện vào Event Bus.
  * [ ] **Proactive Heartbeat:** Định kỳ mỗi X giờ tự quét tổng hợp các nguồn đã kết nối (inbox, lịch, tasks, repo) để **chủ động phát hiện xung đột lịch hoặc việc quên follow-up** và gửi cảnh báo sớm.
  * [ ] **Durable Execution (WAL):** Ghi nhận trạng thái & kết quả từng bước xuống SQLite → rớt mạng, tắt laptop hay restart daemon ở bước 12/20 thì lúc bật lại **chạy nối tiếp đúng từ bước 12**.

#### Bài 11: Cross-Platform IPC (`attach / detach` kiểu `tmux`) & API Versioned cho Web/Mobile
* **Kiến thức học được:** Giao tiếp nội bộ CLI ↔ Daemon chạy đồng nhất trên Linux, macOS, Windows bằng **Localhost WebSocket/HTTP (`/api/v1/ws` + auth token bảo mật)** (hoặc crate `interprocess` dùng Unix Socket / Named Pipes).
* **Checklist:**
  * [ ] Lệnh `/daemonize` trong CLI đẩy tác vụ hiện tại xuống daemon chạy tiếp trong nền.
  * [ ] Lệnh `ltn attach <task-id>` nối thẳng vào luồng `AgentEvent` đang chạy ngầm, cho phép tạm dừng và lái tay tiếp.
  * [ ] Thiết kế schema sự kiện `/api/v1/ws` sạch & versioned để tái sử dụng nguyên xi cho **Embedded Web UI (Bài 16)** và **Mobile Companion App (Chặng 6)**.

#### Bài 12: Smart Notification Hub, Cầu nối Telegram/Discord 24/7, Multimodal & Morning Brief
* **Kiến thức học được:** **OS Native Desktop Notifications** đa nền tảng bằng `notify-rust` (Windows Toast / macOS Notification Center / Linux D-Bus), định tuyến thông báo thông minh (Priority, Quiet Hours, Anti-Spam Batching), Telegram Bot API (long-polling + Inline Approve/Reject), Discord/Slack Webhook, **Multimodal** (ảnh chụp màn hình/PDF tới Vision Model + Voice Note Telegram qua Whisper local/API), tổng hợp Morning Brief.
* **Checklist:**
  * [ ] **Smart Notification Hub:** Phân 3 cấp ưu tiên (`Low/Info` gom vào Morning Brief, `Action Needed` đẩy popup Desktop + Chat ngay, `Critical` vượt qua Quiet Hours) + tự gom nhóm cảnh báo trùng để không spam lúc nửa đêm.
  * [ ] Bật popup thông báo gốc trên Windows / macOS / Linux (`notify-rust`) ngay cả khi đóng terminal.
  * [ ] Nhắn tin văn bản, gửi **ảnh chụp lỗi/hóa đơn**, hoặc gửi **Voice Note** trên Telegram để giao việc (kể cả gọi `/research` hoặc `/swarm`) cho daemon ở nhà, kèm nút bấm **Approve / Reject** trực tiếp.
  * [ ] Tự động gửi **Morning Brief** mỗi sáng + xem lại bằng `ltn brief`.

#### Bài 13 (DevOps): Multi-stage Docker (~20MB) & Observability (`tracing`)
* **Kiến thức học được:** Multi-stage `Dockerfile` biên dịch binary tĩnh Rust (`musl` / `distroless`), `docker-compose.yml`, structured JSON logging (`tracing` + `tracing-subscriber`), metrics độ trễ LLM / token / tỷ lệ lỗi (sẵn sàng cắm OpenTelemetry / Prometheus + Grafana).
* **Checklist:**
  * [ ] Viết `Dockerfile` sao cho image cuối `<30MB`.
  * [ ] Viết `docker-compose.yml` chạy trọn bộ `ltn daemon` (kèm profile tùy chọn `ollama`).
  * [ ] Bổ sung structured logs (`--log-format json`) và thống kê token/chi phí theo ngày & theo từng agent.

---

### CHẶNG 4: Vũ Khí Khác Biệt — v0.4 *(Điểm Nhấn Độc Quyền Cho Portfolio & Viral Open-Source)*

#### Bài 14: Dynamic MCP Tool Router (FTS5), Tiered Brain & Auto-Failover 429
* **Kiến thức học được:** SQLite **FTS5** đánh chỉ mục hàng trăm MCP tool; điều phối đa tầng model (Tier 0 Script → Tier 1 Local Ollama → Tier 2 Cloud API); **Seamless Multi-Provider Failover** chống vendor lock-in & HTTP 429.
* **Checklist:**
  * [ ] Khi cắm 20+ MCP, `DynamicToolRouter` chỉ nạp **Top-8 tools liên quan nhất** + meta-tool `discover_tools` → tiết kiệm 80% token prompt.
  * [ ] Hỗ trợ chuỗi provider (`Ollama ↔ Gemini ↔ Claude ↔ OpenAI ↔ OpenRouter`): gặp HTTP `429`, `5xx` hoặc rớt mạng → **tự chuyển mượt sang provider dự phòng ngay giữa phiên** không mất ngữ cảnh.
  * [ ] Mã hóa API keys & OAuth tokens tập trung trong **Encrypted Vault** (`AES-256-GCM` / OS Keyring).

#### Bài 15: Crystallize, Self-Healing, Shadow Sandbox & `/learn`
* **Kiến thức học được:** Tự biên dịch quy trình lặp thành workflow deterministic; bắt lỗi tự đánh thức LLM vá script; cô lập sửa code đa nền tảng bằng **Git Worktree** + **Path Jail** (+ tùy chọn OS-native sandbox `Landlock` / `Seatbelt` / `Job Objects`); tự sinh kỹ năng dài hạn (`/learn`).
* **Checklist:**
  * [ ] Lệnh `/crystallize`: đóng băng 1 tác vụ vừa làm xong thành workflow chạy định kỳ tốn **$0 token**.
  * [ ] **Self-Healing:** Khi workflow lỗi, daemon gửi log lỗi cho LLM tự sửa, test lại rồi khôi phục lịch chạy.
  * [ ] Tác vụ sửa code chạy ngầm luôn chạy trong **Git Worktree riêng** (tự động copy các file untracked như `.env` theo danh sách `.worktreeinclude`, hỗ trợ flag `--worktree`) → sáng dậy hiện diff để 1-click Merge/Discard.
  * [ ] Lệnh `/learn`: Agent tự rút kinh nghiệm từ phiên sửa lỗi hoặc quy trình mới để sinh ra file `.ltn/skills/<ten>/SKILL.md` dùng mãi mãi.

---

### CHẶNG 5: Hoàn Thiện Sản Phẩm, Release & Kiếm Tiền — v0.5 đến v1.0

#### Bài 16: Embedded Local Web Dashboard, Office Docs (Cowork), Computer Use & LSP
* **Kiến thức học được:** Web server `axum` + WebSocket + nhúng SPA thẳng vào binary bằng `rust-embed` (`http://localhost:7878`); xử lý tài liệu văn phòng bằng Rust (`calamine` / `rust_xlsxwriter` cho Excel `.xlsx`, `pdf-extract` cho PDF, `csv` — chất **Claude Cowork**); **Browser CDP** (`chromiumoxide`); **Desktop Computer Use đa nền tảng** (`xcap`, `enigo`, OS Accessibility Tree); **Android ADB**; **LSP Client**.
* **Checklist:**
  * [ ] Giao diện Web Dashboard quản lý Live Bots / Swarm Shared Threads, Approval Queue, Morning Brief, Kho tri thức RAG, MCP Hub và biểu đồ Token.
  * [ ] **Office & Folder Batch Tools (chất Claude Cowork):** Đọc/trích xuất hàng loạt PDF/ảnh/CSV trong 1 thư mục được cấp quyền và xuất ra bảng tính Excel (`.xlsx` có công thức) / báo cáo chuẩn sạch cho người dùng văn phòng.
  * [ ] **Browser CDP + "Show a Bot" (`ltn record`):** Mở Chrome làm mẫu thao tác 1 lần → Agent ghi chuỗi hành động và tự đóng gói thành Skill chạy 24/7.
  * [ ] **Desktop Computer Use (GUI Control):** Kết hợp đọc **OS Accessibility Tree** (chính xác cao, ít tốn token) + **Vision & chuột/bàn phím (`xcap` + `enigo`)** (fallback cho app không có API), bắt buộc đi qua `PermissionFirewall` và có **Emergency Kill-Switch** (nhấn `Esc` 2 lần hoặc đẩy chuột vào góc màn hình dừng ngay lập tức).
  * [ ] **Android Control Bridge (qua ADB USB/Wi-Fi):** Cho phép Agent trên PC đọc cây UI (`uiautomator dump`), chụp màn hình và `tap/swipe/text` điều khiển ứng dụng trên điện thoại Android (rất hữu ích cho app chỉ có trên mobile).
  * [ ] **LSP Integration:** Cho Agent lấy lỗi kiểu dữ liệu real-time (Diagnostics), Jump-to-Definition và Find-References trực tiếp từ Language Server thay vì `grep` tốn token.

#### Bài 17 (DevOps + Open-Source + Kiếm Tiền): Release Automation, Domain Plugin Packs, Native MCPs & Open-Core
* **Kiến thức học được:** `cargo-dist`, `cargo-audit` / `cargo-deny`, ký số artifact (Cosign/Sigstore), đóng gói **Domain Plugin Packs** & **Standalone Rust MCPs** với `rmcp`, kiến trúc hạ tầng Cloud bằng **Terraform/OpenTofu**.
* **Checklist:**
  * [ ] Thiết lập `.github/workflows/release.yml`: chỉ cần `git tag v1.0.0` → tự build binary tối ưu cho Linux (`x86_64`/`aarch64`), macOS (`x86_64`/`arm64`), Windows (`x86_64`) + script cài 1 dòng + SHA256.
  * [ ] **Domain Plugin Packs (cài 1 chạm theo nghề):** Đóng gói sẵn bộ `Skills + MCPs + Glob Policy + Verifier` theo ngành (*Dev Pack*, *Finance/Excel Pack*, *Marketing/Research Pack*, *E-commerce Ops Pack*).
  * [ ] Tách các kết nối app chất lượng nhất trong `mcps/` thành các **Native Rust MCP Servers độc lập** (dùng được cho Claude Code / Cursor / Antigravity) làm phễu kéo user Open-Source.
  * [ ] Viết benchmark (RAM, tốc độ khởi động, độ chính xác Hybrid RAG, chi phí token) và chuẩn bị tầng thương mại **Open-Core** (1-Click OAuth Proxy + Always-On Cloud Standby microVM + Team RBAC & Shared Live Sessions).

---

### CHẶNG 6 (Tầm Nhìn Tương Lai — v2.0): Desktop App (kiểu Claude Cowork) & Mobile Companion App

> **Mục tiêu Chặng 6:** Biến `LTN_Agent` thành sản phẩm đại chúng cho cả người dùng không biết terminal — tái sử dụng **1 codebase UI duy nhất (từ Web Dashboard Bài 16)** kết hợp **Tauri 2.0 (Rust)** và chuẩn API `/api/v1/ws` (từ Bài 11) để xuất ra cả **Desktop App (~15MB)** lẫn **Mobile App**.

#### Bài 18 (Future): Desktop App kiểu Claude Cowork (Tauri 2.0 — Windows / macOS / Linux)
* **Kiến thức học được:** **Tauri 2.0** (backend Rust + WebView gốc của hệ điều hành, nhẹ hơn Electron 10x), System Tray, Global Hotkeys, Drag-and-Drop Folder Permissions, Auto-Updater.
* **Checklist:**
  * [ ] **System Tray 24/7 & Global Hotkey (`Alt+Space` / `Cmd+Shift+L`):** Chạy ngầm ở khay hệ thống, hiện badge khi có Approval, gọi nhanh thanh lệnh nổi từ bất kỳ cửa sổ nào.
  * [ ] **Drag & Drop Scoped Folder Workspace:** Kéo thả trực tiếp thư mục vào cửa sổ chat để cấp quyền thao tác riêng cho thư mục đó (chuẩn trải nghiệm Claude Cowork).
  * [ ] **Split-Screen Live Workspace:** Bên trái là chat / Swarm Shared Thread; bên phải là khung preview trực tiếp Browser, PDF, Excel, Markdown và Git Diff mà không chiếm màn hình chính.
  * [ ] **Auto-Updater & Bộ cài gốc (`.msi` / `.dmg` / `.AppImage`):** Người dùng phổ thông tải về bấm Next là chạy, không cần mở terminal.

#### Bài 19 (Future): Mobile Companion App (Tauri 2.0 Mobile / Flutter) & E2EE Remote Relay
* **Kiến thức học được:** Đóng gói Mobile App bằng **Tauri 2.0 Mobile** (tái sử dụng luôn giao diện Web Dashboard Bài 16 + thư viện mã hóa đầu cuối bằng Rust!) hoặc Flutter/React Native; **End-to-End Encryption (E2EE — X25519 + ChaCha20-Poly1305)**; Push Notifications (APNs / FCM).
* **Checklist:**
  * [ ] **Ghép đôi thiết bị bằng QR Code (`ltn pair`):** Quét mã QR trên terminal ở nhà để trao đổi khóa công khai E2EE giữa điện thoại và PC.
  * [ ] **2 chế độ kết nối linh hoạt:**
    * *Miễn phí (Self-hosted):* Kết nối trực tiếp qua **Tailscale / WireGuard** không cần mở port router.
    * *Trả phí Open-Core:* Kết nối 1 chạm qua **Zero-Knowledge E2EE WebSocket Relay + Push Gateway (APNs/FCM)** (server trung gian không thể giải mã nội dung).
  * [ ] **Trải nghiệm trợ lý di động:** Đọc Morning Brief dạng thẻ, bấm 1 chạm **Approve / Reject** từ Push Notification, nói **Voice Command** giao việc trực tiếp cho PC ở nhà, và xem live terminal / Swarm Shared Thread theo thời gian thực.
  * [ ] **Điều khiển trực tiếp trên điện thoại (theo đúng giới hạn từng OS):**
    * *Android:* Tích hợp **Android Accessibility Service** (không cần root, không cần nối PC) để Agent tự đọc màn hình và bấm/vuốt thay người khi được cấp quyền.
    * *iOS:* Tích hợp **Apple Shortcuts / App Intents** (do Apple khóa sandbox không cho app bên thứ ba tự bấm vào app khác) để thực thi an toàn các tác vụ hệ thống được người dùng cho phép.

---

## 5. Bộ Kỹ Năng Bạn Sẽ Bỏ Túi Vào CV / Portfolio Sau Lộ Trình Này

* **Rust Systems Programming:** Cargo Workspace, Ownership/Borrowing thực chiến, `tokio` async & concurrency (`JoinSet`, channels), Trait Objects, `thiserror`/`anyhow`, Cross-platform `#[cfg]`, IPC, Embedded SQLite/FTS5, `axum` + `rust-embed`.
* **AI Agent & Modern LLM Engineering:** OpenAI-compatible SSE Streaming, Tool Calling, ReAct Loop, **Hybrid RAG (BM25 + Vector + RRF) & Agentic RAG**, **Multi-Agent Subagents & Parallel Swarm (Shared Thread)**, Power CLI UX (`@file`, `!bash`, Headless Pipe `ltn -p`, Auto Memory, `/effort`), Slash Commands/Modes & Skills (`/plan`, `/compact`, `/research`, `/swarm`, `/learn`), Granular Glob Firewall & Lifecycle Hooks (`PreToolUse`/`PostToolUse`/`Stop`), Circuit Breaker & Budget Governor, Proof-of-Work Verifier Gate, Context Surgery & `/rewind`, Proactive Heartbeat & Durable Execution (SQLite WAL), Multimodal (Vision/Voice), Multi-Provider 429 Failover, JSON-RPC 2.0 MCP & LSP Clients, **Desktop Computer Use (Accessibility Tree + Vision/Input) & Android ADB Control**, "Show a Bot" & Self-Healing Crystallize Workflows.
* **DevOps & Platform Engineering:** Multi-OS GitHub Actions CI/CD, Supply Chain Security (`cargo-audit`, Cosign), Multi-stage ~20MB Docker Images, Structured Observability (`tracing`/OTel), Cross-platform Release Automation (`cargo-dist`), Open-Core Cloud IaC.

---

## 6. Bắt Đầu Ngay Từ Hôm Nay

Mở terminal tại thư mục dự án và làm **Bài 1**:
```bash
git init
cargo new --lib crates/ltn-core
cargo new --bin crates/ltn-cli
```
Làm xong phần nào (hoặc gặp lỗi Rust compiler ở đâu), nhắn ngay **"review bài 1"** hoặc dán lỗi lên để tôi kiểm tra trực tiếp và đồng hành cùng bạn tới bài tiếp theo!
