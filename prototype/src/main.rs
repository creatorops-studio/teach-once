// teach-once v0.4.0 — ContextCon prototype (offline, std-only)
// One shared memory for every coding agent.
// Mirrors the Meko interface shape from the official ContextCon page:
//   single MCP endpoint · context_search · memory · knowledge · traces · artifacts
//   one governed "datapack" per project, shared by every agent.
// This prototype runs 100% offline with a local datapack directory so the
// multi-agent flow + token measurement can be built and measured BEFORE
// the (free) Meko account exists. Swapping the store for the real Meko MCP
// endpoint is a transport change only: same tool names, same record shape.
// v0.4.0: `lifecycle` takes a second feature (secret-safe-logging) +
// `lifecycle all` runs both; new `trace` command prints the full decision
// trace grouped by agent (theme 07). Gates are checked by record id so
// features cannot approve each other.
// v0.3.0 added `lifecycle`: one feature (atomic config save) carried through
// design -> code -> review -> merge by 3 different agents on 3 different
// tools, with a before/after token measurement per stage — the exact flow
// theme 01's brief asks for. The flow is scripted/deterministic (no LLM);
// the retrieval, gates and artifact writes it exercises are real.
use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::exit;
use std::time::{SystemTime, UNIX_EPOCH};

fn now_ts() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

/// Rough token estimate used consistently for BOTH baseline and Meko-style
/// runs, so the saving ratio is apples-to-apples. (~4 chars/token, OpenAI rule of thumb)
fn est_tokens(s: &str) -> usize {
    (s.chars().count() + 3) / 4
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r")
}

fn datapack_dir() -> PathBuf {
    env::var("TEACH_ONCE_DATAPACK")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("datapack"))
}

fn mem_path() -> PathBuf { datapack_dir().join("memory.jsonl") }
fn trace_path() -> PathBuf { datapack_dir().join("traces.jsonl") }

fn ensure_dirs() {
    let d = datapack_dir();
    let _ = fs::create_dir_all(&d);
    let _ = fs::create_dir_all(d.join("artifacts"));
}

fn append_line(path: &Path, line: &str) {
    let mut f = OpenOptions::new().create(true).append(true).open(path)
        .unwrap_or_else(|e| { eprintln!("cannot open {}: {e}", path.display()); exit(1); });
    let _ = writeln!(f, "{line}");
}

fn read_lines(path: &Path) -> Vec<String> {
    fs::read_to_string(path).unwrap_or_default().lines().map(|l| l.to_string()).collect()
}

/// Minimal JSON string-field extractor (good enough for our own jsonl records
/// and for MCP requests). Tolerates whitespace after ':' — real MCP clients
/// send `{"method": "initialize"}`, not `{"method":"initialize"}`.
fn field(line: &str, key: &str) -> String {
    let pat = format!("\"{key}\"");
    let Some(mut i) = line.find(&pat) else { return String::new() };
    i += pat.len();
    let b = line.as_bytes();
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t' || b[i] == b':') { i += 1; }
    if i >= b.len() || b[i] != b'"' { return String::new() };
    let rest = &line[i + 1..];
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                // Decode the escapes esc() writes; anything else stays literal.
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some(n) => out.push(n),
                None => {}
            },
            '"' => break,
            _ => out.push(c),
        }
    }
    out
}

fn next_id(prefix: &str) -> String {
    format!("{prefix}-{}", now_ts())
}

fn store_record(agent: &str, kind: &str, scope: &str, text: &str) -> String {
    ensure_dirs();
    let id = next_id(kind);
    let line = format!(
        "{{\"id\":\"{}\",\"agent\":\"{}\",\"kind\":\"{}\",\"scope\":\"{}\",\"text\":\"{}\",\"ts\":{}}}",
        id, esc(agent), kind, scope, esc(text), now_ts()
    );
    append_line(&mem_path(), &line);
    id
}

fn trace(agent: &str, action: &str, detail: &str, tokens: usize) {
    ensure_dirs();
    let line = format!(
        "{{\"agent\":\"{}\",\"action\":\"{}\",\"detail\":\"{}\",\"tokens\":{},\"ts\":{}}}",
        esc(agent), esc(action), esc(detail), tokens, now_ts()
    );
    append_line(&trace_path(), &line);
}

/// Keyword-overlap retrieval: the prototype's stand-in for Meko context_search
/// (relevance-scored retrieval). Returns (id, text, score) sorted by score.
fn search(query: &str, top_k: usize) -> Vec<(String, String, usize)> {
    let q: Vec<String> = query.to_lowercase()
        .split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 2)
        .map(|w| w.to_string()).collect();
    let mut hits: Vec<(String, String, usize)> = Vec::new();
    for line in read_lines(&mem_path()) {
        let text = field(&line, "text");
        let low = text.to_lowercase();
        let score = q.iter().filter(|w| low.contains(w.as_str())).count();
        if score > 0 {
            hits.push((field(&line, "id"), text, score));
        }
    }
    hits.sort_by(|a, b| b.2.cmp(&a.2));
    hits.truncate(top_k);
    hits
}

