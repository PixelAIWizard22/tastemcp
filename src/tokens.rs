//! Canonical animation tokens — the values, queryable and generatable.
//!
//! Every value is verbatim from the source corpus (Emil Kowalski's skills; see
//! `ATTRIBUTION.md` and the `source` strings). The agent queries them
//! (`get_tokens`) or generates a code layer (`emit_tokens`) instead of
//! recalling numbers. Invented values are exactly what the rule engine flags.

use serde::Deserialize;
use serde_json::{Value, json};

// ---------------------------------------------------------------- data ----

pub struct Easing {
    pub name: &'static str,
    pub css: &'static str,
    /// Four control points (for programmatic emitters).
    pub bezier: (f64, f64, f64, f64),
    /// `core` = the token system; `recipe` = sanctioned recipe-level curve.
    pub tier: &'static str,
    pub intent: &'static str,
    pub source: &'static str,
}

pub struct Duration {
    pub name: &'static str,
    pub ms: u16,
    pub intent: &'static str,
    pub source: &'static str,
}

/// Per-element duration budgets from the review standards. A duration outside
/// `[min_ms, max_ms]` on that element class is a finding.
pub struct Budget {
    pub element: &'static str,
    pub min_ms: u16,
    pub max_ms: u16,
    pub default_ms: u16,
    pub easing: &'static str,
    pub note: &'static str,
}

pub struct Spring {
    pub name: &'static str,
    /// `motion` (motion.dev) | `physics` | `reanimated` (Expo).
    pub form: &'static str,
    /// Verbatim config — copy it, don't paraphrase the numbers.
    pub config: &'static str,
    pub intent: &'static str,
    pub source: &'static str,
}

pub struct Scale {
    pub name: &'static str,
    pub value: &'static str,
    pub intent: &'static str,
    pub source: &'static str,
}

pub struct Const {
    pub name: &'static str,
    pub value: &'static str,
    pub intent: &'static str,
    pub source: &'static str,
}

pub static EASINGS: &[Easing] = &[
    Easing {
        name: "ease-out",
        css: "cubic-bezier(0.23, 1, 0.32, 1)",
        bezier: (0.23, 1.0, 0.32, 1.0),
        tier: "core",
        intent: "strong ease-out for UI — entering/exiting, and the default. Feels faster than ease-in at the same duration",
        source: "review-animations/STANDARDS.md",
    },
    Easing {
        name: "ease-in-out",
        css: "cubic-bezier(0.77, 0, 0.175, 1)",
        bezier: (0.77, 0.0, 0.175, 1.0),
        tier: "core",
        intent: "strong ease-in-out — moving/morphing on screen",
        source: "review-animations/STANDARDS.md",
    },
    Easing {
        name: "ease-drawer",
        css: "cubic-bezier(0.32, 0.72, 0, 1)",
        bezier: (0.32, 0.72, 0.0, 1.0),
        tier: "core",
        intent: "iOS-like drawer/sheet curve (from Ionic) — drawers, sheets, edge-attached motion",
        source: "review-animations/STANDARDS.md",
    },
    Easing {
        name: "ease-keyword",
        css: "ease",
        bezier: (0.25, 0.1, 0.25, 1.0),
        tier: "core",
        intent: "the bare `ease` keyword — sanctioned ONLY for hover/color change and Sonner's 400ms toast. Built-in easings are too weak for deliberate animations",
        source: "animate/SKILL.md §Easing and duration / review-animations/STANDARDS.md",
    },
    Easing {
        name: "linear",
        css: "linear",
        bezier: (0.0, 0.0, 1.0, 1.0),
        tier: "core",
        intent: "constant motion (marquee, progress) and deliberate hold phases (hold-to-confirm 2s)",
        source: "animate/SKILL.md §Easing and duration",
    },
    Easing {
        name: "ease-sheet-small",
        css: "cubic-bezier(0.165, 0.84, 0.44, 1)",
        bezier: (0.165, 0.84, 0.44, 1.0),
        tier: "recipe",
        intent: "small floating drawer not touching the screen edge (0.2s)",
        source: "gestures/SKILL.md",
    },
    Easing {
        name: "ease-draw",
        css: "cubic-bezier(0.645, 0.045, 0.355, 1)",
        bezier: (0.645, 0.045, 0.355, 1.0),
        tier: "recipe",
        intent: "SVG line-draw (stroke-dashoffset) sequences",
        source: "choreograph/RECIPES.md",
    },
    Easing {
        name: "ease-crossfade",
        css: "cubic-bezier(0.25, 1, 0.5, 1)",
        bezier: (0.25, 1.0, 0.5, 1.0),
        tier: "recipe",
        intent: "Motion crossfade container resizing (duration 0.27); same curve as the gate pack's ease-out-quart",
        source: "choreograph/RECIPES.md",
    },
    // --- gate pack family (propiter/motion-craft, Apache-2.0 — see ATTRIBUTION.md)
    Easing {
        name: "ease-out-expo",
        css: "cubic-bezier(0.16, 1, 0.30, 1)",
        bezier: (0.16, 1.0, 0.30, 1.0),
        tier: "pack",
        intent: "gate-pack entrance workhorse (modal/toast/dropdown opening)",
        source: "packs/gate.md",
    },
    Easing {
        name: "ease-out-quint",
        css: "cubic-bezier(0.22, 1, 0.36, 1)",
        bezier: (0.22, 1.0, 0.36, 1.0),
        tier: "pack",
        intent: "gate-pack dramatic soft landing",
        source: "packs/gate.md",
    },
    Easing {
        name: "ease-out-quart",
        css: "cubic-bezier(0.25, 1, 0.50, 1)",
        bezier: (0.25, 1.0, 0.50, 1.0),
        tier: "pack",
        intent: "gate-pack tooltip/popover curve; short transitions on hover/colour",
        source: "packs/gate.md",
    },
    Easing {
        name: "ease-in-out-cubic",
        css: "cubic-bezier(0.65, 0, 0.35, 1)",
        bezier: (0.65, 0.0, 0.35, 1.0),
        tier: "pack",
        intent: "gate-pack on-screen move/morph (reorder, resize)",
        source: "packs/gate.md",
    },
    Easing {
        name: "ease-in-out-quart",
        css: "cubic-bezier(0.76, 0, 0.24, 1)",
        bezier: (0.76, 0.0, 0.24, 1.0),
        tier: "pack",
        intent: "gate-pack stronger symmetric move",
        source: "packs/gate.md",
    },
    Easing {
        name: "ease-in-quint",
        css: "cubic-bezier(0.64, 0, 0.78, 0)",
        bezier: (0.64, 0.0, 0.78, 0.0),
        tier: "pack",
        intent: "the ONE sanctioned ease-in: accelerating fully off-screen (exits only, ~30% faster than entrance)",
        source: "packs/gate.md",
    },
    Easing {
        name: "ease-back-out",
        css: "cubic-bezier(0.34, 1.56, 0.64, 1)",
        bezier: (0.34, 1.56, 0.64, 1.0),
        tier: "pack",
        intent: "playful overshoot — rare, never on professional surfaces, never twice in one component",
        source: "packs/gate.md",
    },
];

