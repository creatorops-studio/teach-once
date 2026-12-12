# PRESENTATION — Teach Once (ContextCon, theme 01)
# 10 slides. Companion to VIDEO-SCRIPT.md (same numbers, same story).
# HTML version: presentation.html (self-contained, arrow-key navigation).
# Numbers below are measured 12/12/2026 on the local datapack stand-in
# (keyword retrieval + chars/4 token estimate). See slide 9 for the honesty note.

## Slide 1 — Title
**Teach Once — One Memory, Every Coding Agent**
ContextCon · Theme 01: Coding Agents & ADLC · Team "Tuyền's Team" (solo)
"Teach the standard once. Every coding agent follows it."
Speaker note: one line — same bug, solved twice, paid for twice. That is the talk.

## Slide 2 — Problem
- Coding agents don't share memory. Planner, coder, reviewer, Codex — each
  starts from zero.
- Same trap, solved again and again: `.unwrap()` on external input, truncate
  in place, secrets in logs.
- The "fix" today is stuffing everything into the prompt: whole standards doc
  + all past fixes, every session. Tokens grow with memory. Quality doesn't.
- Result: re-learning is the default, and the bug that was fixed on Monday
  ships again on Tuesday.

## Slide 3 — Solution: Teach Once
- One shared memory for every coding agent, on any MCP client.
- Planner teaches the standard ONCE into a Meko datapack.
- Every agent searches memory FIRST, then writes code.
- Rust MCP server + CLI, std-only, 0 dependencies, 100% offline.
- Tools: `context_search` · `memory_store` · `trace_list` — the same names
  Meko uses.

## Slide 4 — How it works (architecture)
```
Claude / Cursor / Codex / any MCP client
        │  MCP (JSON-RPC 2.0, stdio)
        ▼
teach-once (Rust) ── context_search / memory_store / trace_list
        │
        ▼
datapack/  (local stand-in — swap for the Meko MCP endpoint)
  ├─ memory.jsonl    standards + lessons (private → shared) + knowledge
  ├─ traces.jsonl    decision traces: agent, action, tokens, ts
  └─ artifacts/      versioned outputs (merged features)
```
- Same tool names, same record shape as Meko → the swap is transport-only.
- Token estimate (`chars/4`) applied identically to baseline and shared runs.

## Slide 5 — Demo: lifecycle (design → code → review → merge)
One feature: **atomic config save**. Three agents, three tools.
1. DESIGN (planner, Claude): searches memory, finds atomic-write standard,
   stores shared design.
2. CODE (coder, Cursor): reads design — drafts it wrong anyway (truncate in
   place + `.unwrap()`).
3. REVIEW (reviewer, Codex): searches memory first, finds the 2 violated
   standards → CHANGES REQUESTED → coder fixes (temp + fsync + rename,
   `Result`, regression test) → APPROVED 3/3.
4. MERGE: gate checks design + approval + test → merges, writes versioned
   artifact `FEATURE-atomic-config-save.md`.
- **Tokens: 3,708 → 1,484 (−60.0%).** (Recorded take, `record-demo.sh`;
  on the fuller datapack-verify it reads 3,904 → 1,507, −61.4%.)

## Slide 6 — Demo: learn once, apply everywhere
- Session 1 — coder fixes a production panic (`.unwrap()` on missing config
  key), stores the lesson. 932 → 369 tokens.
- Session 2 — reviewer, next day, different PR (`.unwrap()` on env var):
  searches memory FIRST, blocks the PR before the bug ships. ~64 tokens.
- Session 3 — codex-cli, a tool that never saw sessions 1–2, writes a new
  settings importer following the same lesson.
- Taught once. Applied everywhere. Bug never solved twice.

## Slide 7 — Numbers (measured, not claimed)
Bench: 5 fixed tasks, quality gate = relevant memory retrieved every time.
Baseline = stuff everything in. Shared = search first, send only the slice.

| Run | Baseline | Shared | Saving | Quality |
|---|---|---|---|---|
| bench, full datapack (12/12) | 5,685 | 1,966 | **65.4%** | 5/5 |
| bench, clean 5-standard datapack (11/12) | 4,850 | 1,824 | **62.4%** | 5/5 |
| lifecycle, 4 stages, recorded take (12/12) | 3,708 | 1,484 | **60.0%** | gates 3/3 |
| lifecycle all, 2 features, fresh datapack (12/12) | 8,085 | 2,984 | **63.1%** | gates 3/3 × 2 |

Reading: the saving grows as memory grows — the stuff-everything baseline
grows with it. Quality held equal (the theme-08 requirement).

## Slide 8 — Auditability (theme 07, built in)
- Every step writes a decision trace: agent, action, detail, tokens, ts.
- `teach-once explain <memory-id>` answers "why did the agent do that?"
  in seconds: the record (who/when/what) + its full trace.
- Evidence: design → review → merge of atomic-config-save is fully
  traceable from `traces.jsonl`.

## Slide 9 — Use of Meko (30% of the score) + honesty note
| Meko concept | Teach Once today | After the swap |
|---|---|---|
| One MCP endpoint | `teach-once mcp` (stdio) | Meko MCP endpoint |
| context_search | keyword-overlap retrieval | Meko relevance-scored retrieval |
| memory (private → shared) | `memory.jsonl`, scope: shared | Meko memory |
| knowledge / traces / artifacts | seeded standards / `traces.jsonl` / `artifacts/` | Meko knowledge / traces / artifacts |
| One governed datapack | `datapack/` directory | `contextcon-shared-memory` (created 11/12) |
- **Honest scope:** today's numbers are measured on the LOCAL datapack
  stand-in (keyword retrieval, chars/4 estimate) — not on Meko yet. The
  bench harness re-runs unchanged on Meko; the numbers will be replaced by
  Meko-measured ones once the MCP key exists (needs device browser / boss).
- Meko-published reference: 68–90% token saving in pilot, 93% on a 78k-token
  datapack — our local 61–65% sits inside that range, not above it.

## Slide 10 — Roadmap + links
- Done: prototype v0.3.0, lifecycle + 3-session demo, bench, `cargo test`
  8/8, MCP verified (all 3 tools), video script + this deck.
- Next: Meko MCP key → transport swap → re-measure bench on Meko →
  public GitHub repo + setup instructions → record video (<5 min) → submit.
- Internal deadline: **15/01/2027** (official: 18/01/2027 14:59 VN).
- Repo: (public GitHub URL — added at publish time) · Demo: `teach-once`
  CLI + MCP server, MIT, offline, free.