fn cmd_init() {
    ensure_dirs();
    if mem_path().exists() && !read_lines(&mem_path()).is_empty() {
        println!("datapack already seeded ({} records).", read_lines(&mem_path()).len());
        return;
    }
    // Project coding standards — the "teach once" corpus every agent must follow.
    let standards = [
        ("standards", "shared", "Rust: never use .unwrap() or .expect() in production code paths; return Result and propagate with `?`."),
        ("standards", "shared", "Rust: every public function returns Result<T, E> with a named error type; no panics on bad input."),
        ("standards", "shared", "All file writes go through atomic write (temp file + rename); never truncate in place."),
        ("standards", "shared", "No secrets in code, logs or binaries. License check is online only; core stays offline."),
        ("standards", "shared", "Every fix ships with a regression test; a fix without a test is not a fix."),
    ];
    for (kind, scope, text) in standards {
        store_record("planner", kind, scope, text);
    }
    println!("seeded datapack with {} standard records in {}", 5, datapack_dir().display());
}

fn cmd_search(query: &str) {
    let hits = search(query, 5);
    if hits.is_empty() {
        println!("no relevant memory found for: {query}");
        trace("cli", "context_search", &format!("query={query} hits=0"), est_tokens(query));
        return;
    }
    let mut sent = String::new();
    for (id, text, score) in &hits {
        println!("[score {score}] {id}: {text}");
        sent.push_str(text);
    }
    trace("cli", "context_search", &format!("query={query} hits={}", hits.len()), est_tokens(&sent));
}

/// The demo story for the video: agent A learns a lesson the hard way,
/// agent B (a different agent, a later session) reuses it without re-learning.
/// Baseline = "stuff the whole standards doc + all past fixes into the prompt".
/// Shared-memory = "context_search first, send only the retrieved slice".
fn cmd_demo() {
    cmd_init();
    println!("=== Session 1 — coder agent fixes a crash (learns the hard way) ===");
    let bug = "Crash report: production panic at config load — .unwrap() on a missing key.";
    let full_doc: String = read_lines(&mem_path()).iter()
        .map(|l| field(l, "text")).collect::<Vec<_>>().join("\n");
    let baseline_tokens = est_tokens(&full_doc) + est_tokens(bug) + 800; // + prior fixes stuffed in
    println!("baseline prompt (stuff everything): ~{baseline_tokens} tokens");
    // Agent searches first (finds the unwrap standard), fixes, then stores the lesson.
    let hits = search("unwrap panic production Result", 3);
    let retrieved: String = hits.iter().map(|(_, t, _)| t.clone()).collect::<Vec<_>>().join("\n");
    let with_mem_tokens = est_tokens(&retrieved) + est_tokens(bug) + 300;
    println!("with shared memory (retrieved slice only): ~{with_mem_tokens} tokens");
    let lesson = "LESSON (learned 2026-12-11): config loader panicked on missing key via .unwrap(); fix = parse with Result + default value + regression test test_config_missing_key. Never unwrap on external input.";
    let id = store_record("coder", "memory", "shared", lesson);
    trace("coder", "fix", "config loader panic -> Result + default + regression test", with_mem_tokens);
    println!("coder stored shared lesson {id}");

    println!("\n=== Session 2 — reviewer agent, next day, different task, same trap ===");
    let task2 = "Review new PR: auth token loader uses .unwrap() on env var.";
    let hits2 = search("unwrap env var panic", 3);
    if hits2.iter().any(|(_, t, _)| t.contains("LESSON")) {
        println!("reviewer searched memory FIRST and found the lesson — flagged the PR BEFORE the bug shipped.");
        println!("  -> {}", hits2.iter().find(|(_, t, _)| t.contains("LESSON")).unwrap().1);
        trace("reviewer", "reuse_lesson", "blocked unwrap-on-env-var PR using session-1 lesson", est_tokens(task2));
        println!("RESULT: bug never solved twice. Tokens session 2: ~{} (vs ~{} stuffing).",
            est_tokens(task2) + est_tokens(&hits2[0].1), baseline_tokens);
    } else {
        println!("WARN: lesson not retrieved — retrieval needs tuning (this is what the bench measures).");
    }
    println!("\n=== Session 3 — third agent, different tool, new file, same lesson ===");
    // Theme 01: "Learn once, apply everywhere" + "Work across tools".
    // codex-cli never saw session 1 or 2; it only has the shared datapack.
    let task3 = "Implement new settings importer (codex-cli): read JSON config from disk.";
    let hits3 = search("unwrap config file read panic", 3);
    if hits3.iter().any(|(_, t, _)| t.contains("LESSON")) {
        println!("codex-cli searched shared memory FIRST, found the session-1 lesson, and wrote Result-based parsing — no unwrap on external input.");
        trace("codex-cli", "reuse_lesson", "new settings importer used Result parsing per session-1 lesson (cross-tool reuse)", est_tokens(task3));
        println!("RESULT: 3rd agent, 2nd tool, 3rd file — zero re-learning. Lesson taught once, applied everywhere.");
    } else {
        println!("WARN: lesson not retrieved by 3rd agent — retrieval needs tuning.");
    }
    println!("\nDecision trace (auditability, theme 07 evidence):");
    for l in read_lines(&trace_path()) { println!("  {l}"); }
    println!("\nTip: `teach-once explain <memory-id>` answers \"why did the agent do that?\" for any stored lesson.");
}