/// GSAP named eases (different ecosystem from the CSS curves — a GSAP
/// `power3.out` is never a "weak builtin"). Values from the gsap pack.
pub static GSAP: &[Const] = &[
    Const { name: "power2.out",  value: "quick start, soft landing",   intent: "default entrance ease", source: "packs/gsap.md" },
    Const { name: "power3.out",  value: "sharper, expensive-feeling",  intent: "cinematic (600–900ms) / premium (350–500ms) intents", source: "packs/gsap.md" },
    Const { name: "power4.out",  value: "sharpest arrival",            intent: "one dramatic moment", source: "packs/gsap.md" },
    Const { name: "power2.in",   value: "gathers, then leaves",        intent: "exits only", source: "packs/gsap.md" },
    Const { name: "power2.inOut", value: "symmetric",                  intent: "moving between two resting states", source: "packs/gsap.md" },
    Const { name: "none",        value: "mechanical, constant",        intent: "anything looping, scrub, marquee — a non-none ease shows the seam", source: "packs/gsap.md" },
    Const { name: "back.out(1.4)", value: "overshoot",                 intent: "playful — one element at a time", source: "packs/gsap.md" },
    Const { name: "elastic.out(1, 0.4)", value: "wobble",              intent: "rare; reads as a toy", source: "packs/gsap.md" },
    Const { name: "sine.inOut",  value: "gentle breath",               intent: "ambient loops", source: "packs/gsap.md" },
    Const { name: "expo.out",    value: "dramatic arrival",            intent: "one hero beat (cinematic)", source: "packs/gsap.md" },
    Const { name: "brand",       value: "CustomEase.create(\"brand\", \"M0,0 C0.16,1 0.3,1 1,1\")", intent: "house curve", source: "packs/gsap.md" },
];

pub static DURATIONS: &[Duration] = &[
    Duration { name: "press",          ms: 160, intent: "button press: transform 160ms var(--ease-out), :active scale(0.97) — budget 100–160ms (mobile-web variant 100ms; Apple press 100ms)", source: "animate/RECIPES.md + STANDARDS.md" },
    Duration { name: "tooltip",        ms: 125, intent: "tooltip enter/exit — budget 125–200ms", source: "animate/RECIPES.md" },
    Duration { name: "popover",        ms: 200, intent: "popover/dropdown/menu/select — budget 150–250ms (tooltips, small popovers 125–200ms)", source: "animate/RECIPES.md" },
    Duration { name: "modal",          ms: 250, intent: "modal + backdrop — budget 200–500ms", source: "animate/RECIPES.md" },
    Duration { name: "drawer",         ms: 500, intent: "drawer/sheet with var(--ease-drawer) — budget 200–500ms (the documented exception tier)", source: "animate/RECIPES.md" },
    Duration { name: "toast",          ms: 400, intent: "Sonner-style toast: 400ms `ease` — THE named exception to both the 300ms cap and ease-out", source: "review-animations/STANDARDS.md" },
    Duration { name: "accordion",      ms: 200, intent: "accordion/collapse: height 200ms var(--ease-out) + opacity — the sanctioned height animation", source: "animate/RECIPES.md" },
    Duration { name: "stagger-item",   ms: 300, intent: "stagger group entrance (fadeIn 300ms, delays 50/90/120ms)", source: "animate/RECIPES.md" },
    Duration { name: "crossfade",      ms: 200, intent: "crossfade mask: filter 200ms ease + opacity 200ms ease with blur(2px) bridge", source: "animate/RECIPES.md" },
    Duration { name: "adaptive-fade-min", ms: 150, intent: "adaptive fade floor: clamp(0.15s, Δheight/500, 0.27s)", source: "choreograph/RECIPES.md" },
    Duration { name: "adaptive-fade-max", ms: 270, intent: "adaptive fade ceiling: clamp(0.15s, Δheight/500, 0.27s)", source: "choreograph/RECIPES.md" },
    Duration { name: "hold-confirm",   ms: 2000, intent: "hold-to-confirm fill: clip-path 2s linear (deliberate, asymmetric) — release is 200ms var(--ease-out)", source: "animate/RECIPES.md" },
    Duration { name: "tab-indicator",  ms: 250, intent: "tab indicator clip-path 250ms var(--ease-in-out)", source: "animate/RECIPES.md" },
    Duration { name: "scroll-reveal",  ms: 600, intent: "marketing scroll reveal: clip-path 600ms var(--ease-in-out), once: true — marketing can be longer", source: "animate/RECIPES.md" },
    Duration { name: "waapi-reveal",   ms: 1000, intent: "WAAPI reveal: duration 1000, fill forwards, cubic-bezier(0.77, 0, 0.175, 1)", source: "review-animations/STANDARDS.md" },
    Duration { name: "picker-highlight", ms: 250, intent: "picker highlight slide (the deliberate width exception): transform+width 250ms cubic-bezier(0.23, 1, 0.32, 1)", source: "prototype/PICKER.md" },
    Duration { name: "picker-item",    ms: 150, intent: "picker item: color 150ms ease-out + transform 160ms cubic-bezier(0.23, 1, 0.32, 1)", source: "prototype/PICKER.md" },
    Duration { name: "reduced-fallback", ms: 200, intent: "reduced-motion fallback: animation: fade 0.2s ease — reduced means fewer and gentler, not zero", source: "review-animations/STANDARDS.md" },
    Duration { name: "exit",           ms: 200, intent: "exit runs ~20% faster than enter (e.g. enter 250ms, exit 200ms)", source: "emil-design-eng/SKILL.md" },
    Duration { name: "rn-press",       ms: 120, intent: "RN press feedback 100–150ms (recipe 120ms) with scale 0.97", source: "animate-expo/RECIPES.md" },
    Duration { name: "rn-state-change", ms: 175, intent: "RN toggle/chip/small state change 150–200ms", source: "animate-expo/SKILL.md" },
    Duration { name: "rn-screen-push", ms: 350, intent: "iOS push screen transition (platform default) — tabs: animation 'none'", source: "animate-expo/SKILL.md" },
    Duration { name: "rn-toast-enter", ms: 300, intent: "RN toast FadeInDown 300ms EASE_OUT; exit FadeOutDown 250ms (~20% faster)", source: "animate-expo/RECIPES.md" },
];

