# REPORT — ContextCon (Yugabyte × HackerEarth) — $10.000

- Link chính thức: https://www.hackerearth.com/lp/challenges/contextcon
- Cập nhật: 12/12/2026 (v0.4.0: lifecycle feature thứ 2 + `lifecycle all` + lệnh `trace` + sửa số lifecycle trong video script/presentation cho khớp take quay thật)
- Trạng thái: **đã đăng ký (team "Tuyền's Team", solo) + prototype v0.4.0 chạy được
  với 2 feature lifecycle + trace audit**; chưa swap Meko, chưa quay video, chưa nộp.

## 1. Yêu cầu đã kiểm chứng (từ trang chính thức)

| Hạng mục | Kết quả kiểm chứng |
|---|---|
| Giải thưởng | **Tổng $10.000, 5 giải, mở cho mọi theme, solo = team**: Grand prize $4.000 (best overall build — agents that learn, share and improve over time) · Runner-up $2.500 · Second runner-up $1.500 · Best use of shared memory $1.000 (agents that build on each other's learning, with a clear decision-trace story) · People's choice $1.000 |
| Hạn nộp | **17/01/2027 23:59 PT = 18/01/2027 14:59 giờ VN** (đã đổi múi giờ kiểm chứng bằng Python: PT tháng 1 là PST UTC-8 → +15h = 14:59 +07 ngày 18/01). Chấm 18–24/01/2027, Final Demo Day (ngày chưa công bố, online), công bố thắng giải tháng 02/2027 |
| Đăng ký mở | 07/11/2026; build đã bắt đầu |
| Phí | **Miễn phí** — FAQ chính thức: "No. The hackathon is free to enter, and you can start on Meko for free." |
| Điều kiện tham gia | Developer **từ bất kỳ đâu trên thế giới, từ 18 tuổi trở lên** (sinh viên, professional, indie đều được). **Solo hoặc team tối đa 4 người.** Đăng ký cần: tên, email, company, LinkedIn, GitHub |
| Hình thức | **Hoàn toàn online/virtual**, toàn cầu |
| Bắt buộc dùng Meko? | **Có — mọi project phải dùng Meko làm context layer.** Được pair với bất kỳ model và MCP client nào; Claude, Cursor, Codex được hỗ trợ. Meko = một MCP/REST endpoint duy nhất: context_search · memory · knowledge · traces; mỗi project có một **datapack** (mọi context trong một môi trường governed, isolated, chia sẻ cho mọi agent + human). Meko free cho thí sinh |
| Có cho phép AI không? | Trang chính không có điều khoản cấm AI — toàn bộ cuộc thi là **xây app multi-agent AI** (agents + MCP client + LLM bất kỳ); dùng Claude/Cursor/Codex để build là luồng chính thức được nêu. Không tìm thấy quy định "cấm AI hỗ trợ" trên trang chính (cần đọc lại full brief/rules khi đăng ký — xem Blocker) |
| 8 theme | 01 Coding agents & ADLC (One Memory, Every Coding Agent) · 02 Agentic support (Never Solve It Twice) · 03 Agentic fraud detection (Remember the Attacker) · 04 Agentic marketing · 05 Financial planning · 06 Medical record management (synthetic data, governed) · 07 Best auditability (Show Your Work — trả lời "why did the agent do that?" trong 2 phút) · 08 Token efficiency (Do More With Fewer Tokens — đo baseline vs với Meko, giữ chất lượng bằng nhau). 6 domain + 2 open |
| Chấm điểm | **Use of Meko 30%** (dùng đủ các phần context: conversations, memory, learning, knowledge, artifacts, decision tracing; blend Postgres trong context; share/collaborate) · **Impact & usefulness 25%** · **Technical execution 20%** · **Innovation 15%** · **Presentation 10%** |
| Nộp gì | (1) Demo video <5 phút · (2) GitHub repo public/open-source + setup instructions · (3) Documentation (optional): kiến trúc, cách dùng Meko, số liệu token/relevance đã đo |
| Số liệu Meko công bố | 93% fewer tokens (vs datapack 78k token, pilot 68–90%); 45% fewer LLM calls nhờ reuse context; 5+ hệ thống → 1 engine; ~300ms spin up dynamic Postgres context. Nguồn: Meko by YugabyteDB briefing, 10/2026 (ghi trên trang chính) |

## 2. Tiến độ (11/12/2026)

- [x] Kiểm chứng toàn bộ giải/hạn/điều kiện/chấm điểm từ trang chính thức.
- [x] Chọn ý tưởng + thiết kế (xem `DESIGN.md`).
- [x] Prototype Rust offline chạy được: `prototype/` (`teach-once` v0.1.0, std-only,
      0 dependency, không tốn tiền, không cần mạng/LLM).
  - CLI: `init / store / search / demo / bench`; MCP server stdio (JSON-RPC 2.0,
    Content-Length framing) với 3 tools `context_search`, `memory_store`, `trace_list`.
  - `demo`: session 1 coder học bài học từ bug `.unwrap()` → lưu shared memory;
    session 2 reviewer (agent khác) tái dùng bài học, chặn PR lỗi trước khi ship.
    Token: 932 → 369 (session 1); session 2 ~64 vs ~932 khi nhồi.
  - `bench` (5 task cố định, quality gate): baseline **4850** token vs shared-memory
    **1824** token → **tiết kiệm 62,4%, quality 5/5**. Output: `bench-output.txt`,
    `prototype/datapack/bench-result.json`.
  - MCP đã kiểm chứng bằng client JSON-RPC Python (spaced JSON như client thật):
    `initialize`, `tools/list`, `tools/call` cả 3 tool đều trả đúng. Trong lúc test
    đã bắt + sửa 1 bug thật: parser JSON không chịu khoảng trắng sau `:`.
  - Anti-REA theo chuẩn boss đã set trong `Cargo.toml` (`lto="fat"`, `codegen-units=1`).
- [ ] Tài khoản HackerEarth + Meko free (cần boss — không tự đăng ký).
- [x] Đọc full brief theme 01 (11/12/2026, qua bản mirror đầy đủ tại blog.himanshu.men — link "Read the full brief" trên trang chính mở bằng JS nên phần rules chi tiết vẫn cần đọc lại bằng device browser khi đăng ký): theme 01 "One Memory, Every Coding Agent" — Codify the project · Work across tools · Learn once, apply everywhere · Run the lifecycle. Xem `MEKO-PLAN.md` §4.
- [x] Prototype cải tiến theo brief (11/12/2026, v0.2): demo thêm **Session 3** — agent thứ 3 (`codex-cli`, tool khác) tái dùng cùng lesson cho file mới ("learn once, apply everywhere" + "work across tools"); lệnh mới **`explain <memory-id>`** trả lời "why did the agent do that?" (theme 07 evidence). `cargo build --release` OK; demo 3/3 session reuse thành công; `bench` giữ nguyên **4850 → 1824 token, tiết kiệm 62,4%, quality 5/5**; `explain` đã kiểm chứng trả đúng record + trace (đã sửa 1 bug: `ts` số không đọc được bằng field() chuỗi).
- [x] Ghi **Meko integration plan** (`MEKO-PLAN.md`): bảng map prototype ↔ Meko, 7 bước swap transport khi có tài khoản (env `MEKO_MCP_URL`/`MEKO_API_KEY`, giữ local datapack làm offline fallback), đo lại bench trên Meko thật, rủi ro free-tier credits.
- [x] **Tính năng demo theo đúng brief theme-01 (12/12/2026, v0.3.0): lệnh mới `lifecycle`** — 1 feature (atomic-config-save) đi trọn **design → code → review → merge** bằng 3 agent trên 3 tool (planner/Claude → coder/Cursor → reviewer/Codex → merge gate), đo trước/sau từng stage; review bắt draft v1 vi phạm chuẩn (truncate in place + `.unwrap()`) → CHANGES REQUESTED → sửa → APPROVED 3/3 → merge ghi artifact versioned `artifacts/FEATURE-atomic-config-save.md`. **Lifecycle: 3904 → 1507 token, tiết kiệm 61,4%, gates 3/3.** `cargo test --release` **8/8 PASS** (mới). Sửa 2 bug thật do test bắt được: (1) `context_search` MCP trả JSON hỏng (mảng hits nhúng không escape trong chuỗi `"text"`); (2) `field()` giải `\n` thành chữ `n` thay vì newline. MCP kiểm chứng lại: cả 3 tool OK qua client JSON-RPC Python. `bench` chạy lại trên datapack đầy đủ: **5685 → 1966, 65,4%, quality 5/5** (số 62,4% ngày 11/12 là trên datapack 5-standard sạch — cả 2 số đều giữ, ghi rõ điều kiện). Outputs mới: `lifecycle-output.txt`, `demo-output.txt` + `bench-output.txt` (chạy lại fresh 12/12), `prototype/datapack-verify/` (bằng chứng chạy fresh).
- [x] **Video script + presentation (12/12/2026):** `VIDEO-SCRIPT.md` (kịch bản <5 phút, mục tiêu 4:30, ~640 từ, lời thoại tiếng Anh + shot list + lệnh chính xác) + `PRESENTATION.md` (10 slide) + `presentation.html` (deck tự chứa, bấm phím mũi tên để chuyển slide, đã kiểm chứng parse OK, 10 slide) + `prototype/record-demo.sh` (chạy 1 take lifecycle+demo+bench+explain trên datapack fresh — đã chạy thử exit 0, artifact ghi đúng).
- [x] **Lifecycle feature thứ 2 + `lifecycle all` + lệnh `trace` (12/12/2026, v0.4.0):** `lifecycle` tách thành `FeatureSpec` dùng chung 1 flow 4 stage; feature mới **secret-safe-logging** (draft v1 log raw `api_key` → reviewer tìm đúng chuẩn no-secrets → CHANGES REQUESTED → fix redact + test `test_no_secret_in_logs` → APPROVED 3/3 → merge). `lifecycle all` chạy cả 2 feature trên 1 datapack: **8085 → 2984 token, 63,1%** (feature 1: 3708 → 1484, 60,0%; feature 2: 4377 → 1500, 65,7%), cả 2 merge, 2 artifact. Gate merge giờ kiểm bằng **record id** (design + verdict APPROVED) + tên test riêng từng feature nên approval của feature này không mở được gate feature kia — đã có test mới `feature_specs_are_distinct_and_scoped`. Lệnh mới **`trace [agent]`**: toàn bộ decision trace nhóm theo agent (planner 2, coder 4, reviewer 4, merger 2 trên datapack v0.4.0) — câu chuyện audit theme 07 trong 1 lệnh. **Back-compat đã kiểm chứng:** `lifecycle` mặc định (1 feature) cho đúng số trước refactor trên datapack fresh (3708 → 1484, 60,0%). Sửa 1 bug thật do kiểm chứng bắt được: ở `lifecycle all`, reviewer của feature 2 ban đầu KHÔNG lấy được chuẩn no-secrets (top-3 toàn design/fix) mà verdict vẫn ghi vi phạm chuẩn đó — đã sửa search query review (`secret logs api key redact no secrets`) để chuẩn này luôn nằm trong hits, kiểm chứng lại cả 2 chế độ (standalone + `all`) đều thấy chuẩn trong output. `cargo test --release` **9/9 PASS** (mới +1). `bench` trên datapack v0.4.0 đầy đủ: **6460 → 2026, 68,6%, quality 5/5** (số tăng vì datapack lớn hơn — baseline nhồi hết tăng theo memory, đúng như ghi chú honest-scope). MCP kiểm chứng lại: `initialize` trả `serverInfo` version 0.4.0, 3 tool OK. `record-demo.sh` chạy lại exit 0, số lifecycle trong take là **3708 → 1484 (60,0%)** — đã sửa VIDEO-SCRIPT.md + PRESENTATION.md từ số cũ 3904 → 1507 (đó là số trên datapack-verify đã chạy demo trước, không phải số take quay thật). Outputs mới: `lifecycle-all-output.txt`, `trace-output.txt`, `prototype/datapack-v040/` (bằng chứng chạy fresh), `README.md` (README gốc cho repo public tương lai), `record-demo-output.txt` (chạy lại v0.4.0).
- [ ] Đổi transport local datapack → Meko MCP endpoint; chạy lại bench lấy số thật.
- [x] **Repo GitHub public (12/12/2026, ~19:50): `creatorops-studio/teach-once`** — https://github.com/creatorops-studio/teach-once, commit `44616df`, 39 file (code v0.4.0 + docs + outputs + datapack evidence). Audit upload-security-audit: test 9/9 PASS, quét secret rg sạch (chỉ còn từ `api_key`/`secret` trong nội dung demo hư cấu của feature secret-safe-logging, không có giá trị thật), không có file .env/pem/key, `.gitignore` mới chặn target/binary/secret; repo mới init nên không có lịch sử git cũ để rò. Kiểm chứng clone sạch: `cargo build --release` OK, `lifecycle all` chạy được, cả 2 feature merge (số trên datapack seed đã commit: 8477 → 3001, 64,6% — khác số REPORT 8085 → 2984 vì datapack seed đã có sẵn record, không phải datapack fresh). Video script đã có sẵn + khớp take quay thật (`VIDEO-SCRIPT.md`, bench 5685 → 1966).
- [ ] README repo public + quay demo video <5 phút + nộp.

## 3. Ý tưởng đã chọn + lý do

**Teach Once — theme 01 (Coding agents & ADLC), MCP server + CLI Rust headless
cho coding agent, một shared memory cho mọi agent.** Chi tiết + lý do chọn trong
`DESIGN.md`. Tóm tắt lý do: (1) khớp đúng thế mạnh sẵn có của boss (Rust CLI/MCP
headless cho AI, offline, token benchmark, chống REA); (2) demo được bằng câu
chuyện 2 session rõ ràng, đo được bằng benchmark; (3) tránh theme cần dữ liệu
nhạy cảm (fraud/finance/medical) và theme marketing không phải thế mạnh;
(4) audit trace làm bằng chứng phụ cho theme 07; đo token kiểu theme 08 làm số
liệu nộp kèm (không đăng ký theme 08).

## 4. Blocker / việc cần boss hoặc main chat

1. **Đăng ký HackerEarth + tạo tài khoản Meko free** — ĐÃ XONG 11/12 (xem §6: team "Tuyền's Team", datapack `contextcon-shared-memory` đã tạo). **Còn thiếu: MCP/API key của Meko** — lúc tạo datapack đã bỏ qua bước Connect, chưa tạo key nào. Cần main chat mở Meko dashboard bằng device browser để lấy MCP endpoint + key, rồi mới swap transport được. Subagent không đăng nhập/lấy key.
2. **Đọc full brief theme 01 + rules chi tiết** (điều khoản AI, quyền sở hữu,
   điều kiện nhận giải) — link "Read the full brief" trên trang chính mở bằng
   JS, subagent chỉ fetch được trang chính; cần main chat mở bằng device browser
   hoặc đọc khi đăng ký.
3. **Số token 61–65% là số prototype local** (retrieval keyword + ước lượng
   chars/4), chưa phải số Meko thật — phải đo lại trên Meko sau khi có key.
   Harness `bench`/`lifecycle` đã viết sẵn để chạy lại y hệt trên Meko.
4. **Quay video <5 phút — subagent KHÔNG quay được** (không có trình duyệt/
   quay màn hình): đã chuẩn bị xong `VIDEO-SCRIPT.md` + `prototype/record-demo.sh`
   (chạy 1 take, đã kiểm chứng exit 0). Cần main chat / device browser quay
   màn hình terminal theo script.
5. **Repo GitHub public — ĐÃ TẠO + PUSH 12/12/2026 ~19:50:** https://github.com/creatorops-studio/teach-once (org creatorops-studio, commit `44616df`, 39 file). Audit sạch, clone sạch build + chạy được (xem §2).
6. **Mốc nội bộ đề xuất: nộp 15/01/2027** (trước hạn chính 18/01/2027 14:59 VN
   3 ngày) vì còn phụ thuộc tài khoản + video.

## 5. File làm việc

- `~/workspace/keo-moi-20261210/contextcon/README.md` (README gốc cho repo GitHub public tương lai, mới 12/12 v0.4.0)
- `~/workspace/keo-moi-20261210/contextcon/REPORT.md` (file này)
- `~/workspace/keo-moi-20261210/contextcon/DESIGN.md` (thiết kế + lộ trình)
- `~/workspace/keo-moi-20261210/contextcon/VIDEO-SCRIPT.md` (kịch bản video <5 phút, 12/12; số lifecycle đã sửa khớp take quay thật 12/12 v0.4.0)
- `~/workspace/keo-moi-20261210/contextcon/PRESENTATION.md` (10 slide, 12/12; thêm dòng `lifecycle all`, số lifecycle đã sửa khớp take quay thật)
- `~/workspace/keo-moi-20261210/contextcon/presentation.html` (deck tự chứa, 12/12)
- `~/workspace/keo-moi-20261210/contextcon/prototype/` — Cargo project `teach-once`
  v0.4.0 (`Cargo.toml`, `src/main.rs`, `README.md`, `record-demo.sh`, `datapack/`
  với `memory.jsonl`, `traces.jsonl`, `bench-result.json`, `artifacts/`,
  `datapack-verify/` — bằng chứng chạy fresh 12/12 v0.3.0, `datapack-v040/` —
  bằng chứng chạy fresh 12/12 v0.4.0)
- `~/workspace/keo-moi-20261210/contextcon/demo-output.txt` (output `demo`, chạy lại 12/12)
- `~/workspace/keo-moi-20261210/contextcon/bench-output.txt` (output `bench`, chạy lại 12/12)
- `~/workspace/keo-moi-20261210/contextcon/lifecycle-output.txt` (output `lifecycle`, mới 12/12)
- `~/workspace/keo-moi-20261210/contextcon/lifecycle-all-output.txt` (output `lifecycle all` + `demo` + `bench` trên datapack v0.4.0, mới 12/12)
- `~/workspace/keo-moi-20261210/contextcon/trace-output.txt` (output `trace`, mới 12/12)
- `~/workspace/keo-moi-20261210/contextcon/record-demo-output.txt` (output `record-demo.sh`, chạy lại 12/12 v0.4.0)

Không tốn tiền, không đăng ký, không nộp, không liên hệ BTC, không mở trình duyệt.

## 6. Đã đăng ký — 11/12/2026 15:41 +07 (xác nhận trên trang đội)

- HackerEarth: tài khoản tạo bằng Google, tên hiển thị "Tuyền Nguyễn Đức", email nguyenductuyen71290@gmail.com, username nguyenductuyen71290. Không tạo mật khẩu HackerEarth.
- Challenge: đã bấm Register (Entrepreneur/Founder, CreatorOps Studio, LinkedIn https://www.linkedin.com/in/nguyenductuyen71290, GitHub https://github.com/creatorops-studio). Trang challenge hiện "Start submission" + "View team" thay cho "Register now". Trang đội ghi "Registered Dec 11, 2026, 3:41 PM", đội "Tuyền's Team", 1 thành viên, solo.
- Brief theme-01 đã đọc: "One Memory, Every Coding Agent" — Meko datapack, nối ít nhất 2 coding agent, 1 tính năng đi design → code → review → merge, đo trước/sau. Chấm: Meko 30%, Impact 25%, Technical 20%, Innovation 15%, Presentation 10%. Nộp: video <5 phút, presentation, demo link, repo GitHub công khai.
- Tài khoản Meko: ĐÃ TẠO XONG 11/12/2026 15:46 +07 bằng "Continue with Google" (nguyenductuyen71290@gmail.com, FREE tier, không tạo mật khẩu, không trả tiền). Datapack đầu tiên "contextcon-shared-memory" đã tạo (Owner: Me), https://cloud.mekodata.ai/datapacks/edd22746-a06f-4044-be17-8e7317612145. Onboarding đã bỏ qua bước Connect (MCP/API key) và Add Knowledge, bấm Finish — chưa tải file hay tạo key nào.
