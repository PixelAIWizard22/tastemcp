//! The rule engine — the corpus's review standards as deterministic checks.
//!
//! Every rule traces back to a standard in the source corpus (see `source` on
//! each [`RuleDef`] and `ATTRIBUTION.md`). Scanners are plain text analysis:
//! no regex, no vibes — same input, same findings.
//!
//! Severities follow the corpus's own language:
//! - **error** — its "never" rules (`Never ease-in on UI`, `Never scale(0)`);
//! - **warning** — "is a finding" rules and budget breaches;
//! - **info** — advisory smells (reported with `strict`).
//!
//! Sanctioned exceptions are encoded, not guessed: `clip-path` ("the sanctioned
//! fourth"), measured `height` for accordions, modals exempt from the
//! trigger-origin rule ("do not report it"), Sonner's 400ms `ease` toast, the
//! picker highlight `width` transition, hold-to-confirm's deliberate 2s
//! `linear` fill, marketing motion, and `:active` press feedback (no hover
//! gating needed).

use serde::Serialize;
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Severity::Error => "❌",
            Severity::Warning => "⚠️",
            Severity::Info => "ℹ️",
        }
    }
}

/// A raw hit inside one file, before it becomes a [`Finding`].
pub struct Hit {
    /// 1-based line.
    pub line: usize,
    pub excerpt: String,
    /// Per-hit message override (else the rule's generic message).
    pub message: Option<String>,
    /// Per-hit severity override (else the rule's severity).
    pub severity: Option<Severity>,
}

pub struct RuleDef {
    pub id: &'static str,
    pub slug: &'static str,
    pub severity: Severity,
    pub title: &'static str,
    pub message: &'static str,
    pub fix: &'static str,
    /// Where the rule comes from in the source corpus.
    pub source: &'static str,
    pub check: fn(&str) -> Vec<Hit>,
}

#[derive(Debug, Serialize, Clone)]
pub struct Finding {
    pub rule: String,
    pub slug: String,
    pub severity: Severity,
    pub path: String,
    pub line: usize,
    pub excerpt: String,
    pub message: String,
    pub fix: String,
}

pub struct AuditInput {
    pub path: String,
    pub code: String,
}

pub struct AuditReport {
    pub files: Vec<String>,
    pub findings: Vec<Finding>,
    pub counts: Value,
}

/// Scan one source (or several) and return structured findings.
/// `strict` also reports `info`-level advisory findings.
///
/// **Waivers** (borrowed from gsap-motion's discipline): a comment containing
/// `<RULE>-ok — reason` on the flagged line or in the 8 lines above it waives
/// that one rule there. A waiver without a reason is a rule switched off, not
/// answered — the scan cannot check the reason, a reviewer must.
pub fn audit(inputs: &[AuditInput], strict: bool) -> AuditReport {
    let mut findings = Vec::new();
    let mut files = Vec::new();
    for input in inputs {
        files.push(input.path.clone());

        // collect waivers: `<RULEID>-ok` anywhere in a line
        let mut waivers: Vec<(String, usize)> = Vec::new();
        for (i, line) in input.code.lines().enumerate() {
            let l = line.to_ascii_lowercase();
            for r in RULES {
                if l.contains(&format!("{}-ok", r.id.to_ascii_lowercase())) {
                    waivers.push((r.id.to_string(), i + 1));
                }
            }
        }
        let waived = |rule: &str, line: usize| -> bool {
            waivers
                .iter()
                .any(|(id, at)| id == rule && line >= *at && line <= at + 8)
        };

        for rule in RULES {
            for hit in (rule.check)(&input.code) {
                if waived(rule.id, hit.line) {
                    continue;
                }
                let severity = hit.severity.unwrap_or(rule.severity);
                if severity == Severity::Info && !strict {
                    continue;
                }
                findings.push(Finding {
                    rule: rule.id.to_string(),
                    slug: rule.slug.to_string(),
                    severity,
                    path: input.path.clone(),
                    line: hit.line,
                    excerpt: hit.excerpt,
                    message: hit.message.unwrap_or_else(|| rule.message.to_string()),
                    fix: rule.fix.to_string(),
                });
            }
        }
    }
    findings.sort_by_key(|f| (f.path.clone(), f.line, f.rule.clone()));

    let mut counts = json!({});
    for f in &findings {
        let obj = counts.as_object_mut().expect("counts is an object");
        let e = obj.entry(f.severity.as_str()).or_insert(json!(0));
        *e = json!(e.as_u64().unwrap_or(0) + 1);
    }
    AuditReport {
        files,
        findings,
        counts,
    }
}

/// Walk files/dirs and audit everything auditable — the corpus runner
/// behind the precision campaign (`tastemcp audit`).
pub fn audit_paths(paths: &[std::path::PathBuf], strict: bool) -> AuditReport {
    let mut inputs = Vec::new();
    let mut stack: Vec<std::path::PathBuf> = paths.to_vec();
    while let Some(p) = stack.pop() {
        if p.is_dir() {
            if let Ok(rd) = std::fs::read_dir(&p) {
                for entry in rd.flatten() {
                    let q = entry.path();
                    let name = q.file_name().and_then(|n| n.to_str()).unwrap_or("");
                    if name.starts_with('.')
                        || name == "node_modules"
                        || name == "target"
                        || name == "dist"
                        || name == "build"
                    {
                        continue;
                    }
                    stack.push(q);
                }
            }
            continue;
        }
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if !matches!(ext.as_str(), "js" | "mjs" | "cjs" | "jsx" | "ts" | "tsx" | "css" | "scss" | "vue" | "svelte" | "astro" | "swift") {
            continue;
        }
        if let Ok(meta) = std::fs::metadata(&p) {
            if meta.len() > 2_000_000 {
                continue;
            }
        }
        if let Ok(code) = std::fs::read_to_string(&p) {
            inputs.push(AuditInput { path: p.display().to_string(), code });
        }
    }
    audit(&inputs, strict)
}

pub fn catalog_markdown() -> String {
    let mut out = format!("# tastemcp rule catalog ({} rules)\n\n", RULES.len());
    out.push_str("| id | severity | rule | fix | source |\n| --- | --- | --- | --- | --- |\n");
    for r in RULES {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            r.id,
            r.severity.as_str(),
            r.title,
            r.fix.replace('|', "/"),
            r.source
        ));
    }
    out
}

// ----------------------------------------------------------- scan utils ----

fn each_line(code: &str, mut f: impl FnMut(usize, &str)) {
    for (i, line) in code.lines().enumerate() {
        if !scannable(line) {
            continue; // minified bundles / regex literals feed nothing
        }
        f(i + 1, line);
    }
}

fn clip(s: &str) -> String {
    let t = s.trim();
    if t.len() > 100 {
        format!("{}…", &t[..100.min(t.len())])
    } else {
        t.to_string()
    }
}

fn hit(line: usize, text: &str) -> Hit {
    Hit {
        line,
        excerpt: clip(text),
        message: None,
        severity: None,
    }
}

fn hit_msg(line: usize, text: &str, message: String) -> Hit {
    Hit {
        line,
        excerpt: clip(text),
        message: Some(message),
        severity: None,
    }
}

fn hit_sev(line: usize, text: &str, message: String, severity: Severity) -> Hit {
    Hit {
        line,
        excerpt: clip(text),
        message: Some(message),
        severity: Some(severity),
    }
}

/// Minified bundles and regex literals defeat word/number scanning.
fn scannable(line: &str) -> bool {
    if line.len() > 500 {
        return false; // minified bundle
    }
    let t = line.trim_start();
    if t.starts_with('/') && (t.contains(r"\s") || t.contains(r"\d") || t.contains(r"\.")) {
        return false; // regex literal
    }
    true
}

/// Tailwind/template class strings — word tokens inside them (`flex`, `gap-2`,
/// `select-none`) are not property declarations.
fn class_string(l: &str) -> bool {
    if l.contains("classname=") || l.contains("classname={") || l.contains("class=\"") || l.contains("class={") {
        return true;
    }
    // continuation lines of multi-line className strings
    let t = l.trim_start();
    (t.starts_with('"') || t.starts_with('\''))
        && file_has(l, &["rounded", "items-", "flex ", "px-", "gap-", "border-"])
}

fn is_comment(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("//") || t.starts_with("/*") || t.starts_with('*') || t.starts_with('#') || t.starts_with("{/*")
}

fn lower(line: &str) -> String {
    line.to_ascii_lowercase()
}

/// Word-ish boundary match: `transition` must not match inside
/// `viewTransition`/`useTransition`, `pan(` not inside `span(`.
fn has_token(l: &str, w: &str) -> bool {
    let lb = l.as_bytes();
    let mut i = 0;
    while let Some(p) = l[i..].find(w) {
        let at = i + p;
        let before_ok = at == 0 || !lb[at - 1].is_ascii_alphanumeric();
        let end = at + w.len();
        let after_ok = end >= lb.len() || !lb[end].is_ascii_alphanumeric();
        if before_ok && after_ok {
            return true;
        }
        i = at + 1;
    }
    false
}

/// Like [`near`], but comment lines don't count as context — prose about
/// dragging is not a gesture surface.
fn commentless_near(code: &str, line_no: usize, span: usize, needles: &[&str]) -> bool {
    let lo = line_no.saturating_sub(span + 1);
    code.lines()
        .skip(lo)
        .take(span * 2 + 1)
        .any(|l| !is_comment(l) && file_has(&lower(l), needles))
}

fn file_has(l: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| l.contains(n))
}

/// Do any lines in `±span` around `line_no` (1-based) contain one of the needles?
fn near(code: &str, line_no: usize, span: usize, needles: &[&str]) -> bool {
    let lo = line_no.saturating_sub(span + 1);
    code.lines()
        .skip(lo)
        .take(span * 2 + 1)
        .any(|l| file_has(&lower(l), needles))
}

/// Find every `name(` … `)` occurrence on a line and yield its args.
fn fn_args<'a>(line: &'a str, name: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut rest = line;
    let pat = format!("{name}(");
    while let Some(idx) = rest.find(&pat) {
        let after = &rest[idx + pat.len()..];
        if let Some(end) = after.find(')') {
            out.push(&after[..end]);
            rest = &after[end + 1..];
        } else {
            break;
        }
    }
    out
}

fn floats(args: &str) -> Option<Vec<f64>> {
    let vals: Option<Vec<f64>> = args
        .split(',')
        .map(|p| p.trim().parse::<f64>().ok())
        .collect();
    vals.filter(|v| !v.is_empty())
}

/// Parse CSS times on a line into `(ms, raw)`.
fn css_times(line: &str) -> Vec<(f64, String)> {
    let mut out = Vec::new();
    let bytes: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit()
            || (bytes[i] == '.' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit())
        {
            let start = i;
            let mut saw_dot = false;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || (bytes[i] == '.' && !saw_dot)) {
                if bytes[i] == '.' {
                    saw_dot = true;
                }
                i += 1;
            }
            let num: String = bytes[start..i].iter().collect();
            let unit: String = bytes[i..(i + 2).min(bytes.len())].iter().collect();
            if unit.starts_with("ms") {
                if let Ok(v) = num.parse::<f64>() {
                    out.push((v, format!("{num}ms")));
                }
            } else if unit.starts_with('s') && !unit.starts_with("st") {
                if let Ok(v) = num.parse::<f64>() {
                    out.push((v * 1000.0, format!("{num}s")));
                }
            }
        } else {
            i += 1;
        }
    }
    out
}

fn is_motion_line(l: &str) -> bool {
    l.contains("transition")
        || l.contains("animation")
        || l.contains("animate")
        || l.contains("@keyframes")
        || l.contains("duration")
        || l.contains("keyframes")
        || l.contains("withtiming")
        || l.contains("withspring")
}

/// The sanctioned curve set: the three core tokens + the recipe-level curves
/// the corpus itself uses verbatim + the gate pack's curve family.
const CANONICAL_BEZIERS: &[[f64; 4]] = &[
    [0.23, 1.0, 0.32, 1.0],
    [0.77, 0.0, 0.175, 1.0],
    [0.32, 0.72, 0.0, 1.0],
    [0.165, 0.84, 0.44, 1.0],
    [0.645, 0.045, 0.355, 1.0],
    [0.25, 1.0, 0.5, 1.0],
    // gate pack family (motion-craft, Apache-2.0)
    [0.16, 1.0, 0.30, 1.0],
    [0.22, 1.0, 0.36, 1.0],
    [0.65, 0.0, 0.35, 1.0],
    [0.76, 0.0, 0.24, 1.0],
    [0.64, 0.0, 0.78, 0.0],
    [0.34, 1.56, 0.64, 1.0],
];

fn canonical_curve(vals: &[f64]) -> bool {
    CANONICAL_BEZIERS.iter().any(|c| {
        vals.len() >= 4
            && (0..4).all(|i| (vals[i] - c[i]).abs() < 0.001)
    }) || crate::tokens::project().bezier_allowed(vals)
}

/// Documented exceptions to the 300ms UI ceiling.
const CEILING_EXCEPT: &[&str] = &[
    "modal", "dialog", "drawer", "sheet", "toast", "snackbar", "sonner",
    "marketing", "reveal", "hero", "onboarding", "explanat", "hold", "confirm",
    "waapi-reveal",
];

fn exception_nearby(code: &str, line_no: usize) -> bool {
    // line, its neighbours, and the file as a whole (context travels)
    let l = lower(code);
    file_has(&l, &["modal", "drawer", "sheet", "toast", "dialog"])
        || near(code, line_no, 3, CEILING_EXCEPT)
}

// ------------------------------------------------------ easing & timing ----

fn check_ease_in(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        if file_has(&l, &["easing.in(", "easing.in ("]) {
            hits.push(hit_msg(n, line, "Easing.in(…) on UI — never ease-in: it starts slow, delaying the exact moment the user is watching".into()));
            return;
        }
        let mut i = 0;
        while let Some(pos) = l[i..].find("ease-in") {
            let at = i + pos;
            let after = &l[at + "ease-in".len()..];
            i = at + 1;
            if after.starts_with("-out") {
                continue;
            }
            if is_motion_line(&l) || l.contains("cubic") {
                hits.push(hit_msg(n, line, "ease-in on UI — ease-out at 200ms feels faster than ease-in at 200ms".into()));
                break;
            }
        }
    });
    hits
}

fn check_weak_builtin_ease(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        if !(l.contains("transition") || l.contains("animation")) || l.contains("var(--") {
            return;
        }
        // the easing is conventionally the last meaningful token of the
        // shorthand — trim trailing braces/punctuation so `ease-out; }` works
        let mut last = "";
        for t in l.split_whitespace().rev() {
            let t = t.trim_end_matches(|c: char| {
                c == ';' || c == ',' || c == ')' || c == '}' || c == '"' || c == '\''
            });
            let t = t.trim_start_matches(|c: char| c == '(' || c == '"' || c == '\'');
            if !t.is_empty() && t != "}" && t != "{" {
                last = t;
                break;
            }
        }
        match last {
            "ease-out" | "ease-in-out" => {
                hits.push(hit_msg(n, line, format!("built-in `{last}` is too weak for a deliberate animation — use the token curve cubic-bezier(0.23, 1, 0.32, 1) / (0.77, 0, 0.175, 1) via var(--ease-*)")));
            }
            "ease" => {
                // sanctioned: Sonner's 400ms toast; hover/color change; and the
                // corpus's own reduced-motion fallback (`fade 0.2s ease`)
                let toast_ok = l.contains("400ms") && file_has(&l, &["toast", "sonner"]);
                let hover_ok = file_has(&l, &["color", "background"]) && !file_has(&l, &["transform", "opacity"]);
                let reduced_ok = near(code, n, 3, &["prefers-reduced-motion"]);
                if !toast_ok && !hover_ok && !reduced_ok {
                    hits.push(hit_msg(n, line, "bare `ease` on a deliberate animation — built-in easings are too weak (Sonner's 400ms toast and the reduced-motion fallback are the named exceptions)".into()));
                }
            }
            _ => {}
        }
    });
    hits
}

fn check_invented_easing(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        for args in fn_args(&lower(line), "cubic-bezier") {
            if let Some(vals) = floats(args) {
                if !canonical_curve(&vals) {
                    hits.push(hit_msg(n, line, format!("cubic-bezier({args}) is not in the token set — never invent curves (rules: no approximated values). Take them from `get_tokens` / easing.dev, or extend the tokens deliberately")));
                }
            }
        }
    });
    hits
}

/// Documented per-element budgets (review-animations/STANDARDS.md).
const ELEMENT_BUDGETS: &[(&str, f64, f64)] = &[
    ("button", 100.0, 160.0),
    ("press", 100.0, 160.0),
    ("tooltip", 125.0, 200.0),
    ("popover", 125.0, 200.0),
    ("dropdown", 150.0, 250.0),
    ("select", 150.0, 250.0),
    ("menu", 150.0, 250.0),
    ("modal", 200.0, 500.0),
    ("dialog", 200.0, 500.0),
    ("drawer", 200.0, 500.0),
    ("sheet", 200.0, 500.0),
    ("toast", 250.0, 400.0),
    ("accordion", 150.0, 300.0),
];