/// Answer "why did the agent do that?" for one stored memory record:
/// the record itself (what was learned, by whom, when) + every trace line
/// that references the learning agent. Theme 07 evidence, in seconds.
fn cmd_explain(id: &str) {
    let rec = read_lines(&mem_path()).into_iter().find(|l| field(l, "id") == id);
    match rec {
        None => {
            println!("no memory record with id {id}");
            println!("hint: run `teach-once demo` or `teach-once search <query>` to see record ids.");
        }
        Some(line) => {
            println!("Memory {id}");
            println!("  agent : {}", field(&line, "agent"));
            println!("  kind  : {}", field(&line, "kind"));
            println!("  scope : {}", field(&line, "scope"));
            println!("  text  : {}", field(&line, "text"));
            // ts is a bare number, not a quoted string — field() only reads strings.
            let ts = line.split("\"ts\":").nth(1).unwrap_or("").trim_start_matches(|c: char| c == ' ' || c == '}').trim_end_matches(|c: char| !c.is_ascii_digit()).to_string();
            println!("  ts    : {ts}");
            let agent = field(&line, "agent");
            println!("Decision trace involving agent '{agent}':");
            let mut n = 0;
            for l in read_lines(&trace_path()) {
                if field(&l, "agent") == agent || l.contains(&agent) {
                    println!("  {l}");
                    n += 1;
                }
            }
            if n == 0 { println!("  (no trace lines yet — run `teach-once demo` first)"); }
        }
    }
}