pub static BUDGETS: &[Budget] = &[
    Budget { element: "button",    min_ms: 100, max_ms: 160, default_ms: 160, easing: "ease-out",   note: "press feedback; scale(0.97) on :active (range 0.95–0.98)" },
    Budget { element: "press",     min_ms: 100, max_ms: 160, default_ms: 160, easing: "ease-out",   note: "any pressable; respond on pointerdown, not click" },
    Budget { element: "tooltip",   min_ms: 125, max_ms: 200, default_ms: 125, easing: "ease-out",   note: "after the first opens, neighbours in a group open instantly (data-instant, 0ms)" },
    Budget { element: "popover",   min_ms: 125, max_ms: 200, default_ms: 200, easing: "ease-out",   note: "hidden state scale(0.95); transform-origin at the trigger" },
    Budget { element: "dropdown",  min_ms: 150, max_ms: 250, default_ms: 200, easing: "ease-out",   note: "hidden state scale(0.95)" },
    Budget { element: "select",    min_ms: 150, max_ms: 250, default_ms: 200, easing: "ease-out",   note: "" },
    Budget { element: "menu",      min_ms: 150, max_ms: 250, default_ms: 200, easing: "ease-out",   note: "transform-origin at the trigger; never stagger a high-frequency menu" },
    Budget { element: "modal",     min_ms: 200, max_ms: 500, default_ms: 250, easing: "ease-out",   note: "documented exception to the 300ms cap; hidden state scale(0.96); transform-origin: center is correct — modals are exempt from the trigger-origin rule" },
    Budget { element: "dialog",    min_ms: 200, max_ms: 500, default_ms: 250, easing: "ease-out",   note: "same tier as modal" },
    Budget { element: "drawer",    min_ms: 200, max_ms: 500, default_ms: 500, easing: "ease-drawer", note: "documented exception; translateY(100%) closed; small floating drawers use 0.2s ease-sheet-small" },
    Budget { element: "sheet",     min_ms: 200, max_ms: 500, default_ms: 500, easing: "ease-drawer", note: "documented exception; gesture-driven: track 1:1, spring release seeded with velocity" },
    Budget { element: "toast",     min_ms: 250, max_ms: 400, default_ms: 400, easing: "ease-keyword", note: "THE named exception: Sonner's 400ms `ease`. RN toast: enter 300ms, exit 250ms. Always a fixed-position overlay" },
    Budget { element: "accordion", min_ms: 150, max_ms: 300, default_ms: 200, easing: "ease-out",   note: "the sanctioned height animation (no transform equivalent); overflow: hidden" },
    Budget { element: "marketing", min_ms: 300, max_ms: 1200, default_ms: 600, easing: "ease-in-out", note: "marketing/explanatory can be longer; scroll reveal fires once ({ once: true })" },
    Budget { element: "ui",        min_ms: 100, max_ms: 300, default_ms: 200, easing: "ease-out",   note: "the global cap: UI animations stay under 300ms" },
];

