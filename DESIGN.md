# ContextCon — Thiết kế: "Teach Once" (Dạy một lần, mọi agent đều nhớ)

## Ý tưởng đã chọn

**Theme chính: 01 — Coding agents and ADLC: "One Memory, Every Coding Agent"**
(Tiêu đề brief: *Teach the standard once. Every coding agent follows it.*)

**Tên sản phẩm: Teach Once** — một MCP server + CLI headless bằng Rust cho coding
agent: mọi agent (planner / coder / reviewer, chạy bằng Claude, Cursor, Codex hay
bất kỳ MCP client nào) chia sẻ **một bộ nhớ chung** về chuẩn code, bài học từ bug
đã sửa, và decision trace. Agent học một lần, agent khác tái dùng — không bao giờ
giải cùng một bug hai lần.

**Bằng chứng phụ (không phải theme thứ hai): đo token efficiency kiểu theme 08**
— baseline "nhồi toàn bộ chuẩn + lịch sử vào prompt" so với "context_search rồi
chỉ gửi lát cắt liên quan", chất lượng giữ nguyên. Đây là số liệu nộp kèm để
chấm điểm Use of Meko / Impact, không đăng ký theme 08.

## Vì sao chọn theme 01 (lý do, khớp thế mạnh của boss)

1. **Khớp đúng thế mạnh sẵn có:** boss đã có ban Phần mềm AI chuyên Rust CLI/MCP
   headless cho AI dùng (20 app free), chuẩn "offline hoàn toàn, chỉ license check
   online", token benchmark từng ý tưởng, chống REA. Teach Once là đúng ngách đó.
2. **Khớp đúng vấn đề của giải:** Meko = một MCP endpoint, một datapack chung cho
   mọi agent — Teach Once là lớp ứng dụng demo trực tiếp giá trị đó trên coding agent.
3. **Demo được, đo được:** câu chuyện "session 1 học bài học, session 2 agent khác
   tái dùng và chặn bug trước khi ship" quay video <5 phút rất rõ; số token đo được
   bằng benchmark cố định, không cần LLM thật (không tốn tiền).
4. **Tránh theme rủi ro:** 03 fraud / 05 finance / 06 medical cần dữ liệu nhạy cảm
   hoặc domain sâu; 04 marketing không phải thế mạnh; 07 auditability thuần trình
   bày, khó thắng giải lớn một mình — nhưng trace audit được đưa vào làm bằng chứng
   phụ cho theme 01.
5. **Chấm điểm thuận lợi:** Use of Meko 30% (dùng đủ 6 phần context: conversations,
   memory, knowledge, artifacts, traces + Postgres trong context), Impact 25%
   (bug thật của coding agent), Technical 20% (Rust, MCP thật, test được).

## Kiến trúc

```
Claude / Cursor / Codex / any MCP client
        │  MCP (JSON-RPC 2.0, stdio, Content-Length framing)
        ▼
teach-once (Rust, std-only, 0 dependency) ── tools:
  ├─ context_search   relevance-ranked retrieval (Meko: context_search)
  ├─ memory_store     private → shared memory (Meko: memory)
  ├─ trace_list       decision traces (Meko: traces)
  └─ CLI: init / store / search / demo / lifecycle [feature|all] / trace [agent] / explain / bench
        │
        ▼
datapack/  (bản local, thay bằng Meko MCP endpoint khi có tài khoản free)
  ├─ memory.jsonl     standards + lessons (private/shared) + knowledge
  ├─ traces.jsonl     decision traces: agent, action, tokens, ts
  ├─ artifacts/       versioned outputs (theo Meko: artifacts)
  └─ bench-result.json
```

**Nguyên tắc thiết kế:**
- Offline hoàn toàn ở prototype: không gọi LLM, không gọi mạng, 0 dependency
  (chỉ std) → build được ở mọi máy, không tốn tiền.
- Cùng tên tool, cùng shape record với Meko (context_search / memory / knowledge /
  traces / artifacts / datapack) → khi có tài khoản Meko free, chỉ đổi transport
  (local datapack → Meko MCP endpoint), không đổi kiến trúc hay demo.
- Đo token bằng một hàm duy nhất (`chars/4`, ước lượng chuẩn) áp cho CẢ baseline
  lẫn shared-memory → tỉ lệ tiết kiệm là apples-to-apples, không thiên vị.