fn check_duration_ceiling(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) || !is_motion_line(&lower(line)) {
            return;
        }
        let ll = lower(line);
        if class_string(&ll)
            || file_has(&ll, &["animation-delay", "transition-delay", "delay:", "delay="])
            || file_has(&ll, &["infinite", "marquee", "float", "loop", "ambient"])
        {
            return; // delays are waits; loops are constant motion; classes are not declarations
        }
        if exception_nearby(code, n) || ll.contains("<animate") {
            return;
        }
        for (ms, raw) in css_times(line) {
            if ms <= 0.0 {
                continue;
            }
            if ms > 500.0 {
                hits.push(hit_msg(n, line, format!("{raw} is beyond every documented budget (the exception tier tops out at 500ms)")));
                break;
            }
            if ms > 300.0 {
                hits.push(hit_msg(n, line, format!("{raw} exceeds the 300ms UI ceiling — modals, drawers, sheets and toasts are the documented exceptions")));
                break;
            }
        }
    });
    hits
}

fn check_element_budget(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        if !is_motion_line(&l) || class_string(&l) || file_has(&l, &["animation-delay", "transition-delay", "delay:"]) {
            return;
        }
        for (el, min, max) in ELEMENT_BUDGETS {
            if !l.contains(el) {
                continue;
            }
            for (ms, raw) in css_times(line) {
                if ms > 0.0 && (ms < *min || ms > *max) {
                    hits.push(hit_msg(n, line, format!("{raw} is outside the {el} budget ({min:.0}–{max:.0}ms) — per-element budgets live in review-animations/STANDARDS.md")));
                    break;
                }
            }
        }
    });
    hits
}

// ------------------------------------------------------- physicality ------

fn check_scale_zero(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        for name in ["scale", "scalex", "scaley", "scalez"] {
            for args in fn_args(&l, name) {
                if floats(args).map(|v| v.first().map(|f| *f == 0.0).unwrap_or(false)) == Some(true) {
                    hits.push(hit_msg(n, line, "scale(0) — nothing in the real world appears from nothing".into()));
                    return;
                }
            }
        }
        // JS-style `scale: 0` — parse the number so `scale: 0.97` doesn't
        // substring-match `scale: 0`.
        if let Some(pos) = l.find("scale:") {
            let tail = l[pos + "scale:".len()..].trim_start();
            let num: String = tail
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            if num == "0" || num == "0.0" {
                hits.push(hit_msg(n, line, "scale: 0 — start from scale(0.9–0.97) + opacity 0".into()));
                return;
            }
            if tail.starts_with('{') && (tail.contains("x: 0") || tail.contains("x:0")) {
                hits.push(hit_msg(n, line, "scale axis at 0 — start from scale(0.9–0.97) + opacity 0".into()));
            }
        }
    });
    hits
}

fn check_pure_fade_entrance(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        let entrance = l.contains("initial") || l.contains("from {") || l.contains("from {") || l.trim_start().starts_with("from");
        if !entrance || !l.contains("opacity") {
            return;
        }
        if !file_has(&l, &["transform", "scale", "translate", " y:", " x:", "rotate"]) {
            hits.push(hit_msg(n, line, "pure-fade entrance with no initial transform — entrances need a visible shape start (e.g. scale(0.95) + opacity 0; decoration role may fade-only)".into()));
        }
    });
    hits
}

fn check_transform_origin(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let l = lower(code);
    if file_has(&l, &["describe(", "it('", "it(\"", "test('", "test(\"", "expect("]) {
        return Vec::new(); // test files assert about anchored surfaces, never style them
    }
    let anchored = file_has(&l, &["popover", "dropdown", "tooltip", "menu", "combobox"]);
    let modal_only = file_has(&l, &["modal", "dialog"]) && !anchored;
    if modal_only {
        return hits; // modals are exempt — "do not report it"
    }
    each_line(code, |n, line| {
        let ll = lower(line);
        if ll.contains("transform-origin: center") || ll.contains("origin-center") {
            if near(code, n, 2, &["popover", "dropdown", "tooltip", "menu", "combobox"])
                && !near(code, n, 2, &["modal", "dialog"])
            {
                hits.push(hit_sev(n, line, "transform-origin: center on an anchored surface — popovers scale from their trigger (modals are exempt)".into(), Severity::Error));
            }
        }
    });
    let has_origin = file_has(&l, &["transform-origin", "origin-", "--transform-origin", "transformorigin"]);
    if anchored && !has_origin && (l.contains("scale") || l.contains("transition")) {
        let first = code
            .lines()
            .position(|line| {
                let ll = lower(line);
                file_has(&ll, &["popover", "dropdown", "tooltip", "menu"])
            })
            .unwrap_or(0)
            + 1;
        hits.push(hit_msg(first, "anchored surface", "anchored popovers/menus/tooltips have no transform-origin — scale from the trigger (var(--transform-origin) in Base UI); modals are exempt".into()));
    }
    hits
}

/// Is this a stylesheet (vs a component whose styles live in another file)?
fn stylesheetish(l: &str) -> bool {
    !file_has(l, &["=>", "const ", "function ", "import ", "export ", "return ("])
}

fn check_press_feedback(code: &str) -> Vec<Hit> {
    let l = lower(code);
    if !stylesheetish(&l) {
        return Vec::new(); // .tsx onClick without :active is normal — styles live elsewhere
    }
    // in a stylesheet: interactive controls that never gain press feedback
    // (mere :hover styling is not a pressable — it IS the feedback)
    let pressable = file_has(&l, &["button", "[role", ".btn", ":link", "tappable", "<button"]);
    let has_feedback = file_has(&l, &[":active", "scale(0.97)", "data-pressed"]);
    if pressable && !has_feedback {
        let first = code
            .lines()
            .position(|line| {
                let ll = lower(line);
                file_has(&ll, &["button", "[role", ".btn", "<button"])
            })
            .unwrap_or(0)
            + 1;
        return vec![hit_msg(first, "pressable", "pressables with no press feedback — give transform: scale(0.97) on :active with transition: transform 160ms var(--ease-out), and respond on pointerdown, not click".into())];
    }
    Vec::new()
}

// ------------------------------------------- interruptibility & gestures ----

fn check_keyframes_rapid_ui(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let rapid = ["toast", "snackbar", "sonner", "toggle", "accordion", "expand", "collapse", "disclosure", "switch"];
    each_line(code, |n, line| {
        let ll = lower(line);
        let anim = (ll.contains("@keyframes") || ll.contains("animation:"))
            && !ll.contains("animation: {");
        if !anim || ll.contains("animation: none") || ll.contains("animation:none") {
            return; // animation: none is the reduced-motion branch
        }
        if near(code, n, 3, &rapid) {
            hits.push(hit_msg(n, line, "keyframes on rapidly-added/interrupted UI — keyframes restart from zero on interruption; use a transition or spring that retargets".into()));
        }
    });
    hits
}

fn check_keyframe_on_gesture(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let l = lower(code);
    let gesture = file_has(&l, &["drag", "swipe", "gesture", "onpointermove", "ontouchmove"])
        || l.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w == "pan" || w == "panstart" || w == "panmove");
    if !gesture {
        return hits;
    }
    each_line(code, |n, line| {
        let ll = lower(line);
        let anim = ll.contains("@keyframes") || ll.contains("animation:");
        let near_gesture = file_has(&ll, &["drag", "swipe", "gesture", "onpointermove", "ontouchmove", "panstart", "panmove"])
            || ll.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w == "pan")
            || commentless_near(code, n, 4, &["drag", "swipe", "gesture", "panstart"]);
        if anim && near_gesture && !is_comment(line) && !ll.contains("animation: none") && !ll.contains("animation:none") {
            hits.push(hit_msg(n, line, "keyframe animation on something a gesture can touch — CSS transitions and springs only".into()));
        }
    });
    hits
}

fn check_dismiss_velocity(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let l = lower(code);
    if !file_has(&l, &["dismiss", "close()", "onclose", "swipe"]) {
        return hits;
    }
    let has_velocity_check = file_has(&l, &["velocity", "elapsed"]);
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let ll = lower(line);
        let decides = file_has(&ll, &["dismiss", "close", "onclose"]);
        let distance_only = file_has(&ll, &["offset.", "distance", "clienty", "translationy"]) && ll.contains('>');
        if decides && distance_only && !has_velocity_check {
            hits.push(hit_msg(n, line, "distance-only dismissal — flicks feel ignored. Dismiss on distance (~40–50% of travel) OR velocity (|distance|/elapsedMs > ~0.11)".into()));
        }
    });
    hits
}

fn check_pointer_capture(code: &str) -> Vec<Hit> {
    let l = lower(code);
    let drag_handlers = file_has(&l, &["onpointerdown", "onpointermove", "ontouchstart", "ontouchmove", "onmousedown"]);
    let captures = file_has(&l, &["setpointercapture", "releasepointercapture"]);
    if drag_handlers && !captures {
        let first = code
            .lines()
            .position(|line| {
                let ll = lower(line);
                file_has(&ll, &["onpointerdown", "ontouchstart", "onmousedown"])
            })
            .unwrap_or(0)
            + 1;
        return vec![hit_msg(first, "drag handler", "drag handlers without setPointerCapture — capture once dragging starts so it continues outside bounds".into())];
    }
    Vec::new()
}

fn check_transition_while_finger_down(code: &str) -> Vec<Hit> {
    let l = lower(code);
    let dragging = file_has(&l, &["swiping", "isdragging", "ondrag", "dragging"]);
    let guards = file_has(&l, &["transition: none", "transition:none", "data-swiping", "isdragging", "dragging"]);
    if dragging && l.contains("transition") && !file_has(&l, &["transition: none", "transition:none"]) {
        let first = code
            .lines()
            .position(|line| lower(line).contains("transition"))
            .unwrap_or(0)
            + 1;
        return vec![hit_msg(first, "transition during drag", "transition active while the finger is down — the element trails the finger. Kill it during the drag ([data-swiping] { transition: none })".into())];
    }
    let _ = guards;
    Vec::new()
}

fn check_exit_matches_entry(code: &str) -> Vec<Hit> {
    let mut ins: Vec<String> = Vec::new();
    let mut outs: Vec<String> = Vec::new();
    let mut first_line = 0;
    each_line(code, |n, line| {
        for (needle, into) in [("fadein", &mut ins), ("fadeout", &mut outs)] {
            let l = lower(line);
            let mut rest = l.as_str();
            while let Some(pos) = rest.find(needle) {
                let tail = &rest[pos + needle.len()..];
                let word: String = tail
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric())
                    .collect();
                if !word.is_empty() {
                    into.push(word);
                    if first_line == 0 {
                        first_line = n;
                    }
                }
                rest = tail;
            }
        }
    });
    if ins.is_empty() || outs.is_empty() {
        return Vec::new();
    }
    let mismatch = ins.iter().all(|i| !outs.contains(i)) && outs.iter().all(|o| !ins.contains(o));
    if mismatch {
        return vec![hit_msg(first_line, "FadeIn*/FadeOut* mismatch", format!("enter {:?} but exit {:?} — an exit matches its entry (symmetric paths make swipe-to-dismiss discoverable)", ins, outs))];
    }
    Vec::new()
}

fn check_input_lockout(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        let lock = l.contains("pointer-events: none") || l.contains("pointerevents: none");
        if lock && (near(code, n, 2, &["transition", "animat", "duration"]) || file_has(&l, &["transition", "animat"])) {
            hits.push(hit_msg(n, line, "input locked out during a transition — never lock out input; animate from the presentation (live) value".into()));
        }
    });
    hits
}

// --------------------------------------------------------- performance ----

fn check_transition_all(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        let bad = (l.contains("transition:") || l.contains("transition=") || l.contains("transition-property"))
            && (l.contains(": all")
                || l.contains(" all ")
                || l.contains("\"all\"")
                || l.contains("'all'")
                || l.trim_end().ends_with("all"));
        if bad {
            hits.push(hit_msg(n, line, "`transition: all` is always a finding — it animates whatever changes next (including layout)".into()));
        }
    });
    hits
}

/// transform/opacity only. Sanctioned: `clip-path` ("the sanctioned fourth"),
/// measured `height` for accordions, RN `width` on absolutely-positioned
/// childless elements (tab pill / progress fill), the picker highlight.
const LAYOUT_PROPS: &[&str] = &[
    "width", "height", "top", "left", "right", "bottom", "margin", "padding",
    "font-size", "line-height", "letter-spacing", "flex-basis", "border-width", "gap", "flex",
];

fn check_layout_props(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let file = lower(code);
    let accordion_ctx = file_has(&file, &["accordion", "collapsible", "disclosure"]);
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        if l.contains("clip-path") && !file_has(&l, &["width:", "height:"]) {
            return; // the sanctioned fourth
        }
        if l.contains("picker") {
            return; // documented deliberate exception (PICKER.md)
        }
        let cssish = l.contains("transition") || l.contains("animation") || l.contains("@keyframes");
        let jsish = file_has(&l, &["animate", "initial", "exit", "variants", "withtiming", "withspring", "interpolate", "gsap.", "timeline(", "tween(", "fromto(", "tl.to(", "tl.from("])
            || near(code, n, 4, &["gsap.", "timeline(", "fromto(", "tween(", "withtiming", "withspring", "animate"]);
        if !cssish && !jsish {
            return;
        }
        for p in LAYOUT_PROPS {
            let prop_pat = format!("{p}:");
            let quoted = format!("\"{p}\"");
            let braced = format!("{{{p}");
            let bare = l
                .split(|c: char| {
                    c == ' ' || c == ',' || c == '(' || c == ')' || c == '{' || c == '}' || c == ':' || c == '"'
                })
                .any(|w| w == *p);
            let present = l.contains(&prop_pat) || l.contains(&quoted) || l.contains(&braced) || (cssish && bare);
            if !present {
                continue;
            }
            if *p == "height" && accordion_ctx {
                hits.push(hit_msg(n, line, "height animation — tolerated only for accordions (no transform equivalent)".into()));
            } else if *p == "height" {
                hits.push(hit_msg(n, line, "height animation triggers layout + paint + composite — tolerated only for accordions".into()));
            } else if *p == "width" && file_has(&l, &["absolute"]) {
                hits.push(hit_msg(n, line, "width animation — sanctioned only on absolutely-positioned childless elements (tab pill, progress fill) and the picker highlight".into()));
            } else {
                hits.push(hit_msg(n, line, format!("animating `{p}` triggers layout + paint + composite — use transform/opacity (clip-path is the sanctioned fourth)")));
            }
            break;
        }
    });
    hits
}

fn check_paint_heavy(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        if class_string(&l) {
            return;
        }
        let animates = is_real_motion(&l)
            || (file_has(&l, &[".to(", ".from(", ".fromto(", ".set("]) && l.trim_start().starts_with('.'))
            || file_has(&l, &["gsap.", "timeline(", "tween(", "fromto(", "withtiming", "withspring"])
            || near(code, n, 12, &["gsap.", "timeline(", "fromto(", "tween(", "withtiming", "withspring", "animate", "tl.", ".to(", ".from("]);
        if !animates {
            return;
        }
        // precise property forms — `transition-colors` CONTAINS "color"!
        let paint = [
            ("box-shadow", "box-shadow"),
            ("boxshadow", "box-shadow"),
            ("border-radius", "border-radius"),
            ("backdrop-filter", "backdrop-filter"),
            ("filter:", "filter"),
            ("color:", "color"),
            ("\"color\"", "color"),
            ("'color'", "color"),
        ];
        for (needle, label) in paint {
            if l.contains(needle) && !l.contains("transition-colors") && !l.contains("-colors") {
                hits.push(hit_msg(n, line, format!("animating `{label}` repaints every frame — prefer transform/opacity, or pre-baked states")));
                break;
            }
        }
    });
    hits
}
fn check_blur_ceiling(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        for args in fn_args(&lower(line), "blur") {
            // blur(30px) — the unit suffix must not defeat the number parse
            if let Some(vals) = floats(&args.replace("px", "")) {
                if let Some(&px) = vals.first() {
                    if px >= 20.0 {
                        hits.push(hit_msg(n, line, format!("blur({px}px) over the 20px ceiling — heavy blur is expensive (especially Safari); 2–5px is enough to soften a crossfade")));
                    }
                }
            }
        }
    });
    hits
}

fn check_css_var_transform(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    // vars the file writes element-direct (ref.style.setProperty) are the
    // blessed pattern — their CSS consumers must stay silent
    let l = lower(code);
    let mut blessed: Vec<String> = Vec::new();
    for line in l.lines() {
        if line.contains("setproperty('--") || line.contains("setproperty(\"--") {
            for q in ['\'', '"'] {
                if let Some(a) = line.find("setproperty(") {
                    let tail = &line[a + 12..];
                    if let Some(b) = tail.find(q) {
                        let after = &tail[b + 1..];
                        if let Some(c) = after.find(q) {
                            let name: String = after[..c].trim_start_matches('-').to_string();
                            if !name.is_empty() {
                                blessed.push(name);
                            }
                        }
                    }
                }
            }
        }
    }
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let ll = lower(line);
        // transform-origin is not a transform
        if ll.contains("transform-origin") || ll.contains("transformorigin") {
            return;
        }
        if file_has(&ll, &["translate", "transform"]) && ll.contains("var(--") {
            // blessed element-direct vars (may be set from a sibling file's
            // ref) and Tailwind's --tw-* framework internals stay silent
            let uses_blessed = blessed.iter().any(|v| ll.contains(&format!("var(--{v}")))
                || ll.contains("var(--tw-");
            if uses_blessed {
                return;
            }
            hits.push(hit_sev(n, line, "transform driven by an inherited CSS variable — one style recalc per descendant per frame (element-direct writes — ref.style.setProperty — are the sanctioned way)".into(), Severity::Info));
            return;
        }
        if (ll.contains("setproperty('--") || ll.contains("setproperty(\"--"))
            && file_has(&ll, &["documentelement", "document.body", "parentelement", "parentnode", "parentelement."])
        {
            hits.push(hit_msg(n, line, "driving a child's transform from a CSS variable on an ancestor — set transform on the element directly".into()));
        }
    });
    hits
}