pub static SPRINGS: &[Spring] = &[
    Spring {
        name: "apple-standard",
        form: "motion",
        config: "{ type: \"spring\", duration: 0.5, bounce: 0.2 }",
        intent: "the recommended form — Apple-style feel (drag-to-dismiss settle seeded with release velocity)",
        source: "review-animations/STANDARDS.md + gestures/SKILL.md",
    },
    Spring {
        name: "apple-critical",
        form: "motion",
        config: "{ type: \"spring\", duration: 0.4, bounce: 0 }",
        intent: "critically damped default (Apple-design skill) — button-close and zero-bounce settles",
        source: "apple-design/SKILL.md",
    },
    Spring {
        name: "physics-traditional",
        form: "motion",
        config: "{ type: \"spring\", mass: 1, stiffness: 100, damping: 10 }",
        intent: "traditional physics form (also useSpring mouse-tracking: { stiffness: 100, damping: 10 })",
        source: "review-animations/STANDARDS.md + emil-design-eng",
    },
    Spring {
        name: "direction-stepper",
        form: "motion",
        config: "<MotionConfig transition={{ type: \"spring\", duration: 0.5, bounce: 0 }}>",
        intent: "direction-aware stepper / whole-group timing family",
        source: "choreograph/RECIPES.md",
    },
    Spring {
        name: "rn-settle",
        form: "reanimated",
        config: "{ duration: 400, dampingRatio: 1 }",
        intent: "default settle (snap back home)",
        source: "animate-expo/SKILL.md",
    },
    Spring {
        name: "rn-reposition",
        form: "reanimated",
        config: "{ duration: 400, dampingRatio: 0.8, velocity }",
        intent: "reposition / snap-back, seeded with gesture velocity",
        source: "animate-expo/SKILL.md",
    },
    Spring {
        name: "rn-sheet",
        form: "reanimated",
        config: "{ duration: 300, dampingRatio: 0.8, velocity }",
        intent: "sheet/drawer settle; dismissal adds overshootClamping: true at the screen edge",
        source: "animate-expo/SKILL.md + RECIPES.md",
    },
];

pub static SCALES: &[Scale] = &[
    Scale { name: "enter",          value: "scale(0.9–0.97) + opacity: 0", intent: "entrance start — NEVER scale(0): nothing in the real world appears from nothing (canonical fix: scale(0.95); opacity: 0)", source: "review-animations/STANDARDS.md" },
    Scale { name: "press",          value: "scale(0.97)",                  intent: ":active press feedback, transition: transform 160ms var(--ease-out) — subtle range 0.95–0.98; Apple press is 100ms ease-out", source: "review-animations/STANDARDS.md + apple-design" },
    Scale { name: "popover-hidden", value: "scale(0.95) + opacity: 0",     intent: "popover/dropdown/menu hidden state", source: "animate/RECIPES.md" },
    Scale { name: "tooltip-hidden", value: "scale(0.97) + opacity: 0",     intent: "tooltip hidden state", source: "animate/RECIPES.md" },
    Scale { name: "modal-hidden",   value: "scale(0.96) + opacity: 0",     intent: "modal hidden state (transform-origin: center)", source: "animate/RECIPES.md" },
    Scale { name: "chip-exit",      value: "scale: 0.95",                  intent: "chip exit / crossfade 0.96", source: "choreograph/RECIPES.md" },
    Scale { name: "hover-desktop",  value: "scale(1.05)",                  intent: "hover motion example (desktop); mobile example 1.02 — hover scale on non-primary cards is a smell", source: "review-animations/STANDARDS.md + mobile-native" },
    Scale { name: "blur-mask",      value: "filter: blur(2px) + opacity: 0.7", intent: "crossfade bridge — keep animated blur under 20px; 2–5px is enough", source: "review-animations/STANDARDS.md + animation-performance" },
    Scale { name: "enter-rise",     value: "translateY(6px / 8px / 10px / 12px)", intent: "entrance offsets by importance (lead 12px, support 8px/6px, stagger 8px) — percentages beat hardcoded px for full-width motion", source: "review-animations/STANDARDS.md + choreograph" },
];

pub static STAGGER: &[Const] = &[
    Const { name: "product-step",   value: "30–80ms between items",        intent: "product UI stagger; total under ~300ms", source: "review-animations/STANDARDS.md + choreograph" },
    Const { name: "product-tail",   value: "first ~5 only; beyond 5 share the 5th's delay", intent: "so the group never takes longer than ~300ms", source: "choreograph/SKILL.md" },
    Const { name: "marketing-step", value: "100–150ms steps",              intent: "on 0.5–0.6s entrances (marketing/first-run only)", source: "choreograph/SKILL.md" },
    Const { name: "reduce-target",  value: "cap 30ms per item or fade the group as one", intent: "triggered by >80ms per item or >300ms total", source: "remove-animations/SKILL.md" },
    Const { name: "wave",           value: "shrinking gaps (e.g. 120ms then 80ms)", intent: "uniform steps read like linear — a wave, not a metronome; never stagger high-frequency or keyboard-triggered UI", source: "choreograph/SKILL.md (Hard Rule 3) + RECIPES.md" },
    Const { name: "motion-stagger", value: "stagger(0.06, { ease: \"easeOut\" })", intent: "Motion form of a 60ms step", source: "choreograph/RECIPES.md" },
    Const { name: "accent-landing", value: "times: [0.7, 0.9]; others ~40ms behind", intent: "the accent lands in the last ~20% of the timeline; most important element first", source: "choreograph/SKILL.md + RECIPES.md" },
    Const { name: "attention-loop", value: "first run after ~2.5s, repeatDelay ~6s",  intent: "attention loops; avoid slow looping oscillations near 0.2 Hz", source: "choreograph + apple-design" },
];

