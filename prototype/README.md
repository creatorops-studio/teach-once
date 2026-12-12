# teach-once — prototype (ContextCon, theme 01)

One shared memory for every coding agent. Rust, std-only (0 dependencies),
100% offline. Mirrors the Meko interface shape (single MCP endpoint,
`context_search` / `memory` / `knowledge` / `traces` / `artifacts`, one
`datapack` per project) so the local datapack can later be swapped for the
real (free) Meko MCP endpoint without changing tools or the demo.

## Build & run

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release
cargo test --release            # 9 unit tests
./target/release/teach-once lifecycle  # 1 feature design -> code -> review -> merge (theme 01 brief)
./target/release/teach-once lifecycle all  # both features, same pipeline (v0.4.0)
./target/release/teach-once lifecycle secret-safe-logging  # 2nd feature only
./target/release/teach-once demo       # 3-session story: learn once, reuse forever (coder → reviewer → codex-cli)
./target/release/teach-once bench      # baseline-vs-shared token benchmark (5 tasks)
./target/release/teach-once explain <memory-id>  # why did the agent do that? (theme 07)
./target/release/teach-once trace [agent]  # full decision trace, grouped by agent (theme 07, v0.4.0)
./target/release/teach-once search "unwrap panic"
./target/release/teach-once store coder memory shared "LESSON: ..."
./target/release/teach-once mcp        # MCP server on stdio (JSON-RPC 2.0)
./record-demo.sh                       # one-take run of lifecycle+demo+bench+explain (video)
```

`TEACH_ONCE_DATAPACK=<dir>` overrides the datapack location (default `./datapack`).

## Verified results (12/12/2026, local prototype, fresh datapack)

- `lifecycle` (v0.3.0, re-verified v0.4.0): feature **atomic-config-save** through design
  (planner, Claude) → code (coder, Cursor — draft v1 violates the standard)
  → review (reviewer, Codex — CHANGES REQUESTED, then APPROVED 3/3)
  → merge (gate: design + approval + test → versioned artifact
  `artifacts/FEATURE-atomic-config-save.md`). Recorded take (`record-demo.sh`,
  lifecycle first on a fresh datapack): **3,708 → 1,484 tokens, 60.0% saved**;
  on the fuller datapack-verify (demo already run) the same command reads
  3,904 → 1,507 (61.4%) — the number is datapack-state dependent, both runs
  are kept as evidence. Full output: `../lifecycle-output.txt` (v0.3.0) /
  `../record-demo-output.txt` (v0.4.0 re-run), `datapack-verify/lifecycle-result.json`.
- `lifecycle all` (v0.4.0, new): a **second feature, secret-safe-logging**, runs
  through the same 4-stage pipeline (draft v1 logs a raw `api_key`; reviewer
  retrieves the no-secrets standard and requests changes; fix redacts +
  regression test `test_no_secret_in_logs`; merge gates 3/3). Merge gates are
  now checked by **record id** (design + approval verdict) + the feature's own
  test name, so one feature's approval cannot open another's gate. Fresh
  datapack: feature 1 **3,708 → 1,484 (60.0%)**, feature 2 **4,377 → 1,500
  (65.7%)**, combined **8,085 → 2,984 (63.1%)**, both merged, 2 artifacts.
  Full output: `../lifecycle-all-output.txt`, `datapack-v040/`.
- `trace [agent]` (v0.4.0, new): full decision trace grouped by agent (theme 07
  audit story in one command). On the v0.4.0 datapack: planner 2, coder 4,
  reviewer 4, merger 2 actions. Full output: `../trace-output.txt`.
- `demo`: session 1: 932 → 369 tokens; session 2 reviewer reuses the lesson
  and blocks the buggy PR before it ships (~64 tokens vs ~932 stuffing).
  **Session 3:** a third agent on a different tool (`codex-cli`)
  reuses the same lesson for a new file — learn once, apply everywhere.
- `explain <memory-id>`: prints the lesson (who/when/what) + its decision
  trace — answers "why did the agent do that?" in seconds (theme 07 evidence).
- `bench`: baseline 5685 tokens vs shared-memory 1966 tokens → **65.4% saved**,
  quality gate **5/5** (relevant memory retrieved on every task) on the full
  datapack; on the clean 5-standard datapack the same bench reads 4850 →
  1824 (**62.4%**, 11/12). The saving grows as memory grows, because the
  stuff-everything baseline grows with it.
  Full output: `../bench-output.txt`, `datapack-verify/bench-result.json`.
- `mcp`: `initialize`, `tools/list` (context_search, memory_store, trace_list),
  `tools/call` for all three — verified with a Python JSON-RPC client using
  standard spaced JSON. Two real bugs found & fixed during testing:
  (1) the JSON field parser did not tolerate whitespace after `:` (11/12);
  (2) `context_search` returned malformed JSON — the hits array was embedded
  unescaped inside the outer `"text"` string (12/12, caught by re-test);
  (3) `field()` decoded `\n` as literal `n` instead of newline (12/12,
  caught by the new `cargo test` round-trip test).
- `cargo test --release`: **9/9 passed** (token estimator, JSON field
  parser incl. whitespace/escapes, artifact builder, feature-spec scoping).

## Honest scope

All numbers above are measured on the LOCAL datapack stand-in (keyword
retrieval + `chars/4` token estimate), not on Meko yet. The Meko datapack
`contextcon-shared-memory` already exists; the transport swap (see
`../MEKO-PLAN.md`) re-runs the same `bench`/`lifecycle` harness unchanged,
and the numbers will be replaced by Meko-measured ones.

## Files

- `src/main.rs` — everything (CLI + MCP server + store + bench + lifecycle), std-only.
- `datapack/` — original local datapack (11/12 runs).
- `datapack-verify/` — fresh 12/12 verification run (demo + lifecycle + bench).
- `datapack-v040/` — fresh 12/12 v0.4.0 verification run (`lifecycle all` + demo + bench + trace).
- `record-demo.sh` — one-take demo runner for the video.
