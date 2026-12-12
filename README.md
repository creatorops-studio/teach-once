# Teach Once — One Memory, Every Coding Agent

**ContextCon (Yugabyte × HackerEarth), Theme 01 — Coding agents & ADLC.**
Teach the standard once. Every coding agent follows it.

A headless Rust MCP server + CLI: every coding agent (planner / coder /
reviewer — Claude, Cursor, Codex, or any MCP client) shares **one memory** of
project standards, lessons from fixed bugs, and decision traces. An agent
learns once; another agent reuses the lesson instead of solving the same bug
twice.

> Status (12/12/2026): prototype v0.4.0 runs fully offline. Registered for
> ContextCon (team "Tuyền's Team", solo). Meko datapack
> `contextcon-shared-memory` exists; the transport swap to the real (free)
> Meko MCP endpoint is pending the MCP key. Demo video, public repo and
> submission are still to come. Submission deadline: **18/01/2027 14:59 VN**
> (17/01/2027 23:59 PT).

## The story in 30 seconds

1. **Session 1 — coder** fixes a production panic (`.unwrap()` on a missing
   config key), then stores the lesson in shared memory.
2. **Session 2 — reviewer**, next day, different PR: searches memory FIRST,
   finds session 1's lesson, and **blocks the buggy PR before it ships**.
3. **Session 3 — codex-cli**, a tool that never saw sessions 1–2, writes a new
   settings importer following the same lesson. Taught once, applied everywhere.

One feature, full lifecycle: **design → code → review → merge** across three
agents on three tools, with a before/after token measurement at every stage.
The reviewer catches a first draft that violates the shared standard, so the
video shows memory *preventing* a bug — not just recalling a lesson.

## Build & run

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd prototype
cargo build --release
cargo test --release            # 9 unit tests
./target/release/teach-once lifecycle        # 1 feature: design -> code -> review -> merge
./target/release/teach-once lifecycle all    # both features through the same pipeline
./target/release/teach-once demo             # 3-session story above
./target/release/teach-once bench            # baseline-vs-shared token benchmark (5 tasks)
./target/release/teach-once explain <memory-id>  # why did the agent do that?
./target/release/teach-once trace [agent]    # full decision trace, grouped by agent
./target/release/teach-once mcp              # MCP server on stdio (JSON-RPC 2.0)
./record-demo.sh                             # one-take run for the demo video
```

`TEACH_ONCE_DATAPACK=<dir>` overrides the datapack location (default `./datapack`).
Rust, std-only, 0 dependencies, 100% offline — no LLM calls, no network, no cost.

## Measured numbers (local prototype, 12/12/2026)

Same token estimator (`chars/4`) for baseline and shared-memory runs, so the
saving ratio is apples-to-apples. Baseline = stuff the whole standards doc +
all past fixes into the prompt. Shared = `context_search` first, send only the
retrieved slice. Quality gate = relevant memory retrieved on every task.

| Run | Baseline | Shared | Saving | Quality |
|---|---|---|---|---|
| `lifecycle all`, 2 features (atomic-config-save + secret-safe-logging), fresh datapack | 8,085 | 2,984 | **63.1%** | gates 3/3 × 2 |
| `lifecycle`, atomic-config-save, recorded take | 3,708 | 1,484 | **60.0%** | gates 3/3 |
| `lifecycle`, atomic-config-save, fuller datapack | 3,904 | 1,507 | **61.4%** | gates 3/3 |
| `bench`, 5 tasks, full datapack | 5,685 | 1,966 | **65.4%** | 5/5 |
| `bench`, 5 tasks, clean 5-standard datapack | 4,850 | 1,824 | **62.4%** | 5/5 |

The saving grows as memory grows, because the stuff-everything baseline grows
with it. Full outputs: `lifecycle-all-output.txt`, `bench-output.txt`,
`trace-output.txt`, `prototype/datapack-v040/`.

## How it maps to Meko

| Meko concept | This prototype |
|---|---|
| One MCP endpoint per project | `teach-once mcp` on stdio (JSON-RPC 2.0, Content-Length framing) |
| `context_search` | `search` (keyword-overlap stand-in for relevance-scored retrieval) |
| `memory` (private → shared) | `memory.jsonl` records with `scope: shared` |
| `knowledge` | seeded `standards` records (`init`) |
| `traces` | `traces.jsonl` + `trace_list` tool + CLI `explain` / `trace` |
| `artifacts` (versioned outputs) | `datapack/artifacts/` (e.g. `FEATURE-atomic-config-save.md`) |
| One governed datapack per project | `datapack/` directory (`TEACH_ONCE_DATAPACK` override) |

Tool names are intentionally identical to Meko's, so the swap is a transport
change only — same tools, same record shape, same demo/bench. See `MEKO-PLAN.md`.

## Honest scope

All numbers above are measured on the LOCAL datapack stand-in (keyword
retrieval + `chars/4` token estimate), not on Meko yet. The Meko datapack
already exists; the transport swap re-runs the same `bench`/`lifecycle`
harness unchanged, and the numbers will be replaced by Meko-measured ones.

## Files

- `prototype/` — the Rust project (`src/main.rs` is everything: CLI + MCP
  server + store + bench + lifecycle).
- `DESIGN.md` — idea, why theme 01, architecture, measured numbers, roadmap.
- `MEKO-PLAN.md` — Meko integration plan (transport swap, re-measurement).
- `VIDEO-SCRIPT.md` — demo video script (<5 min).
- `PRESENTATION.md` / `presentation.html` — 10-slide deck.
- `REPORT.md` — progress log (Vietnamese).