pub static GESTURE: &[Const] = &[
    Const { name: "dismiss-velocity",  value: "Math.abs(distance)/elapsedMs > ~0.11", intent: "dismiss on velocity OR distance — distance-only makes flicks feel ignored (Motion: info.velocity.y > 500)", source: "review-animations/STANDARDS.md + gestures" },
    Const { name: "dismiss-distance",  value: "~40–50% of travel",                    intent: "the distance arm of the OR", source: "gestures/SKILL.md" },
    Const { name: "rn-commit",         value: "projected > HEIGHT * 0.4",             intent: "Expo sheet commit threshold", source: "animate-expo/RECIPES.md" },
    Const { name: "projection",        value: "project(velocity, decelerationRate = 0.998)", intent: "momentum projection: ((v / 1000) * d) / (1 - d) — 0.998 normal, 0.99 snappier", source: "apple-design + animate-expo" },
    Const { name: "rubberband",        value: "constant = 0.55 (Motion dragElastic ≈ 0.2)", intent: "rubber-banding at boundaries — never a hard stop", source: "apple-design + gestures" },
    Const { name: "hysteresis",        value: "~10px",                                intent: "gesture activation threshold and hit padding", source: "apple-design/SKILL.md" },
    Const { name: "hit-target",        value: "≥ 44×44px (48dp Android)",             intent: "minimum touch target; RN hitSlop={12}, pressRetentionOffset={16}", source: "gestures + animate-expo" },
    Const { name: "active-offset",     value: "activeOffsetY([-10, 10]) / activeOffsetX([-10, 10])", intent: "declare the gesture axis inside scroll views", source: "animate-expo/RECIPES.md" },
    Const { name: "scroll-reveal-trigger", value: "{ once: true, margin: \"-100px\" }", intent: "marketing scroll reveal fires once", source: "emil-design-eng + animate/RECIPES.md" },
    Const { name: "grab-offset",       value: "grabOffset = e.clientY - rect.top",     intent: "track 1:1 from where they grabbed, not element center", source: "apple-design/SKILL.md" },
    Const { name: "relative-velocity", value: "gestureVelocity / (target − current)",  intent: "seed springs with relative velocity (e.g. 50 / 100 = 0.5)", source: "apple-design/SKILL.md" },
];

pub static PERF: &[Const] = &[
    Const { name: "frame-budget",     value: "16.7ms @60fps / 8ms @120Hz", intent: "design against the smaller number; layout recalc on a complex page can take over 100ms", source: "animation-performance/SKILL.md" },
    Const { name: "composite-tier",   value: "transform, opacity",         intent: "composite only — the safe properties", source: "animation-performance/SKILL.md" },
    Const { name: "paint-tier",       value: "box-shadow, border-radius, color", intent: "paint + composite — animate filter: drop-shadow() instead of box-shadow", source: "animation-performance/SKILL.md" },
    Const { name: "layout-tier",      value: "width, height, padding, margin, top, left, border-width", intent: "layout + paint + composite — swap to scale()/translate()", source: "animation-performance/SKILL.md" },
    Const { name: "blur-cap",         value: "animated blur() ≤ 8px and brief (2–5px softens a crossfade); hard ceiling 20px", intent: "heavy blur is expensive, especially Safari", source: "animation-performance + packs/gate.md" },
    Const { name: "exit-ratio",       value: "exits run 60–70% of entrance duration", intent: "reconciled across corpora: Emil '~20% faster', gate '~30% faster', gsap '60–70%' — one tunable here", source: "reconciled: emil-design-eng + packs/gate.md + packs/gsap.md" },
    Const { name: "motion-14_2",      value: "motion ≥ 14.2",             intent: "x/y/scale/rotate shorthands are hardware-accelerated only from 14.2; layout/layoutId/onUpdate/transformTemplate/inertia stay main-thread in every version", source: "animation-performance/SKILL.md" },
    Const { name: "render-budget",    value: "1 React render per frame",   intent: "a re-render every 16.7ms blows the budget alone — write refs/motion values instead of setState in handlers", source: "animation-performance/SKILL.md" },
    Const { name: "will-change",      value: "will-change: transform, only once you see it", intent: "never on * or large containers; every promoted layer costs GPU memory", source: "animation-performance + performance-cheatsheet" },
    Const { name: "waapi",            value: "element.animate()",          intent: "programmatic motion with CSS performance — the middle tool between CSS and Motion", source: "review-animations/STANDARDS.md" },
];

// -------------------------------------------------------------- query -----

fn cjson(c: &Const, category: &str) -> Value {
    json!({ "name": c.name, "category": category, "value": c.value, "intent": c.intent, "source": c.source })
}

fn matches(name: &str, filter: Option<&str>) -> bool {
    match filter {
        None => true,
        Some(f) => {
            let f = f.to_ascii_lowercase();
            name.to_ascii_lowercase().contains(&f)
        }
    }
}