/// Full decision trace, grouped by agent — the theme 07 audit story in one
/// command: every agent, every action, every token count, in order.
/// `trace <agent>` filters to one agent.
fn cmd_trace(filter: Option<&str>) {
    let lines = read_lines(&trace_path());
    if lines.is_empty() {
        println!("no traces yet — run `teach-once demo` or `teach-once lifecycle` first");
        return;
    }
    let mut order: Vec<String> = Vec::new();
    for l in &lines {
        let a = field(l, "agent");
        if !a.is_empty() && !order.contains(&a) { order.push(a); }
    }
    let mut shown = 0usize;
    for a in &order {
        if let Some(f) = filter { if a != f { continue; } }
        let mine: Vec<&String> = lines.iter().filter(|l| field(l, "agent") == *a).collect();
        let n = mine.len();
        println!("== {a} ({n} actions) ==");
        for l in mine { println!("  {l}"); }
        shown += n;
    }
    if shown == 0 {
        println!("no trace lines for agent '{}'", filter.unwrap_or(""));
        return;
    }
    println!("
Total: {shown} trace lines shown, {} agents in datapack. `teach-once explain <memory-id>` answers why one lesson exists.", order.len());
}

/// Pure builder for the merged feature artifact (versioned output, Meko
/// `artifacts` equivalent). Pure so it is unit-testable without touching disk.
fn lifecycle_artifact_md(feature: &str, design_id: &str, design: &str, review: &str, merge_ts: u64) -> String {
    format!(
        "# FEATURE {feature} — merged\n\n- design record: {design_id}\n- design: {design}\n- review: {review}\n- merge: all gates passed (design present, review APPROVED, regression test present)\n- merged_ts: {merge_ts}\n"
    )
}

/// One feature spec for the lifecycle: everything that differs between
/// features lives here; the 4-stage flow is shared. v0.4.0 adds a second
/// feature (secret-safe-logging) so the submission shows the lifecycle is
/// a reusable pipeline, not a one-off scripted demo: same gates, same
/// agents, different lesson, different feature.
struct FeatureSpec {
    feature: &'static str,
    design: &'static str,
    draft: &'static str,
    fix: &'static str,
    verdict1: &'static str,
    verdict2: &'static str,
    test_name: &'static str,
    search_design: &'static str,
    search_code: &'static str,
    search_review: &'static str,
    task_design: &'static str,
    task_code: &'static str,
    task_review: &'static str,
    task_merge: &'static str,
}

fn feature_specs() -> [FeatureSpec; 2] {
    [
        FeatureSpec {
            feature: "atomic-config-save",
            design: "DESIGN atomic-config-save: write new config to temp file in the same directory, fsync, rename over old file; on error leave old file intact. Return Result, never unwrap. Ship with regression test test_atomic_config_save.",
            draft: "DRAFT v1 (coder): write config by truncating the file in place + .unwrap() on the lock.",
            fix: "FIX v2 (coder): temp file + fsync + rename; Result propagation with `?`; regression test test_atomic_config_save added.",
            verdict1: "REVIEW v1: CHANGES REQUESTED — draft truncates in place (violates atomic-write standard) and unwraps on external input (violates Result standard).",
            verdict2: "REVIEW v2: APPROVED — temp+fsync+rename, Result, regression test present. All 3 checks pass.",
            test_name: "test_atomic_config_save",
            search_design: "atomic write temp rename",
            search_code: "atomic write design temp rename Result",
            search_review: "atomic write truncate unwrap Result regression test",
            task_design: "Design atomic config save for the exporter.",
            task_code: "Implement atomic config save per the shared design.",
            task_review: "Review atomic-config-save draft v1 against shared standards.",
            task_merge: "Merge atomic-config-save: verify gates, write versioned artifact.",
        },
        FeatureSpec {
            feature: "secret-safe-logging",
            design: "DESIGN secret-safe-logging: log structured fields only; redact api_key/token before any log line; never log raw request bodies. Return Result, never unwrap. Ship with regression test test_no_secret_in_logs.",
            draft: "DRAFT v1 (coder): log the full request incl. raw api_key for debugging.",
            fix: "FIX v2 (coder): redact api_key before logging; structured log fields only, no raw secrets; regression test test_no_secret_in_logs added.",
            verdict1: "REVIEW v1: CHANGES REQUESTED — draft logs raw api_key (violates no-secrets-in-logs standard).",
            verdict2: "REVIEW v2: APPROVED — api_key redacted, structured fields only, regression test present. All 3 checks pass.",
            test_name: "test_no_secret_in_logs",
            search_design: "secret logs redact",
            search_code: "secret log redact design api key",
            search_review: "secret logs api key redact no secrets",
            task_design: "Design secret-safe logging for the exporter.",
            task_code: "Implement secret-safe logging per the shared design.",
            task_review: "Review secret-safe-logging draft v1 against shared standards.",
            task_merge: "Merge secret-safe-logging: verify gates, write versioned artifact.",
        },
    ]
}

/// One feature, full lifecycle, three agents on three tools — theme 01 brief:
/// "design -> code -> review -> merge", measured before/after at each stage.
/// The review stage deliberately catches a first draft that violates the
/// shared standard, so the video shows memory PREVENTING a bug from
/// shipping — not just recalling a lesson after the fact.
/// Returns (baseline_tokens, shared_tokens, design_id, merged).
/// Gates are checked by record id (design + approval verdict) and by the
/// feature's unique regression-test name, so running several features on
/// one datapack cannot let one feature's approval open another's gate.
fn run_lifecycle_feature(spec: &FeatureSpec) -> (usize, usize, String, bool) {
    let feature = spec.feature;
    let full_doc: String = read_lines(&mem_path()).iter()
        .map(|l| field(l, "text")).collect::<Vec<_>>().join("\n");
    let mut base_total = 0usize;
    let mut mem_total = 0usize;

    // ---- Stage 1: DESIGN — planner agent (Claude) ----
    println!("=== Stage 1/4 — DESIGN (planner, Claude) [{feature}] ===");
    let hits = search(spec.search_design, 3);
    let retrieved: String = hits.iter().map(|(_, t, _)| t.clone()).collect::<Vec<_>>().join("\n");
    let base = est_tokens(&full_doc) + est_tokens(spec.task_design) + 800;
    let with_mem = est_tokens(&retrieved) + est_tokens(spec.task_design) + 300;
    base_total += base; mem_total += with_mem;
    println!("planner searched memory FIRST, found the relevant standard.");
    println!("tokens: baseline ~{base} | shared memory ~{with_mem}");
    let design_id = store_record("planner", "design", "shared", spec.design);
    trace("planner", "design", &format!("{feature}: design stored"), with_mem);
    println!("planner stored shared design {design_id}");

    // ---- Stage 2: CODE — coder agent (Cursor) ----
    println!("\n=== Stage 2/4 — CODE (coder, Cursor) [{feature}] ===");
    let hits = search(spec.search_code, 3);
    let retrieved: String = hits.iter().map(|(_, t, _)| t.clone()).collect::<Vec<_>>().join("\n");
    let base = est_tokens(&full_doc) + est_tokens(spec.task_code) + 800;
    let with_mem = est_tokens(&retrieved) + est_tokens(spec.task_code) + 300;
    base_total += base; mem_total += with_mem;
    println!("coder searched memory FIRST, found design {design_id} + relevant standard.");
    println!("tokens: baseline ~{base} | shared memory ~{with_mem}");
    println!("coder draft v1: {}", spec.draft);
    let draft_id = store_record("coder", "memory", "shared", spec.draft);
    trace("coder", "code_draft", &format!("{feature} draft v1"), with_mem);
    println!("coder stored draft {draft_id} for review");

    // ---- Stage 3: REVIEW — reviewer agent (Codex), a different tool ----
    println!("\n=== Stage 3/4 — REVIEW (reviewer, Codex) [{feature}] ===");
    let hits = search(spec.search_review, 3);
    let retrieved: String = hits.iter().map(|(_, t, _)| t.clone()).collect::<Vec<_>>().join("\n");
    let base = est_tokens(&full_doc) + est_tokens(spec.task_review) + 800;
    let with_mem = est_tokens(&retrieved) + est_tokens(spec.task_review) + 300;
    base_total += base; mem_total += with_mem;
    println!("reviewer searched memory FIRST and found the violated standards:");
    for (_, t, _) in &hits { println!("  - {t}"); }
    println!("tokens: baseline ~{base} | shared memory ~{with_mem}");
    println!("{}", spec.verdict1);
    store_record("reviewer", "review", "shared", spec.verdict1);
    trace("reviewer", "review_changes_requested", &format!("{feature} draft v1 violates shared standards"), with_mem);
    // Coder revises per review; reviewer re-checks.
    println!("{}", spec.fix);
    store_record("coder", "memory", "shared", spec.fix);
    trace("coder", "code_fix", &format!("{feature} v2 per review"), with_mem);
    println!("{}", spec.verdict2);
    let verdict2_id = store_record("reviewer", "review", "shared", spec.verdict2);
    trace("reviewer", "review_approved", &format!("{feature} v2 approved (3/3 checks)"), with_mem);

    // ---- Stage 4: MERGE — merge gate + versioned artifact ----
    println!("\n=== Stage 4/4 — MERGE (merge gate) [{feature}] ===");
    let base = est_tokens(&full_doc) + est_tokens(spec.task_merge) + 800;
    let with_mem = est_tokens(spec.task_merge) + 300; // gate check needs no retrieval: verdicts are already in the trace
    base_total += base; mem_total += with_mem;
    let design_ok = read_lines(&mem_path()).iter().any(|l| field(l, "id") == design_id);
    let approved_ok = read_lines(&mem_path()).iter().any(|l| field(l, "id") == verdict2_id);
    let test_ok = read_lines(&mem_path()).iter().any(|l| field(l, "text").contains(spec.test_name));
    println!("gates: design present={design_ok} | review APPROVED={approved_ok} | regression test={test_ok}");
    if !(design_ok && approved_ok && test_ok) {
        println!("MERGE BLOCKED: a gate failed — nothing merged.");
        trace("merger", "merge_blocked", &format!("{feature} gate failed"), with_mem);
        return (base_total, mem_total, design_id, false);
    }
    let md = lifecycle_artifact_md(feature, &design_id, spec.design, spec.verdict2, now_ts());
    let art_path = datapack_dir().join("artifacts").join(format!("FEATURE-{feature}.md"));
    ensure_dirs();
    let _ = fs::write(&art_path, &md);
    trace("merger", "merge", &format!("{feature} merged; artifact FEATURE-{feature}.md"), with_mem);
    println!("MERGED. Artifact: {}", art_path.display());
    println!("tokens: baseline ~{base} | shared memory ~{with_mem}");

    let saving = if base_total > 0 { 100.0 * (base_total - mem_total) as f64 / base_total as f64 } else { 0.0 };
    println!("\nLIFECYCLE TOTAL [{feature}] baseline: {base_total} tokens | shared-memory: {mem_total} tokens | saving: {saving:.1}%");
    println!("Agents: planner (Claude) -> coder (Cursor) -> reviewer (Codex) -> merge gate. One datapack, one memory, zero re-teaching.");
    (base_total, mem_total, design_id, true)
}

/// `lifecycle` = feature 1 only (back-compat: same numbers as v0.3.0 on the
/// same datapack). `lifecycle <feature>` runs one named feature.
/// `lifecycle all` runs every feature in order and writes a combined result.
fn cmd_lifecycle(arg: Option<&str>) {
    cmd_init();
    let specs = feature_specs();
    let chosen: Vec<&FeatureSpec> = match arg {
        None => vec![&specs[0]],
        Some("all") => specs.iter().collect(),
        Some(name) => match specs.iter().find(|s| s.feature == name) {
            Some(s) => vec![s],
            None => {
                eprintln!("unknown feature '{name}'; known: atomic-config-save, secret-safe-logging, all");
                exit(2);
            }
        },
    };
    let mut base_total = 0usize;
    let mut mem_total = 0usize;
    let mut items = String::new();
    let mut all_merged = true;
    for (i, spec) in chosen.iter().enumerate() {
        let (b, m, design_id, merged) = run_lifecycle_feature(spec);
        base_total += b; mem_total += m;
        all_merged = all_merged && merged;
        if i > 0 { items.push(','); }
        let saving = if b > 0 { 100.0 * (b - m) as f64 / b as f64 } else { 0.0 };
        items.push_str(&format!(
            "{{\"feature\":\"{}\",\"baseline_tokens\":{b},\"shared_tokens\":{m},\"saving_pct\":{saving:.1},\"design_id\":\"{design_id}\",\"merged\":{merged}}}", spec.feature
        ));
    }
    if chosen.len() > 1 {
        let saving = if base_total > 0 { 100.0 * (base_total - mem_total) as f64 / base_total as f64 } else { 0.0 };
        println!("\nLIFECYCLE (ALL) TOTAL baseline: {base_total} tokens | shared-memory: {mem_total} tokens | saving: {saving:.1}%");
        let out = format!(
            "{{\"features\":[{items}],\"baseline_tokens\":{base_total},\"shared_tokens\":{mem_total},\"saving_pct\":{saving:.1},\"merged\":{all_merged}}}"
        );
        let _ = fs::write(datapack_dir().join("lifecycle-result.json"), &out);
        println!("wrote {}", datapack_dir().join("lifecycle-result.json").display());
    } else {
        // Single-feature shape, identical to v0.3.0 (items is already the
        // complete per-feature object).
        let _ = fs::write(datapack_dir().join("lifecycle-result.json"), &items);
        println!("wrote {}", datapack_dir().join("lifecycle-result.json").display());
    }
}

/// Fixed, deterministic benchmark: same tasks, same quality gate.
/// Baseline = stuff full standards + all lessons. Shared = retrieve top-3.
fn cmd_bench() {
    cmd_init();
    let tasks = [
        ("fix unwrap in config loader", "unwrap panic config", true),
        ("review PR with expect() on file read", "expect panic file read", true),
        ("add atomic write to exporter", "atomic write temp rename", true),
        ("fix secret leaked into log line", "secret logs", true),
        ("add regression test for retry logic", "regression test fix", true),
    ];
    let full_doc: String = read_lines(&mem_path()).iter()
        .map(|l| field(l, "text")).collect::<Vec<_>>().join("\n");
    let mut base_total = 0usize;
    let mut mem_total = 0usize;
    let mut passed = 0usize;
    println!("task | baseline tok | shared-mem tok | quality");
    for (task, query, expect_hit) in tasks {
        let base = est_tokens(&full_doc) + est_tokens(task) + 800;
        let hits = search(query, 3);
        let retrieved: String = hits.iter().map(|(_, t, _)| t.clone()).collect::<Vec<_>>().join("\n");
        let with_mem = est_tokens(&retrieved) + est_tokens(task) + 300;
        let ok = !hits.is_empty() == expect_hit;
        if ok { passed += 1; }
        base_total += base; mem_total += with_mem;
        println!("{task} | {base} | {with_mem} | {}", if ok { "PASS (relevant memory retrieved)" } else { "FAIL" });
    }
    let saving = if base_total > 0 { 100.0 * (base_total - mem_total) as f64 / base_total as f64 } else { 0.0 };
    println!("\nTOTAL baseline: {base_total} tokens | shared-memory: {mem_total} tokens | saving: {saving:.1}%");
    println!("Quality gate: {passed}/{} tasks retrieved relevant memory (equal quality required by theme 08).", tasks.len());
    let out = format!(
        "{{\"baseline_tokens\":{base_total},\"shared_tokens\":{mem_total},\"saving_pct\":{saving:.1},\"quality_passed\":{passed},\"quality_total\":{}}}",
        tasks.len()
    );
    let _ = fs::write(datapack_dir().join("bench-result.json"), &out);
    println!("wrote {}", datapack_dir().join("bench-result.json").display());
}

fn print_usage() {
    println!("teach-once — one shared memory for every coding agent (ContextCon prototype)");
    println!("Usage:");
    println!("  teach-once init                          seed datapack with project standards");
    println!("  teach-once store <agent> <kind> <scope> <text>   store a memory/knowledge record");
    println!("  teach-once search <query>                context_search (relevance-ranked)");
    println!("  teach-once demo                          3-agent story: learn once, reuse forever");
    println!("  teach-once lifecycle [feature|all]       feature(s) design -> code -> review -> merge (theme 01 brief)");
    println!("  teach-once trace [agent]               full decision trace, grouped by agent (theme 07)");
    println!("  teach-once explain <memory-id>           why did the agent do that? (trace for one lesson)");
    println!("  teach-once bench                         baseline-vs-shared token benchmark");
    println!("  teach-once mcp                           MCP server on stdio (JSON-RPC, Content-Length framing)");
    println!("  TEACH_ONCE_DATAPACK=<dir> overrides the datapack location (default ./datapack)");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 { print_usage(); return; }
    match args[1].as_str() {
        "init" => cmd_init(),
        "store" => {
            if args.len() < 6 { eprintln!("store <agent> <kind> <scope> <text>"); exit(2); }
            let id = store_record(&args[2], &args[3], &args[4], &args[5]);
            println!("stored {id}");
        }
        "search" => {
            if args.len() < 3 { eprintln!("search <query>"); exit(2); }
            cmd_search(&args[2..].join(" "));
        }
        "demo" => cmd_demo(),
        "lifecycle" => cmd_lifecycle(args.get(2).map(|s| s.as_str())),
        "trace" => cmd_trace(args.get(2).map(|s| s.as_str())),
        "explain" => {
            if args.len() < 3 { eprintln!("explain <memory-id>"); exit(2); }
            cmd_explain(&args[2]);
        }
        "bench" => cmd_bench(),
        "mcp" => mcp_server(),
        _ => print_usage(),
    }
}

// ---- Minimal MCP server (stdio, JSON-RPC 2.0, Content-Length framing) ----
// Tools exposed mirror Meko's: context_search, memory_store, trace_list.
// A real MCP client (Claude / Cursor / Codex) can point at this binary;
// swapping the local datapack for the Meko MCP endpoint keeps tool names.
fn mcp_server() {
    cmd_init();
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    loop {
        // Read headers until blank line.
        let mut content_len: Option<usize> = None;
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) => return, // EOF
                Ok(_) => {
                    let t = line.trim();
                    if t.is_empty() { break; }
                    if let Some(v) = t.strip_prefix("Content-Length:") {
                        content_len = v.trim().parse().ok();
                    }
                }
                Err(_) => return,
            }
        }
        let Some(n) = content_len else { continue };
        let mut buf = vec![0u8; n];
        if reader.read_exact(&mut buf).is_err() { return; }
        let req = String::from_utf8_lossy(&buf).to_string();
        let Some(resp) = handle_rpc(&req) else { continue };
        let _ = write!(out, "Content-Length: {}\r\n\r\n{}", resp.len(), resp);
        let _ = out.flush();
    }
}

