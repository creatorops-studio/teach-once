# VIDEO SCRIPT — Teach Once (ContextCon, theme 01)
# Target: 4:30 / hard limit 5:00. English narration (international judging).
# Format: terminal screencast + voiceover. One take via `prototype/record-demo.sh`
# (fresh datapack, exact commands below). No LLM, no network, no cost.
# Honesty line (say it on camera, §7): numbers are measured on the LOCAL
# datapack stand-in for Meko (keyword retrieval + chars/4 token estimate);
# the Meko swap is transport-only and the bench harness re-runs unchanged.

## 0:00–0:20 — HOOK (terminal: blank prompt; on-screen text: "The same bug. Solved twice.")
> "Every coding team has lived this: one agent fixes a crash on Monday.
> On Tuesday, a different agent — different tool, different file — hits the
> exact same trap, and solves it all over again. Same bug. Paid for twice."

## 0:20–0:50 — PROBLEM → SOLUTION (on-screen: architecture diagram from PRESENTATION.md §4)
> "Teach Once is one shared memory for every coding agent. A planner teaches
> the standard once — into a Meko datapack — and every agent, on any tool,
> reads it before it writes a line. This is a Rust MCP server, zero
> dependencies, fully offline. Three tools: context_search, memory_store,
> trace_list — the same names Meko uses, so swapping in the real Meko
> endpoint changes the transport, not the demo."

## 0:50–1:50 — DEMO 1: LIFECYCLE, design → code → review → merge (run: `teach-once lifecycle`)
> "One feature, end to end. Atomic config save. Stage one, design: the
> planner on Claude searches memory first, finds the atomic-write standard,
> and stores the design. Stage two, code: the coder on Cursor reads that
> design — and still drafts it wrong: truncate in place, unwrap on the lock.
> Stage three, review: a reviewer on Codex, a different tool, searches
> memory first, finds the two violated standards, and sends it back — changes
> requested. The coder fixes it: temp file, fsync, rename, Result, regression
> test. Review approves, three out of three checks. Stage four, merge: the
> gate verifies design present, review approved, test present — then merges
> and writes the versioned artifact. [pause, show artifact file]
> Four stages, three agents, three tools — one memory, zero re-teaching.
> Tokens: 3,708 baseline, 1,484 with shared memory — 60.0% saved."

## 1:50–2:50 — DEMO 2: LEARN ONCE, APPLY EVERYWHERE (run: `teach-once demo`)
> "Same memory, second story. Session one: a coder fixes a production panic
> — unwrap on a missing config key — and stores the lesson. Session two, next
> day: a reviewer checks a new PR that unwraps an env var. It searches memory
> FIRST, finds yesterday's lesson, and blocks the PR before the bug ships.
> Session three: a third agent, on codex-cli, a tool that never saw sessions
> one or two, writes a new settings importer — and still follows the lesson.
> Taught once. Applied everywhere. Session one: 932 tokens down to 369.
> Session two: about 64, versus 932 stuffing everything in."

## 2:50–3:30 — NUMBERS (run: `teach-once bench`; on-screen: table)
> "Measured, not claimed. Five fixed tasks, same quality gate — the relevant
> memory must be retrieved every time. Baseline: stuff the whole standards
> doc and every past fix into the prompt. Shared memory: search first, send
> only the retrieved slice. Baseline 5,685 tokens. Shared memory 1,966.
> 65.4% saved, quality five out of five. On the clean five-standard datapack
> the same bench reads 4,850 versus 1,824 — 62.4%. The saving grows as memory
> grows, because the stuff-everything baseline grows with it."

## 3:30–4:00 — AUDITABILITY (run: `teach-once explain <design-id>`; on-screen: trace lines)
> "And when anyone asks — why did the agent do that? — one command answers
> it. Every step writes a decision trace: who, what, tokens, when. The
> design, the review, the merge — all traceable in seconds. That is the
> audit trail theme 07 asks for, built into theme 01."

## 4:00–4:30 — MEKO + CLOSE (on-screen: Meko mapping table, PRESENTATION.md §9)
> "Under the hood this prototype runs on a local datapack with the exact
> same shape as Meko: one endpoint, context_search, memory, knowledge,
> traces, artifacts. The real Meko datapack for this project already exists —
> contextcon-shared-memory — and the swap is a transport change; the tools,
> the demo and the bench run unchanged, and the numbers get re-measured on
> Meko for real. Teach Once: teach the standard once. Every coding agent
> follows it."
> [End card: repo URL + "Teach Once — ContextCon theme 01"]

## Shot list / commands (exact order, fresh datapack)
1. `export TEACH_ONCE_DATAPACK=$PWD/datapack-video` (or just run `./record-demo.sh`)
2. `./target/release/teach-once lifecycle`   (§0:50–1:50)
3. `./target/release/teach-once demo`        (§1:50–2:50)
4. `./target/release/teach-once bench`       (§2:50–3:30)
5. `./target/release/teach-once explain <design-id from lifecycle output>` (§3:30–4:00)
6. Show `datapack-video/artifacts/FEATURE-atomic-config-save.md` (§1:50 + end card)

## Recording notes (for the parent agent / device browser)
- **Recording itself needs a screen capture — subagent cannot do it.**
  Whoever records: run `./record-demo.sh` from `prototype/` in a maximised
  terminal (font ≥ 16pt), capture terminal + voiceover per the script above.
- Keep the Meko API key (when created) OUT of the terminal, the repo and the
  video — env var only. The prototype never prints secrets.
- If the take runs long, cut §2:50 narration to the one-line version:
  "Five tasks, 5,685 down to 1,966 tokens — 65.4% saved, quality 5/5."
- Total word count ≈ 640 words ≈ 4:15 at 150 wpm, leaving ~45s for pauses
  and the end card. Do NOT add a fifth demo section — it will breach 5:00.