fn check_main_thread_motion(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        for p in ["layoutid", "layout=", "layout ", "onupdate", "transformtemplate", "inertia"] {
            if l.contains(p) && (l.contains("motion") || l.contains("layout") || l.contains("onupdate") || l.contains("transform")) {
                let label = p.trim();
                hits.push(hit_msg(n, line, format!("`{label}` runs on the main thread in every version of Motion — keep it off busy pages (navigation/loading)")));
                break;
            }
        }
    });
    hits
}

const NON_SETTERS: &[&str] = &[
    "setpointercapture", "releasepointercapture", "setselectionrange", "setinterval", "settimeout",
    "setimmediate", "setattribute", "setproperty", "setstate", "settings",
];

fn check_setstate_per_frame(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let frame_ctx = ["requestanimationframe", "useframe", "onupdate", "ticker.add", "pointermove", "onscroll", "scrollhandler"];
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        // line-level gating: the setter call must sit IN the per-frame window,
        // not merely somewhere in a file that scrolls
        if !near(code, n, 3, &frame_ctx) {
            return;
        }
        // declarations and method calls on objects are not React state
        if l.contains("usestate") || l.contains("usetransition") || l.contains(".set") || l.contains("await ") {
            return;
        }
        if l.trim_start().starts_with("const ") || l.trim_start().starts_with("let ") || l.contains("], [") {
            return; // `const setTimer = …`, dependency arrays
        }
        for word in line.split(|c: char| !(c.is_ascii_alphanumeric())) {
            if word.len() > 4 && word.starts_with("set") && word[3..4].chars().all(|c| c.is_ascii_uppercase()) {
                let lw = word.to_ascii_lowercase();
                if NON_SETTERS.contains(&lw.as_str()) {
                    continue;
                }
                // only setter CALLS: `setX(`
                let after = &line[line.find(word).unwrap() + word.len()..];
                if !after.trim_start().starts_with('(') {
                    continue;
                }
                hits.push(hit_msg(n, line, format!("{word}( in a per-frame handler — one render per frame blows the 16.7ms budget; write refs/motion values/shared values instead")));
                break;
            }
        }
    });
    hits
}

fn check_will_change(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        if l.contains("will-change") {
            if l.trim_start().starts_with('*') {
                hits.push(hit_msg(n, line, "will-change on * — never promote the whole tree".into()));
                return;
            }
            let props = l.split(':').nth(1).unwrap_or("");
            if props.split(',').count() > 2 {
                hits.push(hit_msg(n, line, "will-change with many properties — promote sparingly, right before the animation, drop it after (every layer costs GPU memory)".into()));
            }
        }
    });
    hits
}

// ------------------------------------------------------ accessibility ----

fn check_reduced_motion(code: &str) -> Vec<Hit> {
    let l = lower(code);
    let has_motion = code.lines().any(|line| {
        let ll = lower(line);
        is_real_motion(&ll)
            && file_has(&ll, &[
                "transform", "translate", "scale", "rotate", "keyframes", "fadein", "fadeout",
                "slide", "x:", "y:", "height", "width", "clip-path", "clippath", "whileinview",
                "entrance", "enter", "exit", "ypercent", "gsap", "scrolltrigger", "fromto",
            ])
    });
    let handles = file_has(&l, &[
        "prefers-reduced-motion", "reducedmotion", "reduced_motion", "usereducemotion", "reducemotion:",
    ]);
    if has_motion && !handles {
        let (ln, excerpt) = code
            .lines()
            .enumerate()
            .find(|(_, line)| {
                let ll = lower(line);
                is_real_motion(&ll)
                    && file_has(&ll, &[
                        "transform", "translate", "scale", "rotate", "keyframes", "fadein", "fadeout",
                        "slide", "x:", "y:", "height", "width", "clip-path", "clippath", "whileinview",
                        "entrance", "enter", "exit", "ypercent", "gsap", "scrolltrigger", "fromto",
                    ])
            })
            .map(|(i, line)| (i + 1, clip(line)))
            .unwrap_or((1, clip(code.lines().next().unwrap_or(""))));
        return vec![Hit {
            line: ln,
            excerpt,
            message: Some("file animates but never checks prefers-reduced-motion — reduced motion ships with the animation, not as a follow-up (fewer and gentler, not zero)".into()),
            severity: None,
        }];
    }
    Vec::new()
}

fn check_reduced_motion_zero(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let lines: Vec<&str> = code.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if lower(line).contains("prefers-reduced-motion") {
            let window = lines[i..(i + 15).min(lines.len())].join("\n").to_ascii_lowercase();
            if window.contains("animation: none") && window.contains("transition: none") {
                hits.push(hit_msg(i + 1, line, "reduced-motion block removes all feedback — reduced means fewer and gentler, not zero (keep opacity/color at fade 0.2s ease)".into()));
            }
        }
    }
    hits
}

fn check_hover_gate(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let l = lower(code);
    if file_has(&l, &["(hover: hover)", "hover: hover", "(hover:hover"]) {
        return hits;
    }
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let ll = lower(line);
        let js_hover = (file_has(&ll, &["mouseenter", "mouseover", "onmouseenter"])
            || near(code, n, 12, &["mouseenter", "mouseover", "onmouseenter"]))
            && (file_has(&ll, &["gsap.", "gsap", "animate", "timeline(", "tween("])
                || near(code, n, 12, &["gsap.", "animate", "timeline(", "tween(", "gsap"]));
        if !ll.contains(":hover") || class_string(&ll) {
            if !js_hover {
                return;
            }
        }
        if file_has(&ll, &["transform", "scale", "translate"]) {
            hits.push(hit_sev(n, line, "ungated :hover motion — sticks on touch devices; gate with @media (hover: hover) and (pointer: fine)".into(), Severity::Error));
        } else if ll.contains("transition") {
            hits.push(hit_msg(n, line, "ungated :hover transition — sticks on touch devices; gate with @media (hover: hover) and (pointer: fine) (:active needs no gating)".into()));
        }
    });
    hits
}

fn check_reduced_transparency(code: &str) -> Vec<Hit> {
    let l = lower(code);
    let frosty = file_has(&l, &["backdrop-filter", "rgba(255, 255, 255, 0.", "saturate("]);
    let handles = file_has(&l, &["prefers-reduced-transparency", "prefers-contrast"]);
    if frosty && !handles {
        let first = code
            .lines()
            .position(|line| lower(line).contains("backdrop-filter"))
            .unwrap_or(0)
            + 1;
        return vec![hit_msg(first, "translucent surface", "frost with no prefers-reduced-transparency / prefers-contrast fallback — offer a frost-free solid surface".into())];
    }
    Vec::new()
}

// ---------------------------------------------------- frequency & purpose ----

/// A line that really animates — excludes React's scheduler vocabulary
/// (`startTransition`/`useTransition`) and config keys like `animationSpeed`.
fn is_real_motion(l: &str) -> bool {
    if is_comment(l) {
        return false;
    }
    let has = (has_token(l, "transition") && !l.contains("transition=\""))
        || has_token(l, "animation")
        || l.contains("@keyframes")
        || has_token(l, "animate")
        || l.contains("gsap.")
        || l.contains("motion.")
        || l.contains("withtiming")
        || l.contains("withspring")
        || has_token(l, "fadein")
        || has_token(l, "gsap");
    has
}

fn check_keyboard_animation(code: &str) -> Vec<Hit> {
    let l = lower(code);
    let hotkey_words = ["hotkey", "shortcut", "onkeydown", "cmd+k", "meta+k", "ctrl+k", "⌘", "command palette", "commandpalette", "cmdk"];
    if !file_has(&l, &hotkey_words) {
        return Vec::new();
    }
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        let ll = lower(line);
        if is_comment(line) || !is_real_motion(&ll) {
            return;
        }
        // the keyboard context must be at the line or close by — not just
        // somewhere in the same file
        if ll.contains("hotkey") || near(code, n, 5, &hotkey_words) {
            hits.push(hit_msg(n, line, "keyboard-initiated actions are a disqualifier, not a judgment call — no animation (100×/day tier; Raycast has none and that is correct)".into()));
        }
    });
    hits
}

fn check_stagger_high_frequency(code: &str) -> Vec<Hit> {
    let high_freq = ["command palette", "commandpalette", "palette", "dropdown", "menu", "tabs", "hotkey"];
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        let ll = lower(line);
        if is_comment(line) {
            return;
        }
        // the line must APPLY a group delay — a var named …-stagger or a class
        // .staggered-reveal is naming, not a high-frequency stagger
        let applies_delay = (has_token(&ll, "animation-delay") || has_token(&ll, "transition-delay") || has_token(&ll, "delay"))
            && (ll.contains("calc(") || ll.contains('*') || ll.contains("index") || ll.contains("stagger"));
        if applies_delay && near(code, n, 5, &high_freq) {
            hits.push(hit_msg(n, line, "stagger on high-frequency or keyboard-triggered UI — items appear together or not at all".into()));
        }
    });
    hits
}

fn check_fade_everything(code: &str) -> Vec<Hit> {
    let l = lower(code);
    let mut hits = Vec::new();
    let fades = ["whileinview", "usescroll", "intersectionobserver", "fade-in", "fadein", "animate-in", "useinview"]
        .iter()
        .map(|p| l.matches(p).count())
        .sum::<usize>();
    if fades >= 3 {
        let first = code
            .lines()
            .position(|line| {
                let ll = lower(line);
                file_has(&ll, &["whileinview", "fade", "inview", "intersectionobserver"])
            })
            .unwrap_or(0)
            + 1;
        hits.push(hit_msg(first, "repeated scroll fade-ins", "fade-in on every section — sometimes the best animation is no animation; the delight budget belongs to rare/first-time moments".into()));
    }
    if (l.contains("whileinview") || l.contains("useinview") || l.contains("intersectionobserver"))
        && !l.contains("once: true")
        && !l.contains("once:true")
        && !l.contains("unobserve")
    {
        hits.push(hit_msg(1, "scroll reveal without once", "scroll reveal that re-fires holds content back from fast scrollers — trigger it once ({ once: true, margin: \"-100px\" })".into()));
    }
    hits
}

fn check_hover_scale_cards(code: &str) -> Vec<Hit> {
    let l = lower(code);
    if file_has(&l, &["hover:scale", "hover:lift", "hover:-translate-y", "hover:shadow-lg"]) && file_has(&l, &["card"]) {
        let first = code
            .lines()
            .position(|line| file_has(&lower(line), &["hover:scale", "hover:lift", "hover:-translate"]))
            .unwrap_or(0)
            + 1;
        return vec![hit_msg(first, "hover scale on card", "hover scale/lift on cards that aren't the primary action — reduce to color/opacity ≤150ms".into())];
    }
    Vec::new()
}

fn check_infinite_loops(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let l = lower(code);
    let loader_ctx = file_has(&l, &["loader", "spinner", "progress", "loading", "skeleton"]);
    if loader_ctx {
        return hits;
    }
    each_line(code, |n, line| {
        let ll = lower(line);
        if (ll.contains("infinite") || ll.contains("repeat: infinity") || ll.contains("repeat: -1"))
            && !is_comment(line)
        {
            hits.push(hit_msg(n, line, "infinite animation on persistent UI (pulsing badges, glowing borders) — run once or keep the static end state".into()));
        }
    });
    hits
}

// -------------------------------------------------------- choreography ----

fn check_uniform_stagger(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        let css_uniform = l.contains("animation-delay") && file_has(&l, &["calc(", "* var(", "* i", "i *", "* index", "index *"]);
        let js_uniform = (l.contains("delay:") || l.contains("delay ="))
            && file_has(&l, &["index *", "* index", "i *", "* i", "idx *"]);
        if css_uniform {
            hits.push(hit_sev(n, line, "identical animation-delay step across siblings — uniform steps read like linear; vary by importance (shrinking gaps: 120ms then 80ms)".into(), Severity::Error));
        } else if js_uniform && !l.contains("stagger(") {
            hits.push(hit_sev(n, line, "uniform per-index delay — vary by importance (shrinking gaps read as a wave, not a metronome); stagger(0.06, { ease: \"easeOut\" }) is the sanctioned helper".into(), Severity::Warning));
        }
    });
    hits
}

fn check_stagger_budget(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        if !file_has(&l, &["delay", "stagger"]) {
            return;
        }
        // `stagger(0.1)` / `index * 0.1` / `delay: index * 120`
        for args in fn_args(&l, "stagger") {
            if let Some(vals) = floats(args) {
                if let Some(&step) = vals.first() {
                    let ms = if step < 1.0 { step * 1000.0 } else { step };
                    if ms > 80.0 {
                        hits.push(hit_msg(n, line, format!("stagger step {:.0}ms over the 80ms budget — 30–80ms between items in product UI, total under ~300ms (first ~5 only)", ms)));
                    }
                }
            }
        }
        if let Some(pos) = l.find('*') {
            let tail = &l[pos + 1..];
            let num: String = tail.trim_start().chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            if let Ok(step) = num.parse::<f64>() {
                let ms = if step < 1.0 { step * 1000.0 } else { step };
                if ms > 80.0 && file_has(&l, &["delay"]) {
                    hits.push(hit_msg(n, line, format!("per-item delay step {:.0}ms over the 80ms budget — 30–80ms between items, total under ~300ms (first ~5 only)", ms)));
                }
            }
        }
    });
    hits
}

fn check_choreography_blocks(code: &str) -> Vec<Hit> {
    let l = lower(code);
    let staggered = file_has(&l, &["stagger", "animation-delay", "delay: index", "delay: i "]);
    if !staggered {
        return Vec::new();
    }
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if lower(line).contains("pointer-events: none") && !is_comment(line) {
            hits.push(hit_msg(n, line, "delayed items intercepting input — everything on screen must be clickable as soon as it's visible; choreography never blocks".into()));
        }
    });
    hits
}

fn check_fill_mode(code: &str) -> Vec<Hit> {
    let l = lower(code);
    let shorthand_both = code.lines().any(|ln| {
        let ll = lower(ln);
        ll.contains("animation") && ll.contains(" both")
    });
    if l.contains("animation-delay")
        && !(file_has(&l, &["fill-mode", "fillmode", "forwards", "backwards", "steps("]) || shorthand_both)
    {
        let first = code
            .lines()
            .position(|line| lower(line).contains("animation-delay"))
            .unwrap_or(0)
            + 1;
        return vec![hit_msg(first, "animation-delay without fill-mode", "delayed keyframes without animation-fill-mode: both flash their final state during the delay".into())];
    }
    Vec::new()
}

fn check_poplayout_exit(code: &str) -> Vec<Hit> {
    let l = lower(code);
    if l.contains("animatepresence") && l.contains("exit") && !file_has(&l, &["mode=", "poplayout"]) {
        let first = code
            .lines()
            .position(|line| lower(line).contains("animatepresence"))
            .unwrap_or(0)
            + 1;
        return vec![hit_msg(first, "AnimatePresence without mode", "exiting element keeps taking space while it animates out — use mode=\"popLayout\" (or mode=\"wait\" for two rich states in a size-changing container); don't reverse-stagger exits".into())];
    }
    Vec::new()
}

// ----------------------------------------------------------- mobile web ----

fn check_zoom_disable(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        let l = lower(line);
        if l.contains("user-scalable=no") || l.contains("user-scalable=0") || l.contains("maximum-scale=1") {
            hits.push(hit_msg(n, line, "viewport zoom locked — accessibility failure; fix the input font size (the actual cause) instead".into()));
        }
    });
    hits
}

fn check_input_zoom(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        if class_string(&l) || l.trim_start().starts_with('"') || l.trim_start().starts_with('\'') {
            return;
        }
        let inputish = has_token(&l, "input")
            && !file_has(&l, &["border-input", "input-", "pointer-events"])
            || file_has(&l, &["textarea"])
            || (has_token(&l, "select") && !file_has(&l, &["select-none", "user-select", "select_disabled"]));
        if !inputish {
            return;
        }
        for px in ["10px", "11px", "12px", "13px", "14px", "15px"] {
            if l.contains(px) {
                hits.push(hit_msg(n, line, format!("{px} on an input zooms the page on iOS focus and never zooms back out — 16px minimum (or scope up via @media (pointer: coarse))")));
                return;
            }
        }
        if l.contains("text-xs") || l.contains("text-sm") {
            hits.push(hit_msg(n, line, "sub-16px text on an input zooms the page on iOS focus — use text-base (16px) or scope up via @media (pointer: coarse)".into()));
        }
    });
    hits
}