/// `get_tokens` backing query: filter by category, element budget or name.
/// Categories: easing | duration | budget | spring | scale | stagger | gesture | perf.
pub fn query(category: Option<&str>, element: Option<&str>, name: Option<&str>) -> Value {
    if let Some(el) = element {
        let b = BUDGETS
            .iter()
            .find(|b| b.element.eq_ignore_ascii_case(el))
            .or_else(|| BUDGETS.iter().find(|b| b.element == "ui"));
        let ease = EASINGS
            .iter()
            .find(|e| Some(e.name) == b.map(|b| b.easing));
        return json!({
            "element": el,
            "budget": b.map(|b| json!({
                "element": b.element, "category": "budget",
                "min_ms": b.min_ms, "max_ms": b.max_ms, "default_ms": b.default_ms,
                "easing": b.easing, "note": b.note,
            })),
            "recommended": {
                "easing": ease.map(|e| json!({ "name": e.name, "value": e.css, "intent": e.intent })),
                "duration_ms": b.map(|b| b.default_ms),
            },
            "hidden_state": SCALES.iter()
                .find(|s| s.name.starts_with(&format!("{}-", el.split(' ').next().unwrap_or(el))))
                .or_else(|| SCALES.iter().find(|s| s.intent.contains(el)))
                .map(|s| json!({ "name": s.name, "value": s.value })),
            "hard_rules": [
                "transform/opacity only (clip-path is the sanctioned fourth; height only for accordions; RN width only on absolutely-positioned childless elements)",
                "never scale(0) — enter from 0.9–0.97 + opacity 0",
                "never ease-in on UI; built-in ease-out is too weak — use the token curves",
                "reduced motion ships with the animation (fewer and gentler, not zero)",
                "keyboard-initiated and 100×/day actions: no animation at all",
            ],
            "recipes": "get_skill(\"animate\", doc: \"RECIPES.md\") — verbatim per-element recipes",
        });
    }

    let cat = category.map(|c| c.to_ascii_lowercase());
    let cat = cat.as_deref();
    let want = |c: &str| cat.is_none() || cat == Some(c);

    let mut items: Vec<Value> = Vec::new();
    if want("easing") {
        items.extend(
            EASINGS
                .iter()
                .filter(|e| matches(e.name, name))
                .map(|e| json!({
                    "name": e.name, "category": "easing", "value": e.css, "tier": e.tier,
                    "bezier": [e.bezier.0, e.bezier.1, e.bezier.2, e.bezier.3],
                    "intent": e.intent, "source": e.source,
                })),
        );
    }
    if want("duration") {
        items.extend(
            DURATIONS
                .iter()
                .filter(|d| matches(d.name, name))
                .map(|d| json!({
                    "name": d.name, "category": "duration", "value": format!("{}ms", d.ms),
                    "ms": d.ms, "intent": d.intent, "source": d.source,
                })),
        );
    }
    if want("budget") {
        items.extend(
            BUDGETS
                .iter()
                .filter(|b| matches(b.element, name))
                .map(|b| json!({
                    "element": b.element, "category": "budget",
                    "value": format!("{}–{}ms (default {}ms)", b.min_ms, b.max_ms, b.default_ms),
                    "min_ms": b.min_ms, "max_ms": b.max_ms, "default_ms": b.default_ms,
                    "easing": b.easing, "note": b.note,
                })),
        );
    }
    if want("spring") {
        items.extend(
            SPRINGS
                .iter()
                .filter(|s| matches(s.name, name))
                .map(|s| json!({
                    "name": s.name, "category": "spring", "form": s.form, "value": s.config,
                    "intent": s.intent, "source": s.source,
                })),
        );
    }
    if want("scale") {
        items.extend(
            SCALES
                .iter()
                .filter(|s| matches(s.name, name))
                .map(|s| json!({
                    "name": s.name, "category": "scale", "value": s.value,
                    "intent": s.intent, "source": s.source,
                })),
        );
    }
    if want("stagger") {
        items.extend(STAGGER.iter().filter(|c| matches(c.name, name)).map(|c| cjson(c, "stagger")));
    }
    if want("gesture") {
        items.extend(GESTURE.iter().filter(|c| matches(c.name, name)).map(|c| cjson(c, "gesture")));
    }
    if want("perf") | want("performance") {
        items.extend(PERF.iter().filter(|c| matches(c.name, name)).map(|c| cjson(c, "perf")));
    }
    if want("gsap") {
        items.extend(GSAP.iter().filter(|c| matches(c.name, name)).map(|c| cjson(c, "gsap")));
    }

    // project tokens (tastemcp.toml) ride along with tier "project"
    let proj = project();
    for e in proj.easings.iter().filter(|e| matches(e.name.as_str(), name) || want("easing")) {
        if want("easing") {
            items.push(json!({
                "name": e.name, "category": "easing", "value": e.css, "tier": "project",
                "intent": e.intent, "source": proj.source,
            }));
        }
    }
    for d in proj.durations.iter().filter(|d| want("duration")) {
        if matches(d.name.as_str(), name) || name.is_none() {
            items.push(json!({
                "name": d.name, "category": "duration", "value": format!("{}ms", d.ms),
                "ms": d.ms, "tier": "project", "intent": d.intent, "source": proj.source,
            }));
        }
    }

    json!({
        "items": items,
        "usage": "Values are canonical — use them verbatim or via `emit_tokens`. Never invent cubic-beziers or durations (rule TM003/TM004). Project tokens (tastemcp.toml) extend, never fork.",
    })
}

// ------------------------------------------------- project overrides ----
// "Extend the codebase's tokens, don't fork them" — a project declares its own
// curves/durations in `tastemcp.toml` and everything downstream (query, emit,
// and the rule engine's canonical-curve whitelist) honours them.

use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Deserialize, Default)]
struct ProjectFile {
    #[serde(default)]
    easings: HashMap<String, ProjectEasing>,
    #[serde(default)]
    durations: HashMap<String, ProjectDuration>,
}

#[derive(Debug, Deserialize)]
struct ProjectEasing {
    css: String,
    #[serde(default)]
    intent: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ProjectDuration {
    ms: u16,
    #[serde(default)]
    intent: Option<String>,
}

pub struct ProjEase {
    pub name: String,
    pub css: String,
    pub bezier: Option<[f64; 4]>,
    pub intent: String,
}

pub struct ProjDur {
    pub name: String,
    pub ms: u16,
    pub intent: String,
}

pub struct ProjectTokens {
    pub source: String,
    pub easings: Vec<ProjEase>,
    pub durations: Vec<ProjDur>,
}

/// Parse `cubic-bezier(a, b, c, d)` into control points.
pub fn parse_bezier(css: &str) -> Option<[f64; 4]> {
    let start = css.find("cubic-bezier(")? + "cubic-bezier(".len();
    let end = css[start..].find(')')? + start;
    let vals: Option<Vec<f64>> = css[start..end]
        .split(',')
        .map(|p| p.trim().parse::<f64>().ok())
        .collect();
    let vals = vals?;
    if vals.len() == 4 {
        Some([vals[0], vals[1], vals[2], vals[3]])
    } else {
        None
    }
}

/// Pure parse (testable). Unknown easing forms (keyword, linear) are kept with
/// no bezier and simply never whitelisted as curves.
pub fn parse_project(source: &str, text: &str) -> Result<ProjectTokens, String> {
    let f: ProjectFile =
        toml::from_str(text).map_err(|e| format!("tastemcp.toml parse error: {e}"))?;
    let mut easings: Vec<ProjEase> = f
        .easings
        .into_iter()
        .map(|(name, e)| ProjEase {
            bezier: parse_bezier(&e.css),
            css: e.css,
            intent: e.intent.unwrap_or_else(|| "project token (extend, don't fork)".into()),
            name,
        })
        .collect();
    easings.sort_by(|a, b| a.name.cmp(&b.name));
    let mut durations: Vec<ProjDur> = f
        .durations
        .into_iter()
        .map(|(name, d)| ProjDur {
            name,
            ms: d.ms,
            intent: d.intent.unwrap_or_else(|| "project token".into()),
        })
        .collect();
    durations.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(ProjectTokens {
        source: source.to_string(),
        easings,
        durations,
    })
}

static PROJECT: OnceLock<ProjectTokens> = OnceLock::new();

/// Resolved project tokens: `$TASTEMCP_TOKENS` file if set, else `./tastemcp.toml`
/// if present, else empty. Loaded once per process.
pub fn project() -> &'static ProjectTokens {
    PROJECT.get_or_init(|| {
        let path = std::env::var("TASTEMCP_TOKENS")
            .ok()
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("tastemcp.toml"));
        match std::fs::read_to_string(&path) {
            Ok(text) => parse_project(&path.display().to_string(), &text)
                .unwrap_or_else(|e| ProjectTokens { source: format!("(invalid: {e})"), easings: vec![], durations: vec![] }),
            Err(_) => ProjectTokens { source: "(none)".into(), easings: vec![], durations: vec![] },
        }
    })
}