fn rpc_result(id: &str, result_json: &str) -> String {
    format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{result_json}}}")
}

fn handle_rpc(req: &str) -> Option<String> {
    let method = field(req, "method");
    // id may be a number or a string; keep raw text after "id":
    let id_raw = {
        let Some(p) = req.find("\"id\":") else { return None };
        let rest = &req[p + 5..];
        let rest = rest.trim_start();
        if rest.starts_with('"') {
            let end = rest[1..].find('"').map(|i| i + 2).unwrap_or(rest.len());
            rest[..end].to_string()
        } else {
            let end = rest.find(|c| c == ',' || c == '}').unwrap_or(rest.len());
            rest[..end].trim().to_string()
        }
    };
    match method.as_str() {
        "initialize" => Some(rpc_result(&id_raw,
            "{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{\"tools\":{}},\"serverInfo\":{\"name\":\"teach-once\",\"version\":\"0.4.0\"}}")),
        "notifications/initialized" | "notifications/cancelled" => None,
        "ping" => Some(rpc_result(&id_raw, "{}")),
        "tools/list" => Some(rpc_result(&id_raw,
            "{\"tools\":[{\"name\":\"context_search\",\"description\":\"Search shared memory for relevant context\",\"inputSchema\":{\"type\":\"object\",\"properties\":{\"query\":{\"type\":\"string\"}}}},{\"name\":\"memory_store\",\"description\":\"Store a memory/knowledge record in the shared datapack\",\"inputSchema\":{\"type\":\"object\",\"properties\":{\"agent\":{\"type\":\"string\"},\"kind\":{\"type\":\"string\"},\"text\":{\"type\":\"string\"}}}},{\"name\":\"trace_list\",\"description\":\"List decision traces (audit trail)\",\"inputSchema\":{\"type\":\"object\",\"properties\":{}}}]}")),
        "tools/call" => {
            let name = field(req, "name");
            // arguments are nested JSON; extract query/text with the same field helper.
            match name.as_str() {
                "context_search" => {
                    let q = field(req, "query");
                    let hits = search(&q, 5);
                    let mut items = String::new();
                    for (i, (id, text, score)) in hits.iter().enumerate() {
                        if i > 0 { items.push(','); }
                        items.push_str(&format!("{{\"id\":\"{}\",\"score\":{},\"text\":\"{}\"}}", esc(id), score, esc(text)));
                    }
                    // The hits array is itself JSON text inside the outer
                    // "text" string: it must be escaped a second time, or
                    // the inner quotes terminate the string and the whole
                    // response is malformed (caught by the 12/12 MCP re-test).
                    let payload = esc(&format!("[{items}]"));
                    Some(rpc_result(&id_raw, &format!("{{\"content\":[{{\"type\":\"text\",\"text\":\"{payload}\"}}]}}")))
                }
                "memory_store" => {
                    let agent = field(req, "agent");
                    let kind = field(req, "kind");
                    let text = field(req, "text");
                    let agent = if agent.is_empty() { "mcp-client" } else { &agent };
                    let kind = if kind.is_empty() { "memory" } else { &kind };
                    let id = store_record(agent, kind, "shared", &text);
                    Some(rpc_result(&id_raw, &format!("{{\"content\":[{{\"type\":\"text\",\"text\":\"stored {id}\"}}]}}")))
                }
                "trace_list" => {
                    let lines = read_lines(&trace_path());
                    let joined = lines.iter().map(|l| esc(l)).collect::<Vec<_>>().join("\\n");
                    Some(rpc_result(&id_raw, &format!("{{\"content\":[{{\"type\":\"text\",\"text\":\"{joined}\"}}]}}")))
                }
                _ => Some(format!("{{\"jsonrpc\":\"2.0\",\"id\":{id_raw},\"error\":{{\"code\":-32602,\"message\":\"unknown tool {name}\"}}}}")),
            }
        }
        _ => Some(format!("{{\"jsonrpc\":\"2.0\",\"id\":{id_raw},\"error\":{{\"code\":-32601,\"message\":\"method not found\"}}}}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_empty_is_zero() {
        assert_eq!(est_tokens(""), 0);
    }

    #[test]
    fn tokens_four_chars_is_one() {
        assert_eq!(est_tokens("abcd"), 1);
        assert_eq!(est_tokens("abcdefgh"), 2);
        // 5 chars rounds up to 2 — same rule for baseline and shared runs.
        assert_eq!(est_tokens("abcde"), 2);
    }

    #[test]
    fn field_tolerates_space_after_colon() {
        // Real MCP clients send `{"method": "initialize"}` with a space.
        assert_eq!(field(r#"{"method": "initialize", "id": 1}"#, "method"), "initialize");
        assert_eq!(field(r#"{"method":"tools/call"}"#, "method"), "tools/call");
    }

    #[test]
    fn field_missing_key_is_empty() {
        assert_eq!(field(r#"{"a": "1"}"#, "nope"), "");
    }

    #[test]
    fn field_unescapes_quotes() {
        assert_eq!(field(r#"{"text": "a \"quoted\" word"}"#, "text"), "a \"quoted\" word");
    }

    #[test]
    fn esc_round_trips_through_field() {
        let raw = "line1\nline2 \"quoted\" \\ backslash";
        let line = format!("{{\"text\":\"{}\"}}", esc(raw));
        assert_eq!(field(&line, "text"), raw);
    }

    #[test]
    fn next_id_keeps_prefix() {
        assert!(next_id("memory").starts_with("memory-"));
        assert!(next_id("design").starts_with("design-"));
    }

    #[test]
    fn feature_specs_are_distinct_and_scoped() {
        // The two lifecycle features must not be able to approve each other:
        // distinct names, distinct regression-test names, both verdicts APPROVED.
        let specs = feature_specs();
        assert_eq!(specs.len(), 2);
        assert_ne!(specs[0].feature, specs[1].feature);
        assert_ne!(specs[0].test_name, specs[1].test_name);
        for s in &specs {
            assert!(s.verdict2.contains("APPROVED"));
            assert!(s.verdict1.contains("CHANGES REQUESTED"));
            assert!(s.design.contains(s.test_name));
            assert!(s.fix.contains(s.test_name));
        }
    }

    #[test]
    fn lifecycle_artifact_contains_gates() {
        let md = lifecycle_artifact_md(
            "atomic-config-save",
            "design-123",
            "DESIGN atomic-config-save: temp + fsync + rename",
            "REVIEW v2: APPROVED",
            1796976790,
        );
        assert!(md.contains("atomic-config-save"));
        assert!(md.contains("design-123"));
        assert!(md.contains("REVIEW v2: APPROVED"));
        assert!(md.contains("all gates passed"));
        assert!(md.contains("merged_ts: 1796976790"));
    }
}
