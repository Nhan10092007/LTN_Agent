---
name: rag-and-multi-agent
description: >-
  Architecture guide for ltn-rag (Local Hybrid & Agentic RAG) and Multi-Agent
  orchestration (Subagents & Parallel Swarm). Use when guiding or reviewing
  document/code chunking, Ollama or local embeddings, SQLite FTS5 + Vector
  Reciprocal Rank Fusion (RRF), Agentic RAG loops (/research), subagent
  isolation, or tokio JoinSet parallel swarms (/swarm).
---

# Hybrid/Agentic RAG & Multi-Agent Playbook (`ltn-rag` & `multi_agent`)

Use this skill for Chặng 2 (`Bài 8` and `Bài 9`). Design everything **100% local-first on SQLite + Rust** with zero external vector-database infrastructure required.

## 1. Local Hybrid RAG (`crates/ltn-rag`)
- **Incremental Indexing:** Store `(file_path, sha256_hash, mtime)` in SQLite. On `ltn index <dir>`, skip unchanged files, delete stale chunks for modified/removed files, and re-embed only deltas.
- **Structure-Aware Chunking:**
  - Markdown/docs: split along headings (`#`, `##`, `###`) with overlap and retain heading breadcrumbs (`Doc > Section > Subsection`) in metadata.
  - Source code: prefer `tree-sitter` AST boundaries (functions, structs, impl blocks) over naive fixed-character slicing; always preserve `(file_path, start_line, end_line)` for exact citations.
- **Local Embeddings & Storage:**
  - Call Ollama `/api/embeddings` (e.g., `nomic-embed-text`) or `fastembed` in Rust.
  - Store normalized `f32` vectors as compact little-endian byte blobs (`BLOB`) in SQLite (`chunks` table) alongside a synchronized `FTS5` virtual table (`chunks_fts`).
- **Hybrid Retrieval + Reciprocal Rank Fusion (RRF):**
  1. Run BM25 keyword search on `chunks_fts` (top `N`, e.g. 20) — excels at exact identifiers, error codes, and symbols.
  2. Run cosine similarity search over embedding vectors (top `N`) — excels at semantic meaning.
  3. Fuse rankings using RRF: `score(d) = sum(1.0 / (k + rank_i(d)))` with `k = 60`.
  4. Return Top-K chunks with exact `path:start_line-end_line` provenance.

## 2. Agentic RAG Loop (`/research`)
Avoid naive "dump top-5 chunks once" RAG. Expose `search_knowledge(query, filter)` as a tool and drive a bounded Agentic RAG loop:
1. **Query Rewrite / Decomposition:** Break multi-part user questions into targeted sub-queries.
2. **Retrieve:** Execute Hybrid Search (FTS5 + Vector + RRF).
3. **Grade Relevance:** Evaluate whether retrieved chunks actually answer the question; if coverage is weak, refine the query, inspect full source files, or fall back to web search (bounded by `max_rag_hops`, e.g. 3).
4. **Cite:** Every factual claim must cite exact `file:line` or URL sources; refuse to fabricate missing facts.

## 3. Multi-Agent Engine (`Subagents` & `/swarm`)
Keep Multi-Agent practical, bounded, and deadlock-free:
- **Scoped Subagent Roles (Least Privilege):**
  - `researcher`: **Read-Only** `ToolRegistry` (`read_file`, `list_files`, `search_knowledge`, web fetch). Returns a compact report so Parent's main context stays clean.
  - `builder`: Write/Shell tools scoped to its assigned files or isolated Git Worktree.
  - `reviewer`: **Read-Only + Test runner** — independently inspects diff & runs verification checks (never shares the builder's self-confirming bias).
- **Parallel Fan-Out / Map-Reduce (`/swarm`):**
  - Use `tokio::task::JoinSet` to run independent worker tasks concurrently with bounded concurrency (`tokio::sync::Semaphore`, e.g. max 3–4 parallel workers to avoid overwhelming local Ollama VRAM!).
  - Share a single `Arc<BudgetGovernor>` across parent + all child agents so parallel execution can never breach token/cost caps.
  - Record `agent_id` and `parent_session_id` on every `flight_log` entry for full traceability.
- **Shared Bot Thread:** Broadcast worker milestones and messages on a shared event channel / SQLite board so the user can monitor live progress and `@mention` a specific worker to steer it mid-flight.