fn check_100vh(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        let bad = l.contains("100vh") || l.contains("h-screen") || l.contains("min-h-screen");
        // the sanctioned fallback line: 100vh alongside dvh/svh
        if bad && !file_has(&l, &["dvh", "svh"]) {
            hits.push(hit_msg(n, line, "100vh breaks on mobile browsers with dynamic chrome — app shell: 100dvh; hero: 100svh (lvh is the old vh)".into()));
        }
    });
    hits
}

fn check_dvh_on_hero(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        let l = lower(line);
        if file_has(&l, &["dvh"]) && file_has(&l, &["hero", "banner", "landing", "marketing"]) {
            hits.push(hit_msg(n, line, "dvh on a hero/marketing surface — dvh resizes mid-scroll and shifts layout; svh is stable (dvh is for full-screen overlays tracking the toolbar)".into()));
        }
    });
    hits
}

fn check_tap_highlight(code: &str) -> Vec<Hit> {
    let l = lower(code);
    let pressable = file_has(&l, &[":active", "tappable", "<button", "role=\"button\""]);
    if pressable && !l.contains("tap-highlight-color") {
        let first = code
            .lines()
            .position(|line| file_has(&lower(line), &[":active", "<button", "tappable"]))
            .unwrap_or(0)
            + 1;
        return vec![hit_msg(first, "tap flash", "no -webkit-tap-highlight-color: transparent — the gray tap flash is the loudest 'this is a website' signal".into())];
    }
    Vec::new()
}

fn check_touch_action(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let l = lower(code);
    let pressable = file_has(&l, &["button", "[role", ".btn", ":link", "tappable", "<button"]);
    if pressable && !l.contains("touch-action") && stylesheetish(&l) {
        let first = code
            .lines()
            .position(|line| file_has(&lower(line), &[":active", "<button"]))
            .unwrap_or(0)
            + 1;
        hits.push(hit_msg(first, "buttons without touch-action", "no touch-action: manipulation on buttons/links — leaves the 300ms tap delay on".into()));
    }
    if l.contains("touch-action: none") && file_has(&l, &["carousel", "scroll", "swipe"]) {
        each_line(code, |n, line| {
            if lower(line).contains("touch-action: none") {
                hits.push(hit_msg(n, line, "touch-action: none on something scrollable — name what the browser keeps: pan-y (horizontal carousel), pan-x (vertical sheet handle)".into()));
            }
        });
    }
    hits
}

fn check_touchmove_prevent(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let l = lower(code);
    if l.contains("touchmove") {
        each_line(code, |n, line| {
            let ll = lower(line);
            if ll.contains("passive: true") {
                return; // a passive listener cannot preventDefault at all
            }
            if ll.contains("touchmove") || (near(code, n, 3, &["touchmove"]) && ll.contains("preventdefault()")) {
                if ll.contains("preventdefault") || near(code, n, 3, &["preventdefault"]) {
                    hits.push(hit_msg(n, line, "touchmove + preventDefault() to stop overscroll — blocks scrolling and forces non-passive listeners; use overscroll-behavior".into()));
                }
            }
        });
    }
    hits
}

fn check_user_select_body(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let lines: Vec<&str> = code.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let l = lower(line);
        if l.contains("user-select") && l.contains("none") {
            let lookback = lines[i.saturating_sub(3)..i].join(" ").to_ascii_lowercase();
            if file_has(&lookback, &["body {", "html {", "html,body", "body,", "html,"])
                && !file_has(&lookback, &["button", "control", "btn", "role="])
            {
                hits.push(hit_msg(i + 1, line, "user-select: none on body/html — users copy addresses, error messages, order numbers (fine on buttons/controls)".into()));
            }
        }
    }
    hits
}

fn check_viewport_fit(code: &str) -> Vec<Hit> {
    let l = lower(code);
    let htmlish = file_has(&l, &["<html", "<meta", "<!doctype"]);
    if htmlish && l.contains("env(safe-area-inset") && !l.contains("viewport-fit=cover") {
        let first = code
            .lines()
            .position(|line| lower(line).contains("env(safe-area-inset"))
            .unwrap_or(0)
            + 1;
        return vec![hit_msg(first, "env(safe-area-inset-…)", "safe-area insets without viewport-fit=cover in the viewport meta are all 0px — add it, with env(…, 0px) fallbacks in calc()".into())];
    }
    Vec::new()
}

// ---------------------------------------------------------- layout shift ----

fn check_img_dimensions(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        let l = lower(line);
        if l.contains("<img") && !is_comment(line) {
            let sized = file_has(&l, &["width=", "aspect-ratio", "aspectratio", "size=", "classname", "class=", "style="]);
            let next_is_sized = code
                .lines()
                .skip(n)
                .take(5)
                .any(|l2| file_has(&lower(l2), &["width=", "width:", "fill", "aspect", "size=", "classname", "class=", "style="]));
            if !sized && !next_is_sized {
                hits.push(hit_msg(n, line, "img without intrinsic dimensions/aspect-ratio — the browser can't derive the aspect ratio before a byte arrives (width/height attrs + height: auto; max-width: 100%)".into()));
            }
        }
    });
    hits
}

fn check_fade_mask_shift(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let l = lower(code);
    let fades = file_has(&l, &["fade", "animate-in", "whileinview"]);
    each_line(code, |n, line| {
        let ll = lower(line);
        if file_has(&ll, &["min-height: 100vh", "min-h-screen", "min-height:100vh"]) && fades {
            hits.push(hit_msg(n, line, "hiding a jump behind a min-height wrapper + fade — never hide, fade or delay content to mask a shift (a fade on content that moves is a slower jump)".into()));
        }
    });
    hits
}

fn check_font_metrics(code: &str) -> Vec<Hit> {
    let l = lower(code);
    if l.contains("font-display:") && !file_has(&l, &["size-adjust", "ascent-override", "descent-override"]) {
        let first = code
            .lines()
            .position(|line| lower(line).contains("font-display"))
            .unwrap_or(0)
            + 1;
        return vec![hit_msg(first, "@font-face without metric overrides", "web font swap shifts layout without a metric-matched fallback — size-adjust/ascent-override/descent-override (generated values, don't guess) + preload the weights used above the fold".into())];
    }
    Vec::new()
}

fn check_tabular_nums(code: &str) -> Vec<Hit> {
    let l = lower(code);
    let live_numbers = file_has(&l, &["intl.numberformat", "tolocalestring", "relativetimeformat", "setinterval", "count"]);
    if live_numbers && !l.contains("tabular-nums") && !l.contains("tabularnums") {
        let first = code
            .lines()
            .position(|line| {
                let ll = lower(line);
                file_has(&ll, &["intl.numberformat", "tolocalestring", "count"])
            })
            .unwrap_or(0)
            + 1;
        return vec![hit_msg(first, "live numbers without tabular-nums", "updating numbers without font-variant-numeric: tabular-nums jitter as digits change width".into())];
    }
    Vec::new()
}

fn check_scrollbar_gutter(code: &str) -> Vec<Hit> {
    let l = lower(code);
    let scroll_lock = file_has(&l, &["overflow: hidden", "overflow-hidden", "scrolllock", "scroll-lock"]);
    if scroll_lock && !l.contains("scrollbar-gutter") && l.contains("body") {
        let first = code
            .lines()
            .position(|line| file_has(&lower(line), &["overflow: hidden", "overflow-hidden"]))
            .unwrap_or(0)
            + 1;
        return vec![hit_msg(first, "scroll lock without scrollbar-gutter", "locking scroll removes the scrollbar and shifts the page ~15px — scrollbar-gutter: stable on html (or padding-right compensation)".into())];
    }
    Vec::new()
}

fn check_hydration_null(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        if l.contains("return null") && file_has(&l, &["mounted", "hydrated", "isloaded", "isready", "!data"])
            || (l.contains("return null") && near(code, n, 2, &["mounted", "hydrated", "isloaded"]))
        {
            hits.push(hit_msg(n, line, "render-gating on mount — hydration swaps content and shifts layout; render a server-safe placeholder at the final size".into()));
        }
    });
    hits
}

// ------------------------------------------------------ worst-case data ----

fn check_word_break(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        let l = lower(line);
        if l.contains("word-break: break-all") || l.contains("word-break:break-all") {
            hits.push(hit_msg(n, line, "word-break: break-all shatters headings mid-word — overflow-wrap: anywhere (breaks only when it has to)".into()));
        }
    });
    hits
}

fn check_grapheme_initials(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        // `x.charAt(0).toUpperCase() + x.slice(1)` is title-casing, not initials
        let capitalize = l.contains(".slice(1") || l.contains(".slice(0, 1)") && l.contains("touppercase");
        if (capitalize && l.contains("charat(0)")) && !l.contains("split") {
            return;
        }
        if file_has(&l, &[".charat(0)", "[0][0]", ".split(' ')[0][0]", ".split(\" \")[0][0]"]) {
            hits.push(hit_msg(n, line, "initials via charAt/indexing — breaks grapheme clusters and suffixes (Jr, II); use Intl.Segmenter, skip suffixes, fall back to an icon".into()));
        }
    });
    hits
}

fn check_img_error_fallback(code: &str) -> Vec<Hit> {
    let l = lower(code);
    if file_has(&l, &["avatar", "profile image"]) && l.contains("<img") && !file_has(&l, &["onerror", "onerror="]) {
        let first = code
            .lines()
            .position(|line| lower(line).contains("<img"))
            .unwrap_or(0)
            + 1;
        return vec![hit_msg(first, "avatar img", "avatar image with no onError fallback — fall back to initials (and object-fit: cover)".into())];
    }
    Vec::new()
}

fn check_ellipsis_title(code: &str) -> Vec<Hit> {
    let l = lower(code);
    let truncates = file_has(&l, &["text-overflow: ellipsis", "truncate", "line-clamp"]);
    if truncates && !file_has(&l, &["title=", "arialabel", "aria-label", "tooltip"]) {
        let first = code
            .lines()
            .position(|line| file_has(&lower(line), &["text-overflow: ellipsis", "truncate"]))
            .unwrap_or(0)
            + 1;
        return vec![hit_msg(first, "truncated text", "truncation with no way to read the rest — add title/tooltip or show the full value somewhere".into())];
    }
    Vec::new()
}

// ------------------------------------------------------- react native ----

fn check_rn_panresponder(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if !is_comment(line) && line.contains("PanResponder") {
            hits.push(hit_msg(n, line, "PanResponder — use Gesture.Pan() from react-native-gesture-handler (declarative, catchable mid-animation)".into()));
        }
    });
    hits
}

fn check_rn_core_animated(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        for p in ["Animated.Value", "Animated.timing", "Animated.spring", "Animated.event"] {
            if line.contains(p) {
                hits.push(hit_msg(n, line, format!("{p} for touch-driven motion — useNativeDriver refuses anything but transform/opacity; Reanimated worklets run on the UI thread")));
                break;
            }
        }
    });
    hits
}

fn check_rn_runonjs(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if !is_comment(line) && line.contains("runOnJS(") {
            hits.push(hit_msg(n, line, "runOnJS( — deprecated in Reanimated 4; use scheduleOnRN from react-native-worklets, at a threshold/onEnd (never per frame)".into()));
        }
    });
    hits
}

fn check_rn_shared_value_jsx(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        if l.contains('<') && (l.contains(".get()") || l.contains(".set(")) {
            hits.push(hit_msg(n, line, "shared value .get()/.set() in JSX/render — read is a stale snapshot, write replays mid-reconciliation; touch shared values only in worklets, handlers and effects".into()));
        }
    });
    hits
}

fn check_rn_entering_virtualized(code: &str) -> Vec<Hit> {
    let l = lower(code);
    if !file_has(&l, &["flatlist", "flashlist", "virtualizedlist"]) {
        return Vec::new();
    }
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if !is_comment(line) && lower(line).contains("entering={") {
            hits.push(hit_msg(n, line, "entering animation on rows in a virtualized list — recycled rows re-fire it on scroll; animate the container or use itemLayoutAnimation".into()));
        }
    });
    hits
}

fn check_rn_extrapolation(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let l = lower(code);
    if !l.contains("interpolate(") {
        return hits;
    }
    let clamps = l.contains("extrapolation.clamp") || l.contains("clamp");
    if clamps {
        return hits;
    }
    each_line(code, |n, line| {
        if !is_comment(line) && lower(line).contains("interpolate(") {
            hits.push(hit_msg(n, line, "interpolate() without Extrapolation.CLAMP on a scroll-driven value — values drive past their range and content slides out".into()));
        }
    });
    hits
}

fn check_rn_builders_in_render(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        if l.contains("entering={") && file_has(&l, &[".duration(", ".delay(", ".easing("]) {
            hits.push(hit_msg(n, line, "inline entering= builder chain in JSX — builders are rebuilt every render; hoist to module scope or useMemo".into()));
        }
    });
    hits
}

fn check_rn_keyboard(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if !is_comment(line) && line.contains("Keyboard.addListener") {
            hits.push(hit_msg(n, line, "Keyboard.addListener + timing animation — the keyboard rides a private system curve; drive UI from its real position (react-native-keyboard-controller)".into()));
        }
    });
    hits
}

fn check_rn_blur_elevation(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        let animated = file_has(&l, &["withtiming", "withspring", "interpolate", "useanimatedstyle"]);
        if animated && (l.contains("elevation") || (l.contains("blurview") && l.contains("intensity"))) {
            hits.push(hit_msg(n, line, "animating BlurView intensity / Android elevation — re-renders the blur/shadow every frame; crossfade a static layer's opacity instead".into()));
        }
    });
    hits
}

fn check_rn_transform_order(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        if l.contains("transform: [{") || l.contains("transform:[{") {
            if let (Some(s), Some(t)) = (l.find("scale"), l.find("translate")) {
                if s < t {
                    hits.push(hit_msg(n, line, "transform array order: scale before translate multiplies the translation — keep translate first unless that's intended".into()));
                }
            }
        }
    });
    hits
}

fn check_rn_toast_insets(code: &str) -> Vec<Hit> {
    let l = lower(code);
    if !file_has(&l, &["toast", "snackbar"]) {
        return Vec::new();
    }
    if file_has(&l, &["insets", "safearea", "safe-area", "useSafeArea"]) {
        return Vec::new();
    }
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        let ll = lower(line);
        if ll.contains("bottom:") && css_times(line).iter().any(|(v, _)| *v > 0.0) && ll.contains("position") || (ll.contains("bottom:") && ll.contains("16")) {
            hits.push(hit_msg(n, line, "toast at a hardcoded bottom offset — safe area insets, always (bottom: insets.bottom + 16)".into()));
        }
    });
    hits
}

fn check_rn_hard_stop(code: &str) -> Vec<Hit> {
    let l = lower(code);
    if !file_has(&l, &["drag", "gesture", "pan", "swipe"]) {
        return Vec::new();
    }
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let ll = lower(line);
        if (ll.contains("math.min(") || ll.contains("math.max(")) && file_has(&ll, &["offset", "y", "x", "translate"]) {
            hits.push(hit_msg(n, line, "hard stop at a boundary — rubber-band instead (constant 0.55; Motion dragElastic ≈ 0.2)".into()));
        }
    });
    hits
}

// ------------------------------------------------------------- swift ----

fn check_swift_withanimation(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) || !line.contains("withAnimation") {
            return;
        }
        if line.contains("Task") || near(code, n, 5, &["task {", "task {", "task{"]) {
            hits.push(hit_msg(n, line, "withAnimation behind an async hop — time-sensitive UI updates must run on the same frame as the gesture/scroll event; keep the state change synchronous and open a Task only for the long work after".into()));
        }
    });
    hits
}

fn check_swift_visual_effect(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        if file_has(&l, &["visualeffect", "ongeometrychange", ".path(in:"]) && l.contains("self.") {
            hits.push(hit_msg(n, line, "self captured in a @Sendable SwiftUI closure (visualEffect / Shape.path(in:) / Layout / onGeometryChange) — runs off the main thread; copy the one value into the capture list ([pulse])".into()));
        }
    });
    hits
}

// --------------------------------------------------- gsap lifecycle ----
// Sources: mehShekari/gsap-motion (MIT) audit rule semantics, rebuilt as
// line/file heuristics. Upstream measured per-rule precision on a 14-project
// corpus (see ATTRIBUTION.md). Rule-wave 1: the lifecycle failures that never
// throw. Remaining upstream rules (stacked-runs, context-safe-*, late-
// transform-origin, …) land in wave 2.

fn reactish(l: &str) -> bool {
    file_has(
        l,
        &["from \"react\"", "from 'react'", "useeffect", "useref", "usestate", "\"use client\"", "useclient"],
    )
}