impl ProjectTokens {
    pub fn bezier_allowed(&self, vals: &[f64]) -> bool {
        self.easings.iter().any(|e| {
            e.bezier
                .map(|b| vals.len() >= 4 && (0..4).all(|i| (vals[i] - b[i]).abs() < 0.001))
                .unwrap_or(false)
        })
    }
}

// ------------------------------------------------------------- emitters ----

const CORE: &[&str] = &["ease-out", "ease-in-out", "ease-drawer", "linear"];

fn picked<'a, T>(
    all: &'a [T],
    name_of: fn(&T) -> &'static str,
    names: Option<&[String]>,
) -> Vec<&'a T> {
    match names {
        None => all
            .iter()
            .filter(|t| CORE.contains(&name_of(t)) || name_of(t) == "press" || name_of(t) == "tooltip" || name_of(t) == "popover" || name_of(t) == "modal" || name_of(t) == "drawer" || name_of(t) == "toast")
            .collect(),
        Some(want) => all
            .iter()
            .filter(|t| want.iter().any(|w| w.eq_ignore_ascii_case(name_of(t))))
            .collect(),
    }
}

/// Generate the token layer in one of: `css`, `tailwind`, `motion`,
/// `react-native`, `swiftui`. Values are emitted verbatim.
pub fn emit(format: &str, names: Option<&[String]>) -> Result<String, String> {
    let easings = picked(EASINGS, |e| e.name, names);
    let durations = picked(DURATIONS, |d| d.name, names);
    let springs = picked(SPRINGS, |s| s.name, names);

    let out = match format.to_ascii_lowercase().as_str() {
        "css" | "css-vars" | "css-variables" => {
            let mut s = String::from(
                "/* tastemcp tokens — canonical animation values (Emil Kowalski's skill corpus) */\n:root {\n",
            );
            for e in &easings {
                let key = match e.name {
                    "ease-keyword" => "ease".to_string(),
                    other => format!("ease-{}", other.trim_start_matches("ease-")),
                };
                s.push_str(&format!("  --{}: {};\n", key, e.css));
            }
            for d in &durations {
                s.push_str(&format!("  --duration-{}: {}ms;\n", d.name, d.ms));
            }
            s.push_str("}\n");
            s
        }
        "tailwind" => {
            let tf: Vec<String> = easings
                .iter()
                .map(|e| format!("        '{}': '{}'", e.name, e.css))
                .collect();
            let td: Vec<String> = durations
                .iter()
                .map(|d| format!("        '{}': '{}ms'", d.name, d.ms))
                .collect();
            format!(
                "// tastemcp tokens — tailwind.config\ntheme: {{\n  extend: {{\n    transitionTimingFunction: {{\n{}\n    }},\n    transitionDuration: {{\n{}\n    }},\n  }},\n}},\n",
                tf.join(",\n"),
                td.join(",\n")
            )
        }
        "motion" | "motion-dev" | "framer" => {
            let mut s = String::from("// tastemcp tokens — motion.dev\nexport const tokens = {\n  easing: {\n");
            for e in &easings {
                if e.name == "linear" {
                    s.push_str("    'linear': 'linear',\n");
                } else if e.name == "ease-keyword" {
                    s.push_str("    'ease': 'ease', // sanctioned only for hover/color + Sonner's 400ms toast\n");
                } else {
                    s.push_str(&format!(
                        "    '{}': [{}, {}, {}, {}],\n",
                        e.name, e.bezier.0, e.bezier.1, e.bezier.2, e.bezier.3
                    ));
                }
            }
            s.push_str("  },\n  duration: {\n");
            for d in &durations {
                s.push_str(&format!("    '{}': {},\n", d.name, (d.ms as f64) / 1000.0));
            }
            s.push_str("  },\n  spring: {\n");
            for sp in &springs {
                s.push_str(&format!("    // {}\n    '{}': {},\n", sp.intent, sp.name, sp.config));
            }
            s.push_str("  },\n} as const;\n");
            s
        }
        "react-native" | "rn" | "expo" | "reanimated" => {
            let mut s = String::from(
                "// tastemcp tokens — React Native / Expo (Reanimated)\nimport { Easing } from 'react-native-reanimated';\n\nexport const EASE_OUT = Easing.bezier(0.23, 1, 0.32, 1);\nexport const EASE_IN_OUT = Easing.bezier(0.77, 0, 0.175, 1);\nexport const EASE_SHEET = Easing.bezier(0.32, 0.72, 0, 1); // iOS sheet curve\n\nexport const tokens = {\n  easing: {\n",
            );
            for e in &easings {
                match e.name {
                    "ease-out" => s.push_str("    'ease-out': EASE_OUT,\n"),
                    "ease-in-out" => s.push_str("    'ease-in-out': EASE_IN_OUT,\n"),
                    "ease-drawer" => s.push_str("    'ease-drawer': EASE_SHEET,\n"),
                    "linear" => s.push_str("    'linear': Easing.linear,\n"),
                    "ease-keyword" => s.push_str("    'ease': Easing.ease, // Sonner-style toast exception\n"),
                    _ => s.push_str(&format!(
                        "    '{}': Easing.bezier({}, {}, {}, {}),\n",
                        e.name, e.bezier.0, e.bezier.1, e.bezier.2, e.bezier.3
                    )),
                }
            }
            s.push_str("  },\n  duration: {\n");
            for d in &durations {
                s.push_str(&format!("    '{}': {},\n", d.name, d.ms));
            }
            s.push_str("  },\n  spring: {\n");
            for sp in &springs {
                if sp.form == "reanimated" {
                    s.push_str(&format!("    // {}\n    '{}': {},\n", sp.intent, sp.name, sp.config));
                }
            }
            s.push_str("  },\n} as const;\n");
            s
        }
        "swiftui" | "swift" => {
            // Honest note: the corpus prescribes no SwiftUI motion tokens —
            // these are ported approximations of the web tokens.
            let mut s = String::from(
                "// tastemcp tokens — SwiftUI\n// Ported approximations: the source corpus prescribes no SwiftUI motion\n// values. Prefer platform defaults where they already feel right (apple-design).\nimport SwiftUI\n\nenum Motion {\n",
            );
            for e in &easings {
                let call = match e.name {
                    "linear" => "linear".to_string(),
                    "ease-keyword" => "easeInOut".to_string(),
                    n if n.starts_with("ease-out") => "easeOut".to_string(),
                    "ease-in-out" => "easeInOut".to_string(),
                    _ => "timingCurve(0.32, 0.72, 0, 1)".to_string(),
                };
                let ms = match e.name {
                    "ease-drawer" => 500,
                    "ease-keyword" => 400,
                    _ => 250,
                };
                s.push_str(&format!(
                    "    static let {} = Animation.{}(duration: {})\n",
                    e.name.replace('-', "_").replace('.', "_"),
                    call,
                    (ms as f64) / 1000.0
                ));
            }
            s.push_str("    // Spring configs from the corpus (motion form) map to spring(response:dampingFraction:)\n");
            s.push_str("    static let spring_standard = Animation.spring(response: 0.5, dampingFraction: 0.8)\n");
            s.push_str("    static let spring_critical = Animation.spring(response: 0.4, dampingFraction: 1.0)\n");
            s.push_str("}\n");
            s
        }
        other => {
            return Err(format!(
                "unknown format '{other}'; use css, tailwind, motion, react-native or swiftui"
            ))
        }
    };
    Ok(out)
}

