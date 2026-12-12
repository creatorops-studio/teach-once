# MEKO INTEGRATION PLAN — Teach Once (ContextCon, theme 01)

- Date: 11/12/2026. Status: **plan only — no Meko account yet** (HackerEarth + Meko signup is queued for the device browser; do not self-register).
- Goal: swap the local datapack transport for the real (free) Meko MCP endpoint, then re-measure the 62.4% token saving on Meko for real.

## 1. What the prototype already mirrors (no change needed)

| Meko concept (official) | Prototype equivalent today |
|---|---|
| One MCP endpoint per project | `teach-once mcp` on stdio (JSON-RPC 2.0, Content-Length framing) |
| `context_search` | `search` (keyword-overlap stand-in for Meko relevance-scored retrieval) |
| `memory` (private → shared) | `memory.jsonl` records with `scope: shared` |
| `knowledge` | seeded `standards` records (`init`) |
| `traces` | `traces.jsonl` + `trace_list` tool + CLI `explain <id>` |
| `artifacts` (versioned outputs) | `datapack/artifacts/` dir (created by `init`) |
| One governed datapack per project | `datapack/` directory (`TEACH_ONCE_DATAPACK` override) |

Tool names are intentionally identical to Meko's, so the swap is a transport change only — same tools, same record shape, same demo/bench.

## 2. Steps once the free Meko account exists

1. **Sign up:** https://cloud.mekodata.ai/signup (free for contestants) → create first datapack for project "Teach Once".
2. **Get the MCP endpoint + key:** from Meko dashboard; configure the MCP client (Claude / Cursor / Codex) to point at it. Keep the key out of the repo, logs and video (env var only).
3. **Transport swap in `teach-once`:** add a `MEKO_MCP_URL` + `MEKO_API_KEY` env path that forwards `context_search` / `memory_store` / `trace_list` to the Meko endpoint instead of the local jsonl files. Keep the local datapack as offline fallback (`--offline` flag) so the demo still runs without network.
4. **Seed the real datapack:** run `init` against Meko (5 standards records), then run the demo story end-to-end through Meko: coder stores the lesson via MCP, reviewer + codex-cli retrieve it via MCP in fresh sessions.
5. **Re-measure (the number that matters):** run `bench` twice with identical tasks — (a) baseline: stuff full standards + all lessons (no Meko), (b) with Meko: `context_search` first, send only the retrieved slice. Record: baseline tokens, Meko tokens, saving %, quality gate 5/5. **The 62.4% local figure (4850 → 1824 tokens) must be replaced by the Meko-measured figure in REPORT.md and the submission docs.**
6. **Decision-trace story for judging (30% Use of Meko + theme 07 evidence):** export one `explain <id>` trace showing coder → reviewer → codex-cli reuse, and include it in the repo README + video.
7. **Repo + video:** public GitHub repo with setup instructions (Meko endpoint config, offline fallback), demo video < 5 min, submit before internal deadline 15/01/2027 (official 18/01/2027 14:59 VN).

## 3. Risks / open questions

- Meko free-tier limits (credits/requests) are unknown until signup — if credits run low, request more via the Meko Discord channel (official route on the ContextCon page).
- Meko retrieval is relevance-scored, not keyword overlap: the local 62.4% may move up or down. If a bench task fails retrieval on Meko, tune the lesson wording (add the exact keywords the second agent will search) — do not tune the bench tasks to fit the tool.
- `explain` currently reads local jsonl; the Meko version must read traces back through the Meko `traces` API — same output format, different source.

## 4. Theme 01 brief (read 11/12/2026, full text)

Source: official HackerEarth page (via mirror write-up at https://blog.himanshu.men/blog/30-11-2026_contextcon-copy/ — the "Read the full brief" link on the official page is JS-gated; the full rules text still needs a device-browser read at registration time).
- Theme 01 "Coding Agents and ADLC — One Memory, Every Coding Agent". Goal: "Teach the standard once. Every coding agent follows it."
- Four sub-requirements: **Codify the project** (standards as shared memory — done, `init`) · **Work across tools** (coder/reviewer/codex-cli are different tools — done, demo session 3 added 11/12) · **Learn once, apply everywhere** (one lesson reused in 3 sessions — done) · **Run the lifecycle** (init → fix → review → new feature, full trace — done, `explain`).
- Scoring: Use of Meko 30% · Impact 25% · Technical execution 20% · Innovation 15% · Presentation 10%.
- Submission: demo video < 5 min + public GitHub repo + optional docs with measured token/relevance numbers.