fn check_gs_orphan_tween(code: &str) -> Vec<Hit> {
    let l = lower(code);
    if !(reactish(&l) && l.contains("gsap.")) {
        return Vec::new();
    }
    let file_ctx = file_has(&l, &["usegsap", "gsap.context", "contextsafe"]);
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let ll = lower(line);
        // creation calls only — plugin registration and imports are setup,
        // not tweens (corpus FP: gsap.registerPlugin lines)
        let creates = file_has(&ll, &["gsap.to(", "gsap.from(", "gsap.fromto(", "gsap.timeline(", "gsap.set("])
            || (file_has(&ll, &[".to(", ".from(", ".fromto("]) && ll.trim_start().starts_with('.'));
        if !creates {
            return;
        }
        // scope-aware exemption: a tween near its context is managed; a tween
        // in a plain useEffect of a context-using file is THE orphan case
        // (ground truth: dot-flow.tsx)
        let ctx_near = near(code, n, 6, &["usegsap", "gsap.context", "contextsafe"]);
        let effect_near = near(code, n, 8, &["useeffect", "onmounted"]);
        if ctx_near || (file_ctx && !effect_near) {
            return;
        }
        {
            hits.push(hit_msg(n, line, "tween created outside useGSAP/gsap.context in React — never reverted, doubled by StrictMode".into()));
        }
    });
    hits
}

const GSAP_PLUGINS: &[&str] = &[
    "scrolltrigger", "flip", "morphsvg", "drawsvg", "motionpath", "draggable", "observer", "splittext", "scrollsmoother",
];

fn check_gs_unregistered_plugin(code: &str) -> Vec<Hit> {
    let l = lower(code);
    if l.contains("gsap.registerplugin") {
        return Vec::new();
    }
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        let ll = lower(line);
        if (ll.contains("from \"gsap/") || ll.contains("from 'gsap/") || ll.contains("require(\"gsap/"))
            && GSAP_PLUGINS.iter().any(|p| ll.contains(p))
        {
            hits.push(hit_msg(n, line, "plugin imported but never passed to gsap.registerPlugin — its properties are silently ignored (if registration lives in another file, waive: GS002-ok — reason)".into()));
        }
    });
    hits
}

fn check_gs_dev_tool(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        let dev_guarded = file_has(&l, &["process.env", "import.meta.env", "dev &&", "isdev"]);
        if (l.contains("markers: true") || l.contains("markers:true")) && !dev_guarded {
            hits.push(hit_msg(n, line, "unconditional ScrollTrigger markers shipped to production".into()));
        }
        if (l.contains("gsapdevtools") || l.contains("motionpathhelper")) && l.contains("import") {
            hits.push(hit_msg(n, line, "dev tooling imported statically — it ships in the bundle".into()));
        }
    });
    hits
}

fn check_gs_never_completes(code: &str) -> Vec<Hit> {
    let l = lower(code);
    let has_oncomplete = code.lines().any(|line| has_token(&lower(line), "oncomplete"));
    if !(has_oncomplete && (l.contains("repeat: -1") || l.contains("repeat:-1") || l.contains("repeat: infinity"))) {
        return Vec::new();
    }
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if !is_comment(line) && has_token(&lower(line), "oncomplete") {
            hits.push(hit_msg(n, line, "onComplete beside a repeat: -1 — the callback can never run".into()));
        }
    });
    hits
}

fn infinite_line(l: &str) -> bool {
    l.contains("repeat: -1") || l.contains("repeat:-1") || l.contains("repeat: infinity") || l.contains("repeat:-1")
}

fn check_gs_eased_loop(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        let l = lower(line);
        if infinite_line(&l) && l.contains("ease") && !file_has(&l, &["ease: \"none\"", "ease: 'none'", "ease:\"none\"", "ease: \"linear\"", "ease: 'linear'"]) {
            hits.push(hit_msg(n, line, "infinite repeat with an ease — the seam becomes visible every loop; use ease: \"none\"".into()));
        }
    });
    hits
}

fn check_gs_eased_scrub(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        let l = lower(line);
        let scrubbed = l.contains("scrub") || near(code, n, 8, &["scrub"]);
        if scrubbed && l.contains("ease") && !file_has(&l, &["ease: \"none\"", "ease: 'none'", "ease:\"none\""]) {
            hits.push(hit_msg(n, line, "easing inside a scrubbed ScrollTrigger — it fights the scrollbar; use ease: \"none\"".into()));
        }
    });
    hits
}

fn check_gs_trigger_per_item(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        let l = lower(line);
        if l.contains("scrolltrigger") && near(code, n, 16, &["foreach", ".map(", "for (", "for(", "each", "{#each"]) {
            hits.push(hit_msg(n, line, "a ScrollTrigger per item in a loop — one trigger + stagger for the group".into()));
        }
    });
    hits
}

fn check_gs_delay_chain(code: &str) -> Vec<Hit> {
    let l = lower(code);
    if !l.contains("gsap") {
        return Vec::new();
    }
    let count = l.matches("delay:").count() + l.matches("delay=").count();
    if count >= 3 {
        let first = code
            .lines()
            .position(|line| lower(line).contains("delay:"))
            .unwrap_or(0)
            + 1;
        return vec![hit_msg(first, "3+ tweens sequenced by delay", "a delay chain is a timeline nobody can retime — build one timeline with labels/relative positions".into())];
    }
    Vec::new()
}

fn check_gs_tween_per_event(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        let handler = file_has(&l, &["pointermove", "mousemove", "onwheel", "wheel", "onscroll", "mouseenter", "mousemove", "addEventListener('scroll'", "addEventListener(\"scroll\""]);
        if l.contains("gsap.") && (handler || near(code, n, 8, &["pointermove", "mousemove", "onwheel", "mouseenter", "onscroll"])) {
            hits.push(hit_msg(n, line, "a tween allocated on every pointer/scroll/wheel event — use quickTo/quickSetter or one tween retargeted".into()));
        }
    });
    hits
}

fn check_gs_barrel_import(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if !is_comment(line) && line.contains("gsap/all") {
            hits.push(hit_msg(n, line, "importing from gsap/all pulls every plugin into the bundle".into()));
        }
    });
    hits
}

fn check_gs_shared_plugin_id(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        let plugin = file_has(&l, &["motionpath", "morphsvg", "path: \"#", "path: '#"]);
        let hardcoded = l.contains("\"#") || l.contains("'#");
        if plugin && hardcoded {
            hits.push(hit_msg(n, line, "hardcoded #id in MotionPath/MorphSVG config — two instances of the component share it; namespace with useId()".into()));
        }
    });
    hits
}

fn check_gs_unowned_loop(code: &str) -> Vec<Hit> {
    let l = lower(code);
    if !infinite_line(&l) || l.contains("pause") {
        return Vec::new();
    }
    let first = code
        .lines()
        .position(|line| infinite_line(&lower(line)))
        .unwrap_or(0)
        + 1;
    vec![hit_msg(first, "repeat: -1", "an infinite repeat nothing pauses keeps the ticker busy off screen — pause on leave, or run once".into())]
}

fn check_gs_matchmedia_branches(code: &str) -> Vec<Hit> {
    let l = lower(code);
    if !l.contains("matchmedia") {
        return Vec::new();
    }
    let no_pref = l.contains("prefers-reduced-motion: no-preference");
    let reduce = l.contains("prefers-reduced-motion: reduce");
    if no_pref != reduce {
        let first = code
            .lines()
            .position(|line| lower(line).contains("matchmedia"))
            .unwrap_or(0)
            + 1;
        return vec![hit_msg(first, "matchMedia with one reduced-motion branch", "register BOTH conditions (no-preference AND reduce) — a reduced-only branch leaves everyone's animation dead".into())];
    }
    Vec::new()
}

// ---- wave 2: lifecycle leaks and per-frame costs. Rules from the upstream
// catalog that map onto core rules are NOT duplicated here — see the mapping
// note on the registry (layout-property→TM018, paint-property→TM019,
// ungated-hover→TM027, state-per-event→TM023).

const FRAME_CTX: &[&str] = &["useframe", "onupdate", "ticker.add", "requestanimationframe", "raf("];

fn check_gs_unmanaged_instance(code: &str) -> Vec<Hit> {
    let l = lower(code);
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let ll = lower(line);
        let creates = file_has(&ll, &[
            "new draggable", "new observer", "scrollsmoother.create", "splittext.create", "new splittext",
        ]);
        if creates && !file_has(&l, &["gsap.context", "usegsap", ".revert()"]) {
            hits.push(hit_msg(n, line, "matchMedia/Observer/Draggable/ScrollSmoother/SplitText created outside a context and never torn down".into()));
        }
    });
    hits
}

fn check_gs_unreverted_context(code: &str) -> Vec<Hit> {
    let l = lower(code);
    if !(l.contains("gsap.context") || l.contains("usegsap")) || l.contains(".revert") {
        return Vec::new();
    }
    let first = code
        .lines()
        .position(|line| {
            let ll = lower(line);
            ll.contains("gsap.context") || ll.contains("usegsap")
        })
        .unwrap_or(0)
        + 1;
    vec![hit_msg(first, "context nothing reverts", "a gsap.context/useGSAP created on mount that nothing reverts leaks every tween it built (revert() restores inline styles)".into())]
}

fn check_gs_ref_read_in_cleanup(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        let l = lower(line);
        let lifecycle = file_has(&lower(code), &["useeffect", "unmount", "ondestroy", "cleanup", "return () =>", "onmounted"]);
        if l.contains("killtweensof") && (l.contains(".current") || l.contains("ref") || l.contains("[") || lifecycle) {
            hits.push(hit_msg(n, line, "killTweensOf(ref.current) — React has already cleared .current at unmount; kill by selector or inside the context".into()));
        }
    });
    hits
}

fn check_gs_tween_per_frame(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        let builds = file_has(&l, &["gsap.to(", "gsap.from(", "gsap.fromto(", "gsap.timeline("]);
        if builds && near(code, n, 3, FRAME_CTX) {
            hits.push(hit_msg(n, line, "a tween built every frame — create it once and retarget (quickTo/quickSetter), or drive a motion value".into()));
        }
    });
    hits
}

fn check_gs_allocation_per_frame(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        let alloc = file_has(&l, &["new vector3", "new vector2", "new color(", "new matrix4", "new quaternion", "new euler", "new three."]);
        let hoisted = file_has(&l, &["useref(", "usememo(", "usestate("]);
        if alloc && !hoisted && near(code, n, 3, FRAME_CTX) {
            hits.push(hit_msg(n, line, "an object allocated every frame in Three.js — hoist the scratch Vector/Color/Matrix out of the loop".into()));
        }
    });
    hits
}

fn check_gs_layout_read_per_frame(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        let reads = file_has(&l, &["getboundingclientrect", "offsetwidth", "offsetheight", "getcomputedstyle", "innerwidth", "innerheight"]);
        if reads && near(code, n, 3, FRAME_CTX) {
            hits.push(hit_msg(n, line, "a layout read in a per-frame callback — forces sync layout each frame; cache it outside the loop".into()));
        }
    });
    hits
}

fn check_gs_late_transform_origin(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        let l = lower(line);
        let from_vars_move = file_has(&l, &["scale", "rotate", "skew"]);
        if file_has(&l, &["transformorigin", "svgorigin"]) && from_vars_move {
            hits.push(hit_msg(n, line, "transform-origin set beside scale/rotate/skew — if the origin sits only in the to-vars, the SVG element lands offset; set it in from-vars or gsap.set it first".into()));
        }
    });
    hits
}

fn check_gs_dangling_listener(code: &str) -> Vec<Hit> {
    let l = lower(code);
    if !l.contains("addeventlistener") || l.contains("removeeventlistener") {
        return Vec::new();
    }
    let first = code
        .lines()
        .position(|line| lower(line).contains("addeventlistener"))
        .unwrap_or(0)
        + 1;
    vec![hit_msg(first, "addEventListener with no removeEventListener", "listeners are not collected by gsap.context — this one dangles (inline arrow handlers cannot be removed at all)".into())]
}

fn check_gs_stacked_from(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    each_line(code, |n, line| {
        if is_comment(line) {
            return;
        }
        // minified bundles: quoted-string extraction is garbage there
        if line.len() > 500 {
            return;
        }
        let l = lower(line);
        if !(l.contains("from(") || l.contains("fromto(")) || l.contains("array.from(") {
            return;
        }
        // target selector/element strings on this line
        for q in ['"', '\''] {
            let mut rest = l.as_str();
            while let Some(a) = rest.find(q) {
                let after = &rest[a + 1..];
                if let Some(b) = after.find(q) {
                    let target = &after[..b];
                    if !target.is_empty() && (target.starts_with('.') || target.starts_with('#') || target.starts_with('[')) {
                        if seen.iter().any(|t| t == target) {
                            hits.push(hit_msg(n, line, format!("a from/fromTo built twice against \"{target}\" — stacked froms fight each other; build once, or kill before rebuilding")));
                        } else {
                            seen.push(target.to_string());
                        }
                    }
                    rest = &after[b + 1..];
                } else {
                    break;
                }
            }
        }
    });
    hits
}

fn check_gs_stacked_runs(code: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    let l = lower(code);
    each_line(code, |n, line| {
        let ll = lower(line);
        if ll.contains("usegsap(")
            && ll.contains('[')
            && !l.contains("revertonupdate")
            && file_has(&l, &["scrolltrigger", "matchmedia", "observer", "draggable"])
        {
            hits.push(hit_msg(n, line, "useGSAP with dependencies rebuilding live instances — without revertOnUpdate each run stacks another ScrollTrigger/Observer".into()));
        }
    });
    hits
}

// ------------------------------------------------------------- registry ----