/// Full catalog as JSON (for tests and `get_tokens` with no filters).
pub fn catalog() -> Value {
    query(None, None, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_all_formats() {
        for f in ["css", "tailwind", "motion", "react-native", "swiftui"] {
            let code = emit(f, None).unwrap_or_else(|e| panic!("{f}: {e}"));
            assert!(code.contains("ease"), "{f} output looks wrong:\n{code}");
        }
    }

    #[test]
    fn element_budget_lookup_works() {
        let v = query(None, Some("toast"), None);
        assert_eq!(v["budget"]["element"], "toast");
        // the Sonner exception: 400ms `ease`
        assert_eq!(v["budget"]["max_ms"], 400);
        assert_eq!(v["recommended"]["duration_ms"], 400);
    }

    #[test]
    fn hidden_state_falls_back_to_element_intent() {
        let v = query(None, Some("dropdown"), None);
        assert!(v["hidden_state"].is_object(), "dropdown should resolve a hidden state");
    }

    #[test]
    fn gsap_namespace_and_exit_ratio() {
        let v = query(Some("gsap"), None, Some("power3"));
        assert_eq!(v["items"][0]["name"], "power3.out");
        let p = query(Some("perf"), None, Some("exit-ratio"));
        assert!(p["items"][0]["value"].as_str().unwrap().contains("60–70%"));
    }

    #[test]
    fn project_tokens_extend_not_fork() {
        let text = "[easings.brand-out]\ncss = \"cubic-bezier(0.22, 1, 0.36, 1)\"\nintent = \"our entrance\"\n[durations.brand-ui]\nms = 220\n";
        let p = parse_project("tastemcp.toml", text).unwrap();
        assert_eq!(p.easings.len(), 1);
        assert!(p.bezier_allowed(&[0.22, 1.0, 0.36, 1.0]));
        assert!(!p.bezier_allowed(&[0.9, 0.0, 0.5, 1.0]));
        assert_eq!(p.durations[0].ms, 220);
    }

    #[test]
    fn canonical_easing_is_verbatim() {
        let v = query(Some("easing"), None, Some("ease-out"));
        assert_eq!(v["items"][0]["value"], "cubic-bezier(0.23, 1, 0.32, 1)");
    }

    #[test]
    fn press_budget_is_100_160() {
        let v = query(None, Some("button"), None);
        assert_eq!(v["budget"]["min_ms"], 100);
        assert_eq!(v["budget"]["max_ms"], 160);
    }

    #[test]
    fn springs_are_verbatim_configs() {
        let v = query(Some("spring"), None, Some("apple-standard"));
        assert_eq!(v["items"][0]["value"], "{ type: \"spring\", duration: 0.5, bounce: 0.2 }");
    }
}
