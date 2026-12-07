//! Recall harness — the other axis of precision work.
//!
//! Every rule must fire on its own canonical violation. Precision fixtures
//! (in `src/rules.rs`) say "never fire on this"; this file says "always fire
//! on THAT" — so a calibration fix can never silently kill true positives.
//! A rule without a firing example here is a rule nobody has proven works.
//!
//! Run strict so info-level rules are covered too.

use tastemcp::rules::{AuditInput, audit};

fn fires(code: &str) -> Vec<String> {
    audit(
        &[AuditInput {
            path: "recall.tsx".into(),
            code: code.into(),
        }],
        true,
    )
    .findings
    .into_iter()
    .map(|f| f.rule)
    .collect()
}

/// (rule id, a snippet that MUST trip it) — one per rule, TM001..GS023.
pub const MUST_FIRE: &[(&str, &str)] = &[
    // ---- core: easing & timing
    ("TM001", ".a { transition: opacity 200ms ease-in; }"),
    ("TM002", ".a { transition: opacity 200ms ease-out; }"),
    ("TM003", ".a { transition-timing-function: cubic-bezier(0.4, 0, 0.2, 1); }"),
    ("TM004", ".a { transition: opacity 500ms cubic-bezier(0.23, 1, 0.32, 1); }"),
    ("TM005", ".tooltip { transition: transform 350ms cubic-bezier(0.23, 1, 0.32, 1); }"),
    // ---- physicality
    ("TM006", ".a { transform: scale(0); }"),
    ("TM007", "const x = { initial: { opacity: 0 } };"),
    ("TM008", "/* popover */\n.popover { transform-origin: center; }"),
    ("TM009", "button:hover { opacity: 0.8; }"),
    // ---- interruptibility
    ("TM010", "// toggle\n@keyframes pop {}"),
    ("TM011", "function G() { onDragStart(); }\n@keyframes k {}"),
    ("TM012", "function D() { if (info.offset.y > 200) dismiss(); }"),
    ("TM013", "function D() { onPointerDown={start}; }"),
    ("TM014", "const dragging = isDragging();\n.x { transition: opacity 200ms; }"),
    ("TM015", "<FadeInDown />\n<FadeOutUp />"),
    ("TM016", ".x { transition: opacity 200ms; }\n.y { pointer-events: none; }"),
    // ---- performance
    ("TM017", ".a { transition: all 200ms; }"),
    ("TM018", ".a { transition: width 300ms cubic-bezier(0.23, 1, 0.32, 1); }"),
    ("TM019", ".a { transition: box-shadow 200ms cubic-bezier(0.23, 1, 0.32, 1); }"),
    ("TM020", ".a { filter: blur(30px); }"),
    ("TM021", ".kid { transform: translateX(var(--swipe-amount)); }"),
    ("TM022", "<motion.div layoutId=\"card\" />"),
    ("TM023", "useFrame(() => { requestAnimationFrame(() => setCount(c + 1)); });"),
    ("TM024", ".a { will-change: transform, opacity, filter; }"),
    // ---- accessibility
    ("TM025", ".a { transition: transform 200ms var(--ease-out); }"),
    ("TM026", "@media (prefers-reduced-motion: reduce) { .a { animation: none; transition: none; } }"),
    ("TM027", ".a:hover { transform: scale(1.1); }"),
    ("TM028", ".glass { backdrop-filter: blur(12px); }"),
    // ---- frequency & purpose
    ("TM029", "// command palette\n.palette { transition: transform 200ms cubic-bezier(0.23, 1, 0.32, 1); }\n@media (prefers-reduced-motion: reduce) { .palette { transition: none; } }"),
    ("TM030", "// dropdown\n.item { animation-delay: calc(var(--i) * 40ms); }"),
    ("TM031", "whileInView one\nwhileInView two\nwhileInView three"),
    ("TM032", "card hover:scale-105"),
    ("TM033", ".badge { animation: pulse 2s infinite; }"),
    // ---- choreography
    ("TM034", ".x { animation-delay: calc(var(--i) * 30ms); }"),
    ("TM035", "gsap.to(a, { delay: index * 120 });"),
    ("TM036", ".x { animation-delay: 50ms; }\n.y { pointer-events: none; }"),
    ("TM037", ".x { animation-delay: 50ms; }"),
    ("TM038", "<AnimatePresence><C exit={x} /></AnimatePresence>"),
    // ---- mobile web
    ("TM039", "<meta name=\"viewport\" content=\"user-scalable=no\" />"),
    ("TM040", "input { font-size: 14px; }"),
    ("TM041", ".shell { height: 100vh; }"),
    ("TM042", ".hero { height: 100dvh; }"),
    ("TM043", ".tappable { color: red; }"),
    ("TM044", "button:hover { opacity: 0.8; }"),
    ("TM045", ".carousel { touch-action: none; } /* scroll */"),
    ("TM046", "function on(e) { e.preventDefault(); }\n// touchmove"),
    ("TM047", "body {\n  user-select: none;\n}"),
    ("TM048", "<html>\n<div style=\"padding: env(safe-area-inset-bottom)\"></div>\n</html>"),
    // ---- layout shift
    ("TM049", "<img src=\"a.png\" />"),
    ("TM050", "/* fade in */\n.wrap { min-height: 100vh; }"),
    ("TM051", "@font-face { font-display: swap; }"),
    ("TM052", "const count = votes;"),
    ("TM053", "body.lock { overflow: hidden; }"),
    ("TM054", "if (!mounted) return null;"),
    // ---- worst-case data
    ("TM055", ".t { word-break: break-all; }"),
    ("TM056", "const a = name.charAt(0);"),
    ("TM057", "// avatar\n<img src={u} />"),
    ("TM058", ".t { text-overflow: ellipsis; }"),
    // ---- react native / expo
    ("TM059", "const p = PanResponder.create({});"),
    ("TM060", "const v = new Animated.Value(0);"),
    ("TM061", "runOnJS(f);"),
    ("TM062", "<View>{shared.get()}</View>"),
    ("TM063", "// FlatList row\n<Row entering={x} />"),
    ("TM064", "const v = interpolate(p, [0, 1], [0, 10]);"),
    ("TM065", "<Row entering={FadeIn.duration(300)} />"),
    ("TM066", "Keyboard.addListener('keyboardDidShow', f);"),
    ("TM067", "useAnimatedStyle(() => ({ elevation: withTiming(2) }))"),
    ("TM068", "transform: [{ scale: 1 }, { translateY: 4 }],"),
    ("TM069", "// toast\n<View style={{ bottom: 16 }} />"),
    ("TM070", "// drag\ngesture.onUpdate((e) => { x = Math.min(e.x, max); });"),
    // ---- swift
    ("TM071", "Task {\n  withAnimation { state = 1 }\n}"),
    ("TM072", "visualEffect { self.pulse }"),
    // ---- gsap lifecycle (wave 1)
    ("GS001", "import { useState } from 'react';\nuseEffect(() => { gsap.to(el, { x: 1 }); });"),
    ("GS002", "import { ScrollTrigger } from 'gsap/ScrollTrigger';"),
    ("GS003", "gsap.to(a, { scrollTrigger: { markers: true } });"),
    ("GS004", "onComplete: done,\nrepeat: -1,"),
    ("GS005", "gsap.to(a, { repeat: -1, ease: 'power2.out' });"),
    ("GS006", "gsap.to(a, { scrollTrigger: { scrub: 1, ease: 'power2.out' } });"),
    ("GS007", "items.map((i) => {\n  ScrollTrigger.create({ trigger: i });\n});"),
    ("GS008", "gsap.timeline();\nt.delay: 1\ndelay: 2\ndelay: 3"),
    ("GS009", "onPointerMove()\n  gsap.to(el, { x: 1 });"),
    ("GS010", "import gsap from 'gsap/all';"),
    ("GS011", "gsap.to(el, { motionPath: '#track' });"),
    ("GS012", "gsap.to(a, { repeat: -1 });"),
    ("GS013", "gsap.matchMedia().add('(prefers-reduced-motion: reduce)', () => {});"),
    // ---- gsap lifecycle (wave 2)
    ("GS014", "const d = new Draggable(el);"),
    ("GS015", "const ctx = gsap.context(() => {});"),
    ("GS016", "killTweensOf(ref.current);"),
    ("GS017", "useFrame(() => {\n  gsap.to(el, { x: 1 });\n});"),
    ("GS018", "useFrame(() => {\n  const v = new Vector3();\n});"),
    ("GS019", "useFrame(() => {\n  const r = el.getBoundingClientRect();\n});"),
    ("GS020", "gsap.to(a, { transformOrigin: 'center', scale: 2 });"),
    ("GS021", "window.addEventListener('resize', f);"),
    ("GS022", "gsap.from('.card', {});\ngsap.from('.card', {});"),
    ("GS023", "useGSAP(fn, [dep]);\nScrollTrigger.create();"),
];

#[test]
fn every_rule_fires_on_its_canonical_violation() {
    let mut lost = Vec::new();
    for (id, code) in MUST_FIRE {
        if !fires(code).contains(&id.to_string()) {
            lost.push(*id);
        }
    }
    assert!(
        lost.is_empty(),
        "RECALL LOST — these rules no longer fire on their own violation: {lost:?}"
    );
}

#[test]
fn every_rule_in_the_catalog_has_a_recall_fixture() {
    // the catalog is the source of truth; nothing ships unproven
    let catalog = tastemcp::rules::catalog_markdown();
    let mut missing = Vec::new();
    for r in tastemcp::rules::RULES {
        if !MUST_FIRE.iter().any(|(id, _)| *id == r.id) {
            missing.push(r.id);
        }
        assert!(
            catalog.contains(r.id),
            "rule {} missing from catalog",
            r.id
        );
    }
    assert!(missing.is_empty(), "rules with no recall fixture: {missing:?}");
}