pub static RULES: &[RuleDef] = &[
    // ---- easing & timing
    RuleDef { id: "TM001", slug: "no-ease-in", severity: Severity::Error, title: "Never ease-in on UI", message: "ease-in starts slow, delaying the exact moment the user is watching", fix: "ease-out (enter/exit) or ease-in-out (on-screen movement) from `get_tokens`", source: "animate/SKILL.md §Easing and duration (STANDARDS.md:27)", check: check_ease_in },
    RuleDef { id: "TM002", slug: "no-weak-builtin-ease", severity: Severity::Warning, title: "Built-in easings are too weak", message: "bare ease/ease-out on a deliberate animation", fix: "the token curves: var(--ease-out) etc. (400ms `ease` Sonner toast is the named exception)", source: "animate/SKILL.md (STANDARDS.md:29)", check: check_weak_builtin_ease },
    RuleDef { id: "TM003", slug: "token-curves-only", severity: Severity::Warning, title: "No approximated values", message: "a hand-rolled cubic-bezier is a forked design system", fix: "`get_tokens` / easing.dev — extend the token set deliberately, never inline", source: "animate/SKILL.md §Hard Rules", check: check_invented_easing },
    RuleDef { id: "TM004", slug: "ui-duration-cap", severity: Severity::Warning, title: "UI motion under 300ms", message: "UI animations stay under 300ms", fix: "per-element budget via `get_tokens({element})`; modals/drawers/sheets/toasts excepted (≤500ms; Sonner toast 400ms ease)", source: "review-animations/STANDARDS.md:49", check: check_duration_ceiling },
    RuleDef { id: "TM005", slug: "element-duration-budget", severity: Severity::Warning, title: "Per-element duration budgets", message: "duration outside the element's budget", fix: "press 100–160ms · tooltip 125–200ms · dropdown 150–250ms · modal/drawer 200–500ms", source: "review-animations/STANDARDS.md:41–47", check: check_element_budget },
    // ---- physicality
    RuleDef { id: "TM006", slug: "no-scale-zero", severity: Severity::Error, title: "Never scale(0)", message: "nothing in the real world appears from nothing", fix: "enter from scale(0.9–0.97) + opacity 0 (canonical: scale(0.95))", source: "review-animations/STANDARDS.md:53", check: check_scale_zero },
    RuleDef { id: "TM007", slug: "no-pure-fade-entrance", severity: Severity::Info, title: "Pure-fade entrances", message: "entrance with no initial transform reads as a blink", fix: "visible shape start (scale 0.9–0.97 + opacity 0); decoration role may fade-only", source: "review-animations (Never Ship)", check: check_pure_fade_entrance },
    RuleDef { id: "TM008", slug: "transform-origin-at-trigger", severity: Severity::Warning, title: "Anchored surfaces scale from the trigger", message: "anchored popovers/menus/tooltips without trigger origin teleport instead of growing", fix: "transform-origin: var(--transform-origin); modals are exempt — do not report them", source: "review-animations/STANDARDS.md:54–58", check: check_transform_origin },
    RuleDef { id: "TM009", slug: "press-feedback-required", severity: Severity::Warning, title: "Pressables need press feedback", message: "click-only pressables feel dead", fix: ":active { transform: scale(0.97) } + transition: transform 160ms var(--ease-out); respond on pointerdown", source: "review-animations/STANDARDS.md:59", check: check_press_feedback },
    // ---- interruptibility & gestures
    RuleDef { id: "TM010", slug: "no-keyframes-on-rapid-ui", severity: Severity::Warning, title: "No keyframes on interrupted UI", message: "keyframes restart from zero on interruption", fix: "transition or spring that retargets (a toast is a simple enter/exit)", source: "review-animations/STANDARDS.md:79–87", check: check_keyframes_rapid_ui },
    RuleDef { id: "TM011", slug: "no-keyframes-on-gesture", severity: Severity::Error, title: "No keyframes on gesture-driven UI", message: "anything a drag/swipe can touch must not run keyframes", fix: "CSS transitions and springs only", source: "gestures/SKILL.md:43", check: check_keyframe_on_gesture },
    RuleDef { id: "TM012", slug: "dismiss-on-velocity-or-distance", severity: Severity::Error, title: "Dismiss on velocity OR distance", message: "distance-only dismissal makes flicks feel ignored", fix: "velocity |distance|/elapsedMs > ~0.11 or ~40–50% of travel", source: "gestures/SKILL.md:37 (STANDARDS.md:139)", check: check_dismiss_velocity },
    RuleDef { id: "TM013", slug: "pointer-capture", severity: Severity::Warning, title: "Capture the pointer on drag", message: "drag without setPointerCapture breaks outside bounds", fix: "setPointerCapture on drag start, releasePointerCapture on end", source: "gestures/SKILL.md:50", check: check_pointer_capture },
    RuleDef { id: "TM014", slug: "no-transition-while-finger-down", severity: Severity::Warning, title: "Kill transitions during drag", message: "transition during drag makes the element trail the finger", fix: "[data-swiping] { transition: none }", source: "gestures/SKILL.md:86", check: check_transition_while_finger_down },
    RuleDef { id: "TM015", slug: "exit-matches-entry", severity: Severity::Warning, title: "An exit matches its entry", message: "asymmetric enter/exit paths break swipe-to-dismiss discoverability", fix: "FadeInDown ↔ FadeOutDown, same axis and edge", source: "choreograph/SKILL.md:111", check: check_exit_matches_entry },
    RuleDef { id: "TM016", slug: "no-input-lockout", severity: Severity::Info, title: "Never lock out input during a transition", message: "pointer-events: none during motion blocks the user", fix: "animate from the presentation (live) value", source: "apple-design/SKILL.md:67–68", check: check_input_lockout },
    // ---- performance
    RuleDef { id: "TM017", slug: "no-transition-all", severity: Severity::Error, title: "Never transition: all", message: "always a finding — it animates whatever changes next", fix: "name the properties: transition: transform …, opacity …", source: "animation-performance (Hard Rule 4)", check: check_transition_all },
    RuleDef { id: "TM018", slug: "compositor-only-properties", severity: Severity::Error, title: "Animate transform/opacity only", message: "layout properties run layout + paint + composite every frame", fix: "transform/opacity (clip-path is the sanctioned fourth; height only for accordions; RN width only absolute+childless)", source: "animate/SKILL.md §Pick the properties", check: check_layout_props },
    RuleDef { id: "TM019", slug: "paint-heavy-property", severity: Severity::Warning, title: "Don't animate paint-heavy properties", message: "box-shadow/border-radius repaint every frame", fix: "animate filter: drop-shadow() instead of box-shadow", source: "animation-performance/SKILL.md:80–93", check: check_paint_heavy },
    RuleDef { id: "TM020", slug: "blur-ceiling", severity: Severity::Warning, title: "Animated blur under 20px", message: "heavy blur is expensive (especially Safari)", fix: "2–5px is enough to soften a crossfade", source: "animation-performance/SKILL.md:158", check: check_blur_ceiling },
    RuleDef { id: "TM021", slug: "no-parent-css-var-transform", severity: Severity::Warning, title: "No transforms driven by inherited CSS variables", message: "an inherited variable recalcs styles for every descendant per frame", fix: "set transform on the element directly (one-shot --delay vars are fine)", source: "animate/SKILL.md §Pick the properties", check: check_css_var_transform },
    RuleDef { id: "TM022", slug: "main-thread-motion", severity: Severity::Info, title: "Main-thread Motion features", message: "layout/layoutId/onUpdate/transformTemplate run on the main thread in every version", fix: "keep them off busy pages; shorthands x/y/scale/rotate need motion ≥ 14.2 to be accelerated", source: "animation-performance/SKILL.md:119–123", check: check_main_thread_motion },
    RuleDef { id: "TM023", slug: "no-setstate-per-frame", severity: Severity::Warning, title: "No setState in per-frame handlers", message: "one render per frame blows the 16.7ms budget alone", fix: "write refs / motion values / shared values", source: "animation-performance/SKILL.md:127–140", check: check_setstate_per_frame },
    RuleDef { id: "TM024", slug: "will-change-sparingly", severity: Severity::Info, title: "will-change is temporary", message: "permanent will-change keeps layers and GPU memory around for nothing", fix: "will-change: transform, added right before the animation and dropped after", source: "animation-performance/SKILL.md:160–172", check: check_will_change },
    // ---- accessibility
    RuleDef { id: "TM025", slug: "reduced-motion-required", severity: Severity::Error, title: "Reduced motion ships with the animation", message: "motion without a prefers-reduced-motion path excludes users", fix: "fewer and gentler under prefers-reduced-motion: keep opacity/color (fade 0.2s ease), drop transform/position", source: "review-animations/STANDARDS.md:160–177", check: check_reduced_motion },
    RuleDef { id: "TM026", slug: "reduced-motion-not-zero", severity: Severity::Warning, title: "Reduced ≠ zero", message: "blanket animation:none removes all feedback", fix: "keep opacity/color feedback at fade 0.2s ease", source: "improve-animations/AUDIT.md:96", check: check_reduced_motion_zero },
    RuleDef { id: "TM027", slug: "hover-gate-touch", severity: Severity::Warning, title: "Gate :hover for touch", message: "ungated :hover motion sticks on touch devices", fix: "@media (hover: hover) and (pointer: fine); :active needs no gating", source: "mobile-native (Never Ship) + STANDARDS.md:167–169", check: check_hover_gate },
    RuleDef { id: "TM028", slug: "reduced-transparency-fallback", severity: Severity::Info, title: "Frost needs a fallback", message: "translucent surfaces ignoring prefers-reduced-transparency / prefers-contrast", fix: "offer a frost-free solid surface", source: "apple-design/SKILL.md:207–221", check: check_reduced_transparency },
    // ---- frequency & purpose
    RuleDef { id: "TM029", slug: "no-keyboard-animation", severity: Severity::Error, title: "Keyboard-initiated actions don't animate", message: "a disqualifier, not a judgment call — 100×/day reads as delay", fix: "instant state change (Raycast has no open animation and that is correct)", source: "review-animations/STANDARDS.md:9–14", check: check_keyboard_animation },
    RuleDef { id: "TM030", slug: "no-stagger-high-frequency", severity: Severity::Error, title: "No stagger on high-frequency UI", message: "staggered dropdown/menu/palette items make the group feel slow", fix: "items appear together or not at all", source: "choreograph/SKILL.md (Hard Rule 2)", check: check_stagger_high_frequency },
    RuleDef { id: "TM031", slug: "no-fade-in-everything", severity: Severity::Warning, title: "Fade-ins on every section", message: "scroll reveals everywhere hold content back from fast scrollers", fix: "animate only where motion earns its place; reveal once ({ once: true })", source: "remove-animations/SKILL.md:60,87", check: check_fade_everything },
    RuleDef { id: "TM032", slug: "no-hover-scale-cards", severity: Severity::Info, title: "Hover scale on cards", message: "decoration on non-primary actions rarely survives the gate", fix: "color/opacity ≤150ms (scale belongs to the primary action only)", source: "remove-animations/SKILL.md:88,66–68", check: check_hover_scale_cards },
    RuleDef { id: "TM033", slug: "no-infinite-loops", severity: Severity::Warning, title: "Infinite loops on persistent UI", message: "pulsing badges and glowing borders never stop demanding attention", fix: "run once or keep the static end state (loaders excepted)", source: "remove-animations/SKILL.md:89,72", check: check_infinite_loops },
    // ---- choreography
    RuleDef { id: "TM034", slug: "uniform-stagger", severity: Severity::Error, title: "Uniform stagger is forbidden", message: "identical delay steps read like linear", fix: "vary by importance — shrinking gaps (120ms then 80ms) read as a wave", source: "choreograph/SKILL.md (Hard Rule 3)", check: check_uniform_stagger },
    RuleDef { id: "TM035", slug: "stagger-budget", severity: Severity::Warning, title: "Stagger budget", message: "steps over 80ms or total over ~300ms feel slow", fix: "30–80ms per item in product UI; first ~5 only (marketing: 100–150ms on 0.5–0.6s entrances)", source: "choreograph/SKILL.md:74–75", check: check_stagger_budget },
    RuleDef { id: "TM036", slug: "choreography-never-blocks", severity: Severity::Error, title: "Choreography never blocks", message: "delayed items intercepting input", fix: "everything must be clickable as soon as it is visible", source: "choreograph/SKILL.md (Hard Rule 4)", check: check_choreography_blocks },
    RuleDef { id: "TM037", slug: "fill-mode-both", severity: Severity::Info, title: "Delayed keyframes need fill-mode", message: "items flash their final state during the delay", fix: "animation-fill-mode: both", source: "choreograph/RECIPES.md:42", check: check_fill_mode },
    RuleDef { id: "TM038", slug: "poplayout-exit", severity: Severity::Info, title: "Exits must free their space", message: "exiting element keeps taking space; siblings wait", fix: "AnimatePresence mode=\"popLayout\" (or absolute at its offset); exits go together, no reverse-stagger", source: "choreograph/SKILL.md:68–69,110", check: check_poplayout_exit },
    // ---- mobile web
    RuleDef { id: "TM039", slug: "no-viewport-zoom-lock", severity: Severity::Error, title: "Don't lock viewport zoom", message: "user-scalable=no / maximum-scale=1 is an accessibility failure", fix: "let users zoom; fix the input font size instead", source: "mobile-native (Never Ship)", check: check_zoom_disable },
    RuleDef { id: "TM040", slug: "input-font-size-zoom", severity: Severity::Warning, title: "Sub-16px inputs zoom the page on iOS", message: "iOS zooms on focus below 16px and never zooms back out", fix: "16px+ on input/textarea/select (or scope up via @media (pointer: coarse))", source: "mobile-native/SKILL.md:100–116", check: check_input_zoom },
    RuleDef { id: "TM041", slug: "no-100vh", severity: Severity::Error, title: "100vh breaks on mobile", message: "vh is the largest viewport and ignores dynamic chrome", fix: "100dvh app shell / 100svh hero (100vh fallback line alongside dvh is fine)", source: "mobile-native (Never Ship) + fix-layout-shift/CATALOG.md:136–142", check: check_100vh },
    RuleDef { id: "TM042", slug: "no-dvh-on-hero", severity: Severity::Error, title: "dvh on heroes shifts layout", message: "dvh resizes mid-scroll", fix: "100svh for heroes/marketing (dvh only for overlays tracking the toolbar)", source: "mobile-native (Never Ship)", check: check_dvh_on_hero },
    RuleDef { id: "TM043", slug: "tap-highlight-transparent", severity: Severity::Info, title: "Kill the tap flash", message: "the gray tap flash is the loudest 'this is a website' signal", fix: "html { -webkit-tap-highlight-color: transparent }", source: "mobile-native/SKILL.md:74–84", check: check_tap_highlight },
    RuleDef { id: "TM044", slug: "touch-action-manipulation", severity: Severity::Info, title: "Kill the 300ms tap delay", message: "buttons/links without touch-action keep the double-tap-delay", fix: "touch-action: manipulation on button, a, [role=button], .tappable", source: "mobile-native/SKILL.md:124–129", check: check_touch_action },
    RuleDef { id: "TM045", slug: "touch-action-axes", severity: Severity::Warning, title: "Name the axes touch-action keeps", message: "touch-action: none on scrollable content steals scrolling", fix: "pan-y on a horizontal carousel, pan-x on a vertical sheet handle", source: "mobile-native (Never Ship) + gestures/SKILL.md:104", check: check_touch_action },
    RuleDef { id: "TM046", slug: "no-touchmove-preventdefault", severity: Severity::Error, title: "No touchmove preventDefault for overscroll", message: "blocks scrolling and forces non-passive listeners", fix: "overscroll-behavior: none (html/body) / contain (inner scrollers)", source: "mobile-native (Never Ship)", check: check_touchmove_prevent },
    RuleDef { id: "TM047", slug: "no-user-select-on-body", severity: Severity::Error, title: "Don't disable text selection on content", message: "users copy addresses, error messages, order numbers", fix: "user-select: none on buttons/controls only (with -webkit-touch-callout: none)", source: "mobile-native/SKILL.md:189–201", check: check_user_select_body },
    RuleDef { id: "TM048", slug: "viewport-fit-cover", severity: Severity::Warning, title: "Safe-area insets need viewport-fit=cover", message: "without the meta tag every env() value is 0px", fix: "viewport-fit=cover + env(…, 0px) fallbacks in calc()", source: "mobile-native (Never Ship)", check: check_viewport_fit },
    // ---- layout shift
    RuleDef { id: "TM049", slug: "img-needs-dimensions", severity: Severity::Warning, title: "Images need intrinsic dimensions", message: "the classic layout shift source", fix: "width/height attrs (or aspect-ratio) + height: auto; max-width: 100%", source: "fix-layout-shift/CATALOG.md:42–48", check: check_img_dimensions },
    RuleDef { id: "TM050", slug: "no-fade-mask-shift", severity: Severity::Warning, title: "Never mask a shift with a fade", message: "a fade on content that moves is a slower jump", fix: "reserve space / explicit dimensions / metric-matched fonts", source: "fix-layout-shift (Hard Rule 2)", check: check_fade_mask_shift },
    RuleDef { id: "TM051", slug: "font-metric-fallback", severity: Severity::Info, title: "Web fonts need metric-matched fallbacks", message: "swap shifts layout without size-adjust overrides", fix: "size-adjust/ascent-override/descent-override (generated, not guessed) + preload above-fold weights", source: "fix-layout-shift/CATALOG.md:11–36", check: check_font_metrics },
    RuleDef { id: "TM052", slug: "tabular-nums-live-numbers", severity: Severity::Info, title: "Live numbers need tabular-nums", message: "digits of different widths jitter as values update", fix: "font-variant-numeric: tabular-nums", source: "fix-layout-shift/CATALOG.md:78 + ui-cheatsheet", check: check_tabular_nums },
    RuleDef { id: "TM053", slug: "scrollbar-gutter", severity: Severity::Info, title: "Scroll locks shift the page", message: "removing the scrollbar shifts layout ~15px", fix: "scrollbar-gutter: stable on html", source: "fix-layout-shift/CATALOG.md:131–132", check: check_scrollbar_gutter },
    RuleDef { id: "TM054", slug: "hydration-null-render", severity: Severity::Warning, title: "Don't render-gate on mount", message: "mount-time content swaps shift layout", fix: "server-safe placeholder at the final size", source: "fix-layout-shift/CATALOG.md:144–156", check: check_hydration_null },
    // ---- worst-case data
    RuleDef { id: "TM055", slug: "no-word-break-all", severity: Severity::Warning, title: "word-break: break-all shatters text", message: "breaks headings mid-word", fix: "overflow-wrap: anywhere — breaks only when it has to", source: "break-ui/SKILL.md:106", check: check_word_break },
    RuleDef { id: "TM056", slug: "grapheme-initials", severity: Severity::Warning, title: "Initials must be grapheme-safe", message: "charAt(0) breaks clusters and suffixes (Jr, II)", fix: "Intl.Segmenter, skip suffixes, fall back to an icon", source: "break-ui/SKILL.md:107", check: check_grapheme_initials },
    RuleDef { id: "TM057", slug: "img-error-fallback", severity: Severity::Info, title: "Avatars need an error fallback", message: "broken image squares on load failure", fix: "onError → initials; object-fit: cover", source: "break-ui/SKILL.md:114", check: check_img_error_fallback },
    RuleDef { id: "TM058", slug: "ellipsis-needs-title", severity: Severity::Info, title: "Truncation needs a way to read the rest", message: "ellipsis with no title/tooltip hides the value", fix: "title/tooltip or a full-value view", source: "break-ui/SKILL.md:115", check: check_ellipsis_title },
    // ---- react native / expo
    RuleDef { id: "TM059", slug: "rn-no-panresponder", severity: Severity::Error, title: "No PanResponder", message: "imperative drag state, no catchable mid-animation", fix: "Gesture.Pan() from react-native-gesture-handler", source: "animate-expo (Never Ship)", check: check_rn_panresponder },
    RuleDef { id: "TM060", slug: "rn-no-core-animated", severity: Severity::Error, title: "No core Animated for touch motion", message: "useNativeDriver refuses anything but transform/opacity", fix: "Reanimated worklets on the UI thread", source: "animate-expo (Hard Rule 2)", check: check_rn_core_animated },
    RuleDef { id: "TM061", slug: "rn-no-runonjs", severity: Severity::Error, title: "No runOnJS", message: "deprecated in Reanimated 4", fix: "scheduleOnRN from react-native-worklets — at thresholds/onEnd, never per frame", source: "animate-expo (Never Ship)", check: check_rn_runonjs },
    RuleDef { id: "TM062", slug: "rn-shared-value-in-jsx", severity: Severity::Warning, title: "No shared-value get/set in JSX", message: "read is a stale snapshot; write replays mid-reconciliation", fix: "touch shared values only in worklets, handlers and effects (.get()/.set())", source: "animate-expo (Never Ship)", check: check_rn_shared_value_jsx },
    RuleDef { id: "TM063", slug: "rn-no-entering-virtualized", severity: Severity::Error, title: "No entering= on virtualized rows", message: "recycled rows re-fire the animation on scroll", fix: "animate the container or itemLayoutAnimation", source: "animate-expo (Never Ship) + RECIPES.md:248", check: check_rn_entering_virtualized },
    RuleDef { id: "TM064", slug: "rn-extrapolation-clamp", severity: Severity::Warning, title: "Clamp scroll-driven interpolation", message: "values drive past their range and content slides out", fix: "Extrapolation.CLAMP", source: "animate-expo/RECIPES.md:228", check: check_rn_extrapolation },
    RuleDef { id: "TM065", slug: "rn-builders-outside-render", severity: Severity::Info, title: "Hoist entering= builders", message: "builders rebuilt every render", fix: "module scope or useMemo", source: "animate-expo/RECIPES.md:203,235–239", check: check_rn_builders_in_render },
    RuleDef { id: "TM066", slug: "rn-keyboard-system-curve", severity: Severity::Error, title: "Ride the keyboard's real position", message: "the keyboard runs a private system curve", fix: "react-native-keyboard-controller (useReanimatedKeyboardAnimation)", source: "animate-expo/RECIPES.md:278", check: check_rn_keyboard },
    RuleDef { id: "TM067", slug: "rn-no-blur-elevation", severity: Severity::Error, title: "Don't animate BlurView/elevation", message: "re-renders the blur/shadow every frame", fix: "crossfade a static layer's opacity", source: "animate-expo (Never Ship)", check: check_rn_blur_elevation },
    RuleDef { id: "TM068", slug: "rn-transform-order", severity: Severity::Info, title: "transform array order matters", message: "scale before translate multiplies the translation", fix: "translate first unless the multiplication is intended", source: "animate-expo/SKILL.md:101", check: check_rn_transform_order },
    RuleDef { id: "TM069", slug: "rn-toast-safe-area", severity: Severity::Info, title: "Toasts respect safe areas", message: "hardcoded bottom offsets land under the home indicator", fix: "bottom: insets.bottom + 16", source: "animate-expo/RECIPES.md:362", check: check_rn_toast_insets },
    RuleDef { id: "TM070", slug: "rn-rubberband-not-hard-stop", severity: Severity::Info, title: "Rubber-band, don't hard-stop", message: "hard walls at boundaries feel broken", fix: "rubberband(…, 0.55) / dragElastic ≈ 0.2", source: "apple-design/SKILL.md:157–160 + gestures", check: check_rn_hard_stop },
    // ---- swift
    RuleDef { id: "TM071", slug: "swift-withanimation-same-frame", severity: Severity::Error, title: "withAnimation runs on the event's frame", message: "an async hop before the state change makes UI lag the gesture", fix: "state change synchronously in the callback; Task only for the work after", source: "write-swift/SKILL.md:185", check: check_swift_withanimation },
    RuleDef { id: "TM072", slug: "swift-visual-effect-no-self", severity: Severity::Warning, title: "No self in @Sendable SwiftUI closures", message: "visualEffect/Shape.path/Layout run off the main thread", fix: "capture the one value: [pulse]", source: "write-swift/SKILL.md:177–183", check: check_swift_visual_effect },
    // ---- gsap lifecycle (distilled from mehShekari/gsap-motion, MIT)
    RuleDef { id: "GS001", slug: "gs-orphan-tween", severity: Severity::Warning, title: "GSAP tween outside a context (React)", message: "never reverted, doubled by StrictMode", fix: "useGSAP(...) or gsap.context(fn, root) with revert()", source: "gsap-motion (MIT) `orphan-tween`", check: check_gs_orphan_tween },
    RuleDef { id: "GS002", slug: "gs-unregistered-plugin", severity: Severity::Error, title: "Plugin never registered", message: "an unregistered plugin's properties are silently ignored", fix: "gsap.registerPlugin(...) at module scope (waive if registered in another file)", source: "gsap-motion (MIT) `unregistered-plugin`", check: check_gs_unregistered_plugin },
    RuleDef { id: "GS003", slug: "gs-dev-tool-shipped", severity: Severity::Error, title: "Dev tooling shipped", message: "markers/GSDevTools in production code", fix: "guard with a dev condition or remove before shipping", source: "gsap-motion (MIT) `dev-tool-shipped`", check: check_gs_dev_tool },
    RuleDef { id: "GS004", slug: "gs-never-completes", severity: Severity::Error, title: "onComplete beside repeat: -1", message: "the callback can never fire", fix: "drop the callback or stop the loop", source: "gsap-motion (MIT) `never-completes`", check: check_gs_never_completes },
    RuleDef { id: "GS005", slug: "gs-eased-loop", severity: Severity::Warning, title: "Eased infinite loop", message: "a non-none ease makes the loop seam visible", fix: "ease: \"none\" on anything that repeats", source: "gsap-motion (MIT) `eased-loop`", check: check_gs_eased_loop },
    RuleDef { id: "GS006", slug: "gs-eased-scrub", severity: Severity::Warning, title: "Easing inside a scrubbed trigger", message: "the ease fights the scrollbar", fix: "ease: \"none\" when scrub is set; smoothing lives in scrub: 1", source: "gsap-motion (MIT) `eased-scrub`", check: check_gs_eased_scrub },
    RuleDef { id: "GS007", slug: "gs-trigger-per-item", severity: Severity::Warning, title: "ScrollTrigger per item", message: "N triggers in a loop cost N refreshes", fix: "one trigger + stagger for the group", source: "gsap-motion (MIT) `trigger-per-item`", check: check_gs_trigger_per_item },
    RuleDef { id: "GS008", slug: "gs-delay-chain", severity: Severity::Warning, title: "Tweens sequenced by delay", message: "a delay chain is a timeline nobody can retime", fix: "one timeline with labels and relative positions", source: "gsap-motion (MIT) `delay-chain`", check: check_gs_delay_chain },
    RuleDef { id: "GS009", slug: "gs-tween-per-event", severity: Severity::Error, title: "Tween allocated per event", message: "a new tween per pointer/scroll/wheel event leaks and stutters", fix: "quickTo/quickSetter, or retarget one tween", source: "gsap-motion (MIT) `tween-per-event`", check: check_gs_tween_per_event },
    RuleDef { id: "GS010", slug: "gs-barrel-import", severity: Severity::Warning, title: "gsap/all barrel import", message: "pulls every plugin into the bundle", fix: "import the plugins you use", source: "gsap-motion (MIT) `barrel-import`", check: check_gs_barrel_import },
    RuleDef { id: "GS011", slug: "gs-shared-plugin-id", severity: Severity::Error, title: "Hardcoded plugin #id", message: "two component instances share one MotionPath/MorphSVG id", fix: "namespace ids with useId()", source: "gsap-motion (MIT) `shared-plugin-id`", check: check_gs_shared_plugin_id },
    RuleDef { id: "GS012", slug: "gs-unowned-loop", severity: Severity::Info, title: "Infinite repeat nothing pauses", message: "the ticker stays busy off screen", fix: "pause on leave / IntersectionObserver, or run once", source: "gsap-motion (MIT) `unowned-loop`", check: check_gs_unowned_loop },
    RuleDef { id: "GS013", slug: "gs-matchmedia-never-runs", severity: Severity::Warning, title: "matchMedia missing a branch", message: "one reduced-motion branch leaves a whole audience without animation", fix: "register (prefers-reduced-motion: no-preference) AND (: reduce); the reduce branch sets the end state", source: "gsap-motion (MIT) `matchmedia-never-runs`", check: check_gs_matchmedia_branches },
    // ---- wave 2: lifecycle leaks & per-frame costs (upstream rules not
    // duplicated here because a core rule already covers them:
    // layout-property→TM018, paint-property→TM019, ungated-hover→TM027,
    // state-per-event→TM023; context-safe-misuse stays a judgment call.)
    RuleDef { id: "GS014", slug: "gs-unmanaged-instance", severity: Severity::Error, title: "Live instance outside a context", message: "Draggable/Observer/ScrollSmoother/SplitText never torn down", fix: "create inside gsap.context/useGSAP so revert() collects it", source: "gsap-motion (MIT) `unmanaged-instance`", check: check_gs_unmanaged_instance },
    RuleDef { id: "GS015", slug: "gs-unreverted-context", severity: Severity::Warning, title: "Context nothing reverts", message: "every tween it built leaks across mounts", fix: "return () => ctx.revert() (revert restores inline styles; kill does not)", source: "gsap-motion (MIT) `unreverted-context`", check: check_gs_unreverted_context },
    RuleDef { id: "GS016", slug: "gs-ref-read-in-cleanup", severity: Severity::Warning, title: "ref.current read in cleanup", message: "React has already cleared it at unmount", fix: "kill by selector, or let the context revert", source: "gsap-motion (MIT) `ref-read-in-cleanup`", check: check_gs_ref_read_in_cleanup },
    RuleDef { id: "GS017", slug: "gs-tween-per-frame", severity: Severity::Warning, title: "Tween rebuilt every frame", message: "allocation + tween churn inside the frame loop", fix: "build once; retarget with quickTo/quickSetter or a motion value", source: "gsap-motion (MIT) `tween-per-frame`", check: check_gs_tween_per_frame },
    RuleDef { id: "GS018", slug: "gs-allocation-per-frame", severity: Severity::Warning, title: "Three.js object allocated every frame", message: "per-frame Vector/Color/Matrix churn is pure GC pressure", fix: "hoist one scratch instance outside the loop", source: "gsap-motion (MIT) `allocation-per-frame`", check: check_gs_allocation_per_frame },
    RuleDef { id: "GS019", slug: "gs-layout-read-per-frame", severity: Severity::Info, title: "Layout read every frame", message: "forces synchronous layout each frame", fix: "cache the measurement outside the loop", source: "gsap-motion (MIT) `layout-read-per-frame`", check: check_gs_layout_read_per_frame },
    RuleDef { id: "GS020", slug: "gs-late-transform-origin", severity: Severity::Warning, title: "Transform origin beside scale/rotate/skew", message: "origin only in to-vars leaves the element offset (SVG worst)", fix: "set the origin in from-vars, or gsap.set it first (smoothOrigin: false)", source: "gsap-motion (MIT) `late-transform-origin`", check: check_gs_late_transform_origin },
    RuleDef { id: "GS021", slug: "gs-dangling-listener", severity: Severity::Warning, title: "Listener never removed", message: "gsap.context does not collect listeners — this one dangles", fix: "removeEventListener on teardown (context only collects tweens/triggers/instances)", source: "gsap-motion (MIT) `dangling-listener`", check: check_gs_dangling_listener },
    RuleDef { id: "GS022", slug: "gs-stacked-from", severity: Severity::Warning, title: "from/fromTo stacked on one target", message: "the second from fights the first's start state", fix: "build once per target, or killTweensOf before rebuilding", source: "gsap-motion (MIT) `stacked-from`", check: check_gs_stacked_from },
    RuleDef { id: "GS023", slug: "gs-stacked-runs", severity: Severity::Info, title: "useGSAP reruns stack live instances", message: "each dependency change builds another ScrollTrigger/Observer", fix: "revertOnUpdate: true, or scope live instances to a matchMedia", source: "gsap-motion (MIT) `stacked-runs`", check: check_gs_stacked_runs },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn rules_found(code: &str) -> Vec<String> {
        let mut v: Vec<String> = audit(
            &[AuditInput {
                path: "test.tsx".into(),
                code: code.into(),
            }],
            true,
        )
        .findings
        .into_iter()
        .map(|f| f.rule)
        .collect();
        v.sort();
        v.dedup();
        v
    }

    #[test]
    fn flags_ease_in() {
        assert!(rules_found("transition: opacity 200ms ease-in;").contains(&"TM001".to_string()));
    }

    #[test]
    fn allows_ease_in_out_keyword_but_flags_weak_builtin() {
        let found = rules_found("transition: transform 200ms ease-in-out;");
        assert!(!found.contains(&"TM001".to_string()));
        assert!(found.contains(&"TM002".to_string())); // built-in ease-in-out is too weak
    }

    #[test]
    fn sonner_toast_exception_is_respected() {
        // .toast { transition: opacity 400ms ease, transform 400ms ease; }
        let found = rules_found(
            "/* sonner toast */\n.toast { transition: opacity 400ms ease, transform 400ms ease; }\n@media (prefers-reduced-motion: reduce) { .toast { transition: opacity 200ms ease; } }",
        );
        assert!(!found.contains(&"TM002".to_string()), "{found:?}");
        assert!(!found.contains(&"TM004".to_string()), "{found:?}");
    }

    #[test]
    fn flags_scale_zero_all_forms() {
        assert!(rules_found("initial={{ scale: 0, opacity: 0 }}").contains(&"TM006".to_string()));
        assert!(rules_found("transform: scale(0);").contains(&"TM006".to_string()));
        assert!(rules_found("transform: scaleX(0);").contains(&"TM006".to_string()));
    }

    #[test]
    fn allows_scale_97() {
        assert!(!rules_found("initial={{ scale: 0.97, opacity: 0 }}").contains(&"TM006".to_string()));
    }

    #[test]
    fn flags_layout_animation_and_sans_clip_path() {
        assert!(rules_found("transition: width 300ms cubic-bezier(0.23, 1, 0.32, 1);").contains(&"TM018".to_string()));
        // clip-path is the sanctioned fourth property
        let found = rules_found(
            ".tab-indicator { transition: clip-path 250ms cubic-bezier(0.77, 0, 0.175, 1); }\n@media (prefers-reduced-motion: reduce) { .tab-indicator { transition: none; } }",
        );
        assert!(!found.contains(&"TM018".to_string()), "{found:?}");
    }

    #[test]
    fn accordion_height_is_tolerated_with_note() {
        let found = rules_found(
            "// accordion\n.accordion-content { transition: height 200ms cubic-bezier(0.23, 1, 0.32, 1), opacity 200ms cubic-bezier(0.23, 1, 0.32, 1); overflow: hidden; }\n@media (prefers-reduced-motion: reduce) { .accordion-content { transition: opacity 200ms ease; } }",
        );
        // flagged with the tolerance note, not as a plain violation
        assert!(found.contains(&"TM018".to_string()));
    }

    #[test]
    fn flags_invented_bezier_allows_recipes() {
        assert!(rules_found("transition-timing-function: cubic-bezier(0.4, 0, 0.2, 1);").contains(&"TM003".to_string()));
        // recipe curve from gestures/SKILL.md is sanctioned
        assert!(!rules_found("transition: transform 0.2s cubic-bezier(0.165, 0.84, 0.44, 1);").contains(&"TM003".to_string()));
    }

    #[test]
    fn duration_cap_and_exceptions() {
        assert!(rules_found("transition: opacity 500ms cubic-bezier(0.23, 1, 0.32, 1);").contains(&"TM004".to_string()));
        // modal budget: 200–500ms is fine
        let found = rules_found(
            ".modal { transition: opacity 350ms cubic-bezier(0.23, 1, 0.32, 1), transform 350ms cubic-bezier(0.23, 1, 0.32, 1); }\n@media (prefers-reduced-motion: reduce) { .modal { transition: opacity 200ms ease; } }",
        );
        assert!(!found.contains(&"TM004".to_string()), "{found:?}");
    }

    #[test]
    fn element_budgets_are_enforced() {
        let found = rules_found(".tooltip { transition: transform 350ms cubic-bezier(0.23, 1, 0.32, 1), opacity 350ms cubic-bezier(0.23, 1, 0.32, 1); }\n@media (prefers-reduced-motion: reduce) { .tooltip { transition: none; } }");
        assert!(found.contains(&"TM005".to_string()), "{found:?}"); // tooltip budget is 125–200ms
    }

    #[test]
    fn modal_transform_origin_is_exempt() {
        // "Modals are exempt… Do not report it"
        let found = rules_found(
            ".modal { transform-origin: center; transition: opacity 250ms cubic-bezier(0.23, 1, 0.32, 1), transform 250ms cubic-bezier(0.23, 1, 0.32, 1); }\n@media (prefers-reduced-motion: reduce) { .modal { transition: opacity 200ms ease; } }",
        );
        assert!(!found.contains(&"TM008".to_string()), "{found:?}");
    }

    #[test]
    fn popover_transform_origin_center_is_error() {
        let found = rules_found(
            ".popover { transform-origin: center; transition: opacity 200ms cubic-bezier(0.23, 1, 0.32, 1), transform 200ms cubic-bezier(0.23, 1, 0.32, 1); }\n@media (prefers-reduced-motion: reduce) { .popover { transition: none; } }",
        );
        assert!(found.contains(&"TM008".to_string()), "{found:?}");
    }

    #[test]
    fn keyboard_motion_is_a_disqualifier() {
        let code = "function CommandPalette() {\n  // cmd+k opens\n  return <div style={{ transition: 'opacity 200ms cubic-bezier(0.23, 1, 0.32, 1)' }} />;\n}";
        assert!(rules_found(code).contains(&"TM029".to_string()));
    }

    #[test]
    fn reduced_motion_blanket_is_flagged() {
        let code = ".a { transition: transform 150ms cubic-bezier(0.23, 1, 0.32, 1); }\n@media (prefers-reduced-motion: reduce) { .a { animation: none; transition: none; } }";
        assert!(rules_found(code).contains(&"TM026".to_string()));
    }

    #[test]
    fn rn_never_ship_is_caught() {
        let code = "import { PanResponder } from 'react-native';\nconst x = runOnJS(f);";
        let found = rules_found(code);
        assert!(found.contains(&"TM059".to_string()));
        assert!(found.contains(&"TM061".to_string()));
    }

    #[test]
    fn clean_code_is_clean() {
        let code = ".a { transition: transform 150ms cubic-bezier(0.23, 1, 0.32, 1), opacity 150ms cubic-bezier(0.23, 1, 0.32, 1); }\n\
                    @media (prefers-reduced-motion: reduce) { .a { transition: opacity 200ms ease; } }\n\
                    @media (hover: hover) and (pointer: fine) { .a:hover { opacity: 0.8; } }";
        let found = rules_found(code);
        assert!(found.is_empty(), "unexpected findings: {found:?}");
    }

    #[test]
    fn catalog_renders_all_rules() {
        let cat = catalog_markdown();
        assert!(cat.contains("TM001"));
        assert!(cat.contains("TM072"));
        assert!(cat.contains("GS023"));
    }

    #[test]
    fn gs_wave2_lifecycle_leaks_fire() {
        let code = "useEffect(() => {\n  const ctx = gsap.context(() => {});\n  window.addEventListener('resize', onResize);\n  gsap.fromTo('.card', { scale: 0.9, transformOrigin: 'center' }, { scale: 1 });\n  gsap.fromTo('.card', { opacity: 0 }, { opacity: 1 });\n}, []);";
        let v = rules_found(code);
        assert!(v.contains(&"GS015".to_string()), "{v:?}"); // no .revert()
        assert!(v.contains(&"GS021".to_string()), "{v:?}"); // dangling listener
        assert!(v.contains(&"GS020".to_string()), "{v:?}"); // origin beside scale
        assert!(v.contains(&"GS022".to_string()), "{v:?}"); // stacked .card froms
    }

    #[test]
    fn setstate_false_positive_fixtures() {
        // corpus: satus/bench-rerender.ts, careercompass/page.tsx (2026-12-07)
        let fp = "await cdp.send('Emulation.setCPUThrottlingRate', { rate: CPU });\nawait page.setViewportSize({ width, height: 800 });\nrequestAnimationFrame(() => {});\nconst [loading, setLoading] = useState(true);\nfunction onScroll() { requestAnimationFrame(step); }";
        assert!(!rules_found(fp).contains(&"TM023".to_string()), "API setters/declarations flagged");
        let tp = "useFrame(() => { requestAnimationFrame(() => setCount(c + 1)); });";
        assert!(rules_found(tp).contains(&"TM023".to_string()), "real per-frame state must still fire");
    }

    #[test]
    fn keyboard_false_positive_fixtures() {
        // corpus: satus/index.tsx + react-scan-provider.tsx (2026-12-07)
        let fp = "import { cmdk } from 'cmdk';\nconst [isPending, startTransition] = useTransition();\nstartTransition(async () => {});\nexport const animationSpeed = 'fast';";
        assert!(!rules_found(fp).contains(&"TM029".to_string()), "scheduler words flagged");
        let tp = "// command palette open\n.palette { transition: transform 200ms cubic-bezier(0.23, 1, 0.32, 1); }\n@media (prefers-reduced-motion: reduce) { .palette { transition: none; } }";
        assert!(rules_found(tp).contains(&"TM029".to_string()), "real palette motion must still fire");
    }

    #[test]
    fn stacked_from_minified_bundle_fixture() {
        // corpus: card-master/background.js (2026-12-07)
        let minified = format!("(()=>{{var e={{'.card':1,'.card':2}};{} }})();", "x".repeat(600));
        assert!(!rules_found(&minified).contains(&"GS022".to_string()), "minified bundle flagged");
    }

    #[test]
    fn round2_false_positive_fixtures() {
        // GS001 setup lines (satus/scroll-trigger.tsx)
        assert!(!rules_found("import { gsap } from 'gsap';\ngsap.registerPlugin(GSAPScrollTrigger);").contains(&"GS001".to_string()));
        // TM021 element-direct var write IS the recommended fix (satus/index.tsx)
        assert!(!rules_found("overlayRef.current.style.setProperty('--progress', String(1 - progress))").contains(&"TM021".to_string()));
        // TM008 <select> form modules are not anchored popovers (satus/fields.module.css)
        let r = rules_found(".select { transition: opacity 200ms cubic-bezier(0.23, 1, 0.32, 1); }\n@media (prefers-reduced-motion: reduce) { .select { transition: none; } }");
        assert!(!r.contains(&"TM008".to_string()), "{r:?}");
        // TM010 animation: none is the reduced-motion branch (satus/global.css)
        let r = rules_found("/* toggle */\n@media (prefers-reduced-motion: reduce) { .x { animation: none; } }");
        assert!(!r.contains(&"TM010".to_string()), "{r:?}");
        // TM021 Tailwind's --tw-* transform vars are framework internals
        assert!(!rules_found(".t { transform: translate3d(var(--tw-translate-x), var(--tw-translate-y), 0); }").contains(&"TM021".to_string()));
        // TM025 useTransition is not animation (satus/page.tsx)
        assert!(!rules_found("import { draftMode } from 'next/headers'\nconst [p, startTransition] = useTransition();").contains(&"TM025".to_string()));
    }

    #[test]
    fn round2_true_positives_still_fire() {
        let tp = "const ctxNote = 1;\nfunction C(){ useEffect(() => { gsap.to(ref.current, { x: 100 }); }, []); }\nimport 'react';";
        assert!(rules_found(tp).contains(&"GS001".to_string()), "real orphan tween lost");
        let tp = ".kid { transform: translateX(var(--swipe-amount)); }";
        assert!(rules_found(tp).contains(&"TM021".to_string()), "var-driven transform lost");
    }

    #[test]
    fn round3_false_positive_fixtures() {
        // cross-file pressable: component files style elsewhere (329 findings)
        let r = rules_found("export function B() { return <button onClick={go} />; }");
        assert!(!r.contains(&"TM009".to_string()), "{r:?}");
        assert!(!r.contains(&"TM044".to_string()), "{r:?}");
        // transform-origin is not a transform (satus/menu.module.css)
        assert!(!rules_found(".m { transform-origin: var(--transform-origin); }").contains(&"TM021".to_string()));
        // regex literals + minified bundles out of duration/budget scans
        assert!(!rules_found("/\\.x:is(\\.a,\\s*\\.b)\\s*\\{[^}]*tooltip[^}]*350ms/").contains(&"TM005".to_string()));
        // SMIL declarative animation is explanatory tier
        assert!(!rules_found("<animate attributeName=\"x\" dur=\"800ms\" />").contains(&"TM004".to_string()));
        // multi-line JSX img sizing
        assert!(!rules_found("<img\n  src={u}\n  width={32}\n/>").contains(&"TM049".to_string()));
        // ground truth flip: kill() does NOT make it context-managed (StrictMode
        // still doubles the creation) — only real contexts exempt (their 33/33)
        assert!(rules_found("import \"react\";\nuseEffect(() => { const tl = gsap.timeline(); return () => tl.kill(); }, []);").contains(&"GS001".to_string()));
        assert!(!rules_found("import \"react\";\nuseGSAP(() => { gsap.to(el, { x: 1 }); });").contains(&"GS001".to_string()));
    }

    #[test]
    fn round4_false_positive_fixtures() {
        // substring diseases: ViewTransition/prose/comments (TM025), span( (TM011),
        // -stagger naming (TM030), class-styled imgs (TM049)
        let r = rules_found("import { Suspense, ViewTransition } from 'react'\n// animated layouts, WebGL canvases\nexport const page = 1;");
        assert!(!r.contains(&"TM025".to_string()), "{r:?}");
        let r = rules_found("// pan( handling for the carousel drag\n.icon span { animation: none; }");
        assert!(!r.contains(&"TM011".to_string()), "{r:?}");
        let r = rules_found(".reveal { transition-delay: calc(var(--reveal-index, 0) * var(--reveal-step, 30ms)); }");
        assert!(!r.contains(&"TM030".to_string()), "{r:?}");
        let r = rules_found("<img\n  src={u}\n  className=\"avatar\"\n/>");
        assert!(!r.contains(&"TM049".to_string()), "{r:?}");
    }

    #[test]
    fn round5_prose_and_colour_fixtures() {
        // prose about animation is not animation (satus/layout.tsx, doctor.config.ts)
        let r = rules_found("/*\n * Theatre.js is an external, imperative animation editor.\n * This layout uses GSAP — a site that does not animate should not be an animation engine.\n */\nfunction drag() {}");
        assert!(!r.contains(&"TM011".to_string()), "{r:?}");
        assert!(!r.contains(&"TM025".to_string()), "{r:?}");
        // transition="..." is a React attribute, not motion
        assert!(!rules_found("const C = () => <Plaque transition=\"immediate\" />;").contains(&"TM025".to_string()));
        // colour/hover fades are Tier-3 motion — never gated by reduced-motion
        let r = rules_found("className=\"rounded px-6 transition-colors hover:bg-gray-50\"");
        assert!(!r.contains(&"TM025".to_string()), "{r:?}");
    }

    #[test]
    fn round6_final_convergence_fixtures() {
        // a spinner in a drag-mentioning file is not gesture motion
        let r = rules_found(".spin { animation: cm-spin 0.9s linear infinite; }\n// drag handle lives in .handle");
        assert!(!r.contains(&"TM011".to_string()), "{r:?}");
        // test files assert about popovers; they don't style them
        let r = rules_found("describe('x', () => { it('popover scales', () => { expect(popover).toBeTruthy(); }); });");
        assert!(!r.contains(&"TM008".to_string()), "{r:?}");
    }

    #[test]
    fn round8_cluster_fixtures() {
        // delays are waits; ambient loops are constant motion (TM004)
        let r = rules_found(".x { animation-delay: 0.4s; }\n.y { animation: float 3s ease-in-out infinite; }");
        assert!(!r.contains(&"TM004".to_string()), "{r:?}");
        // class strings: flex/gap/select-none are not declarations (TM018/TM040)
        let r = rules_found("className=\"flex gap-2 select-none text-sm\"");
        assert!(!r.contains(&"TM018".to_string()), "{r:?}");
        assert!(!r.contains(&"TM040".to_string()), "{r:?}");
        // onTransitionComplete ≠ onComplete (GS004)
        let r = rules_found("const p = { onTransitionComplete: done, repeat: -1 };");
        assert!(!r.contains(&"GS004".to_string()), "{r:?}");
        // env() in a .ts file cannot hold the meta tag (TM048)
        assert!(!rules_found("const pad = 'env(safe-area-inset-bottom)';").contains(&"TM048".to_string()));
        // app-shell min-height: 100dvh is correct usage (TM042)
        assert!(!rules_found(".shell { min-height: 100dvh; }").contains(&"TM042".to_string()));
        // const setTimer = … and dep arrays are not per-frame state (TM023)
        let r = rules_found("useFrame(() => { requestAnimationFrame(step); });\nconst setTimer = getSetTimeout(w);\n}, [composer, setDpr])");
        assert!(!r.contains(&"TM023".to_string()), "{r:?}");
        // passive listeners cannot preventDefault (TM046)
        assert!(!rules_found("window.addEventListener('touchmove', h, { passive: true });").contains(&"TM046".to_string()));
        // assertions about absence are not animations (TM011)
        let r = rules_found("expect(motion).not.toContain('@keyframes k');\n// drag");
        assert!(!r.contains(&"TM011".to_string()), "{r:?}");
        // useRef hoists the alloc (GS018)
        let r = rules_found("useFrame(() => { spin(); });\nconst v3 = useRef(new Vector3(1, 1, 1));");
        assert!(!r.contains(&"GS018".to_string()), "{r:?}");
        // linear is the sanctioned loop ease (GS005)
        let r = rules_found("gsap.to(a, { repeat: -1, ease: \"linear\" });");
        assert!(!r.contains(&"GS005".to_string()), "{r:?}");
        // ground truth flip (round 10): even the guarded form reads a cleared
        // ref at unmount — their labels call it true (2/3 of GS016's corpus set)
        assert!(rules_found("if (rootRef.current) gsap.killTweensOf(rootRef.current);").contains(&"GS016".to_string()));
        // Array.from( is not gsap.from( (GS022)
        assert!(!rules_found("Array.from(grid.querySelectorAll('.tile'));").contains(&"GS022".to_string()));
    }

    #[test]
    fn round9_tail_class_fixtures() {
        // colour-only Tailwind hover in class strings (TM027)
        let r = rules_found("className=\"hover:text-gray-900 dark:hover:text-black transition-colors\"");
        assert!(!r.contains(&"TM027".to_string()), "{r:?}");
        // title-casing is not avatar initials (TM056)
        let r = rules_found("const heading = base.charAt(0).toUpperCase() + base.slice(1);");
        assert!(!r.contains(&"TM056".to_string()), "{r:?}");
        // same-line className = sized img (TM049)
        assert!(!rules_found("<img className={cls} src={u} alt=\"\" />").contains(&"TM049".to_string()));
        // border-input / select-none are not form fields (TM040)
        let r = rules_found("\"min-h-[2.5rem] w-full rounded-3xl border border-input bg-background\"\n\"\" + \"flex cursor-default select-none items-center\"");
        assert!(!r.contains(&"TM040".to_string()), "{r:?}");
        // animation: { is a config key (TM010)
        assert!(!rules_found("module.exports = { animation: { key: {} } };").contains(&"TM010".to_string()));
    }

    #[test]
    fn fill_mode_prose_collision_fixture() {
        // ordinary English "both" is not the animation: … both shorthand
        let r = rules_found("module.exports = { fix: \"both\" };\n.x { animation-delay: 50ms; }");
        assert!(r.contains(&"TM037".to_string()), "{r:?}");
        // the real shorthand IS a sanctioned fix
        let r = rules_found(".y { animation: fade 300ms ease both; }\n.z { animation-delay: 20ms; }");
        assert!(!r.contains(&"TM037".to_string()), "{r:?}");
    }

    #[test]
    fn paint_self_match_fixture() {
        // `transition-colors` CONTAINS "color" — a Tailwind class is not a paint tween
        let r = rules_found("className=\"rounded px-6 transition-colors hover:bg-gray-50\"");
        assert!(!r.contains(&"TM019".to_string()), "{r:?}");
        // a fluent chain vars line IS a paint tween
        let r = rules_found("const tl = gsap.timeline();\n.to(img, {\n  filter: 'brightness(1.2)',\n});");
        assert!(r.contains(&"TM019".to_string()), "{r:?}");
    }

    #[test]
    fn gs_per_frame_costs_fire() {
        let code = "useFrame(() => {\n  const v = new THREE.Vector3();\n  const tween = gsap.to(node, { x: 1 });\n  const r = node.getBoundingClientRect();\n});";
        let v = rules_found(code);
        assert!(v.contains(&"GS017".to_string()), "{v:?}");
        assert!(v.contains(&"GS018".to_string()), "{v:?}");
        assert!(v.contains(&"GS019".to_string()), "{v:?}");
    }

    #[test]
    fn waivers_suppress_one_rule_locally() {
        let code = ".a { transition: all 200ms ease-in; }\n\
                    // TM017-ok — the `all` here is deliberate for a theme swap\n\
                    .b { transition: all 200ms ease-in; }";
        let mut v = audit(
            &[AuditInput { path: "t.css".into(), code: code.into() }],
            true,
        )
        .findings;
        v.sort_by_key(|f| f.line);
        let tm017: Vec<usize> = v
            .iter()
            .filter(|f| f.rule == "TM017")
            .map(|f| f.line)
            .collect();
        assert_eq!(tm017, vec![1], "waiver at line 2 must cover line 3 only, got {tm017:?}");
    }

    #[test]
    fn gsap_lifecycle_rules_fire() {
        let code = "import { ScrollTrigger } from 'gsap/ScrollTrigger';\n\
                    import { GSDevTools } from 'gsap/GSDevTools';\n\
                    useGSAP(() => {});\n\
                    gsap.to('#dot', { motionPath: '#track', markers: true });";
        let v = rules_found(code);
        assert!(v.contains(&"GS002".to_string()), "{v:?}");
        assert!(v.contains(&"GS003".to_string()), "{v:?}");
        assert!(v.contains(&"GS011".to_string()), "{v:?}");
    }

    #[test]
    fn gsap_matchmedia_needs_both_branches() {
        let code = "gsap.matchMedia().add('(prefers-reduced-motion: reduce)', () => { gsap.set('.a', { opacity: 1 }); });";
        assert!(rules_found(code).contains(&"GS013".to_string()));
    }

    #[test]
    fn gate_pack_curves_are_canonical() {
        // motion-craft's workhorse curve must not be flagged as invented
        let found = rules_found(".a { transition: transform 200ms cubic-bezier(0.16, 1, 0.30, 1); }\n@media (prefers-reduced-motion: reduce) { .a { transition: opacity 200ms ease; } }");
        assert!(!found.contains(&"TM003".to_string()), "{found:?}");
    }
}
