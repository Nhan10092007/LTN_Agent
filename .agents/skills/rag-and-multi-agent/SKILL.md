---
name: rag-and-multi-agent
description: >-
  Architecture guide for ltn-rag (3-Tier Local RAG: Hybrid RAG, Local GraphRAG,
  and Agentic RAG) and Multi-Agent orchestration (Subagents & Parallel Swarm).
  Use when guiding or reviewing document/code chunking, Ollama or local
  embeddings, SQLite FTS5 + Vector Reciprocal Rank Fusion (RRF), SQLite
  Knowledge Graph (kg_nodes/kg_edges/kg_communities), Agentic RAG routing
  (/research), subagent isolation, or tokio JoinSet parallel swarms (/swarm).
---

# 3-Tier RAG & Multi-Agent Playbook (`ltn-rag` & `multi_agent`)

Use this skill for Chặng 2 (`Bài 8` and `Bài 9`). Design all 3 RAG tiers **100% local-first on SQLite + Rust** with zero external vector-DB or Neo4j infrastructure required.

## 1. Tier 1 — Standard / Hybrid RAG (Fast 1-Hop Lookup)
Best for direct factual/code lookup (`<50ms`, zero extra LLM reasoning hops):
- **Incremental Indexing:** Store `(file_path, sha256_hash, mtime)` in SQLite. On `ltn index <dir>`, skip unchanged files, delete stale chunks/graph edges for modified/removed files, and re-index only deltas.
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

## 2. Tier 2 — Local GraphRAG (Multi-Hop & Global Synthesis on SQLite)
Best for cross-document relationship queries, codebase impact analysis, and dataset-wide summaries (where top-K chunk similarity misses indirect links):
- **SQLite Knowledge Graph Schema (No Neo4j Needed):**
  - `kg_nodes(id, name, entity_type, description, embedding_blob, source_chunk_ids)`
  - `kg_edges(id, src_id, dst_id, relation_type, weight, evidence_chunk_id)`
  - `kg_communities(id, level, title, summary, node_ids_json)`
- **Graph Construction (`ltn index --graph`):**
  - For source code: extract deterministic AST/call/import edges via `tree-sitter` at `$0` LLM cost.
  - For prose documents: run bounded Tier-1 local LLM extraction (`entity -> relation -> entity`) and cluster densely connected subgraphs (`petgraph` / Leiden-style community detection) to produce hierarchical **Community Summaries**.
- **Two Retrieval Modes (`search_graph`):**
  - **Local Graph Search:** Match seed entities via FTS5/embedding → traverse `1..=2` hops via SQLite `WITH RECURSIVE` CTE (or `petgraph`) → return connected subgraph + backing chunks.
  - **Global Graph Search:** Score and synthesize across `kg_communities` summaries for broad questions (*"What are the main themes/risks across all 200 docs?"*).

## 3. Tier 3 — Agentic RAG (Adaptive Retrieval Router & `/research`)
Sits on top of Tier 1 and Tier 2 as a smart orchestrator. Expose `search_hybrid`, `search_graph`, and unified `search_knowledge`:
1. **Intent Routing:** Classify query and route directly: specific symbol/fact → `Hybrid RAG`; multi-hop relationship or corpus-wide summary → `GraphRAG`; complex open-ended question → combined multi-step loop.
2. **Query Rewrite / Decomposition:** Break multi-part user questions into targeted sub-queries.
3. **Grade Relevance & Self-Correct:** Evaluate whether retrieved evidence answers the question; if coverage is weak, expand via graph neighbors, read full source files, or fall back to web search (bounded by `max_rag_hops`, e.g. 3).
4. **Cite:** Every factual claim must cite exact `file:line`, graph path, or URL sources; refuse to fabricate missing facts.

## 4. Multi-Agent Fleet (`Subagents`, Orca-Style Orchestration & `/swarm`)
Keep Multi-Agent practical, bounded, and deadlock-free:
- **Cross-Model Role Routing & Adversarial Review:**
  - `researcher`: **Read-Only** `ToolRegistry` (`read_file`, `list_files`, `search_knowledge`, web/social pulse). Runs on a fast/cheap model and returns a compact report so Parent's main context stays clean.
  - `builder`: Write/Shell tools scoped to its assigned files or isolated Git Worktree, routed to the strongest coding model.
  - `reviewer`: **Read-Only + Test runner** — intentionally configurable to a **different model family** than `builder` (adversarial review) to avoid single-model confirmation bias.
- **Heterogeneous Fleet & External CLI Worker Adapter (Orca-Style):**
  - Abstract worker execution behind an `AgentWorker` trait supporting both native `ltn-core` subagents and external CLI agents installed on the user's machine (`claude -p`, `codex`, `opencode`) — each isolated in its own **Git Worktree** with `.worktreeinclude`.
- **DAG Coordinator & Parallel Swarm (`/swarm`):**
  - Support both Fan-Out/Map-Reduce and explicit **Task Dependency DAGs** (`JoinSet` + `tokio::sync::Semaphore`, e.g. max 3–4 concurrent workers to avoid overwhelming local Ollama VRAM).
  - Share a single `Arc<BudgetGovernor>` across parent + all child/external workers so parallel execution can never breach token/cost caps.
  - Record `agent_id`, `worker_backend`, and `parent_session_id` on every `flight_log` entry for full traceability.
- **Shared Bot Thread:** Broadcast worker milestones and messages on a shared event channel / SQLite board so the user can monitor live progress and `@mention` a specific worker to steer it mid-flight.