- Anti-REA theo chuẩn của boss: `strip symbols, lto="fat", codegen-units=1`,
  không nhúng secret vào binary (Cargo.toml đã set profile release).

## 3 agent trong demo (kịch bản video <5 phút)

1. **Session 1 — coder:** sửa crash panic do `.unwrap()` trên config thiếu key.
   Tìm trong memory trước → thấy chuẩn "không unwrap ở production" → sửa bằng
   `Result` + default + regression test → **lưu bài học vào shared memory**.
2. **Session 2 — reviewer (agent khác, ngày khác):** review PR mới dùng
   `.unwrap()` trên env var → search memory trước → **tìm thấy bài học của
   session 1 → chặn PR trước khi bug kịp ship**. Bug không bao giờ được giải 2 lần.
3. **Bằng chứng trace:** mọi bước ghi `traces.jsonl` (agent, action, tokens, ts)
   → trả lời "why did the agent do that?" trong <2 phút (bằng chứng theme 07).

## Số liệu đo được (prototype local, 11/12/2026)

Benchmark cố định 5 task, cùng quality gate (retrieval phải trả về memory liên quan):

| Task | Baseline (nhồi hết) | Shared memory | Kết quả |
|---|---|---|---|
| fix unwrap in config loader | 969 | 407 | PASS |
| review PR with expect() on file read | 971 | 381 | PASS |
| add atomic write to exporter | 969 | 329 | PASS |
| fix secret leaked into log line | 970 | 330 | PASS |
| add regression test for retry logic | 971 | 377 | PASS |
| **Tổng** | **4850** | **1824** | **tiết kiệm 62,4%, quality 5/5** |

Demo 2 session: session 1: 932 → 369 token; session 2: ~64 token (vs ~932 khi nhồi).
Lưu ý trung thực: đây là số đo trên retrieval keyword + ước lượng token chars/4,
chưa phải số đo Meko thật. Số Meko thật (68–90% theo pilot của Yugabyte, 93% trên
datapack 78k token theo briefing 10/2026) sẽ đo lại khi có tài khoản Meko free —
benchmark harness đã viết sẵn để chạy lại y hệt trên Meko.

**v0.4.0 (12/12/2026):** lifecycle giờ chạy được **2 feature** qua cùng 1 pipeline
(`lifecycle all`: atomic-config-save + secret-safe-logging, 8085 → 2984 token,
63,1%, cả 2 merge, gates 3/3); gate merge kiểm bằng record id nên approval của
feature này không mở được gate feature kia. Lệnh mới `trace [agent]` in toàn bộ
decision trace nhóm theo agent (bằng chứng theme 07 trong 1 lệnh). Số lifecycle
trong take quay thật (`record-demo.sh`, lifecycle chạy đầu trên datapack fresh)
là 3708 → 1484 (60,0%) — số 3904 → 1507 (61,4%) ghi ở bản v0.3.0 là số trên
datapack-verify đã chạy demo trước; cả 2 số đều giữ, ghi rõ điều kiện.

## Lộ trình tới nộp bài (cần boss quyết / cần tài khoản)

1. ~~Prototype offline + bench (xong 11/12)~~
2. **Boss: đăng ký HackerEarth + tạo tài khoản Meko free** (cần tên, email, company,
   LinkedIn, GitHub; chưa làm — cần boss, subagent không đăng ký).
3. Đọc full brief theme 01 (link "Read the full brief" trên trang chính — cần
   trình duyệt/mở link, subagent chỉ fetch được trang chính).
4. Đổi transport local datapack → Meko MCP endpoint (giữ nguyên tên tool/demo);
   chạy lại `bench` trên Meko, ghi số thật vào docs.
5. ~~Thêm test tự động (`cargo test`), README + setup instructions cho repo public.~~
   XONG 12/12 (v0.3.0): `cargo test` 8/8 PASS + README cập nhật; repo public
   (tạo/push) vẫn chờ main chat.
6. ~~Quay demo video <5 phút (kịch bản: demo 2 session + bench + trace).~~
   Kịch bản + runner XONG 12/12 (`VIDEO-SCRIPT.md`, 4:30, + `record-demo.sh`
   đã chạy thử OK); việc quay màn hình chờ main chat/device browser.
7. Nộp trước **18/01/2027 14:59 VN** (17/01 23:59 PT). Nên nộp sớm 2–3 ngày
   (mốc nội bộ đề xuất: 15/01/2027) vì còn phụ thuộc tài khoản + video.
