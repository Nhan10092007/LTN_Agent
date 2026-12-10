---
name: cross-platform-rust
description: >-
  Enforces Linux, macOS, and Windows portability across LTN_Agent. Use when
  guiding or reviewing filesystem paths, OS config directories, shell execution,
  process timeouts, IPC (attach/detach), OS daemon services, desktop
  notifications, or sandboxing.
---

# Cross-Platform Rust Portability (`Linux / macOS / Windows`)

Use this skill whenever designing or reviewing OS-facing code in `LTN_Agent` so the workspace compiles and passes CI identically on `ubuntu-latest`, `macos-latest`, and `windows-latest`.

## 1. Zero Native C-Library Dependencies
Check `Cargo.toml` across the entire workspace:
- **TLS / HTTP:** Use `reqwest = { version = "0.12", default-features = false, features = ["json", "stream", "rustls-tls"] }`. Never rely on default `native-tls` / system OpenSSL.
- **SQLite:** Use `rusqlite = { version = "0.32", features = ["bundled"] }`. Never require system `libsqlite3-dev`.

## 2. Paths, Config Directories & Workspace Path Jailing
- Always use `std::path::{Path, PathBuf}` and `.join(...)`. Never format paths with `"/"` or `"\\"` or hardcode `"~"`.
- Resolve standard OS config/data directories with `dirs::config_dir()` and `dirs::data_local_dir()`.
- **Windows `canonicalize` Pitfall:** `std::fs::canonicalize` on Windows returns extended-length UNC paths prefixed with `\\?\C:\...`, which can break naive string/prefix comparisons or fail when passed to external tools (`cmd`, `git`).
  - Normalize both the workspace root AND target path with the same canonicalization strategy (or use the `dunce` crate to safely strip unnecessary `\\?\` prefixes) before checking `target.starts_with(&workspace_root)`.
  - For files that do not exist yet (e.g., `write_file`), canonicalize the nearest existing ancestor directory and verify it stays inside the canonicalized workspace root (blocking `..` traversal).

## 3. Shell Execution & Process Timeouts
Gate shell invocation cleanly with `#[cfg(...)]`:
```rust
#[cfg(windows)]
fn shell_command(cmd: &str) -> tokio::process::Command {
    let mut c = tokio::process::Command::new("cmd");
    c.args(["/C", cmd]);
    c
}

#[cfg(unix)]
fn shell_command(cmd: &str) -> tokio::process::Command {
    let mut c = tokio::process::Command::new("sh");
    c.args(["-c", cmd]);
    c
}
```
- Always configure `.kill_on_drop(true)` and wrap execution in `tokio::time::timeout(...)`.
- Truncate combined `stdout`/`stderr` safely on UTF-8 char boundaries (`floor_char_boundary` or `chars().take(...)`) — never slice a Rust `&str` at an arbitrary byte index!

## 4. Spawning External MCP & CLI Binaries on Windows
- On Windows, Node/Python CLI shims are often `.cmd` or `.bat` files (e.g., `npx.cmd`) that `Command::new("npx")` fails to locate directly.
- Resolve configured executables via the `which` crate before spawning `StdioMcpClient` so `npx`, `uvx`, and custom binaries work seamlessly on all 3 OSes.

## 5. Cross-Platform Daemon, IPC, Notifications & Sandboxing
- **IPC (`attach / detach`):** Do NOT assume Unix Domain Sockets work identically on Windows. Prefer **versioned Localhost WebSocket/HTTP (`127.0.0.1:<port>/api/v1/ws` + random per-user auth token)** so CLI, Embedded Web UI, and future Tauri Desktop/Mobile apps share one protocol (or use the `interprocess` crate if native pipe/socket transport is chosen).
- **System Services:** Use an OS-agnostic abstraction (e.g., `service-manager`) supporting `systemd` (Linux), `launchd` (macOS), and Windows Service / Task Scheduler.
- **Desktop Notifications:** Use `notify-rust` (Windows Toast, macOS Notification Center, Linux D-Bus) with graceful fallback to logging if headless/no display server is present.
- **Sandboxing:** Build **Git Worktree + Workspace Path Jail** as the universal cross-platform baseline; isolate optional OS-native sandboxes behind `#[cfg(target_os = "linux")]` (Landlock), `#[cfg(target_os = "macos")]` (Seatbelt), and `#[cfg(target_os = "windows")]` (Job Objects).
