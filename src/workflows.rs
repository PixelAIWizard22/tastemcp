//! Per-skill workflow cards — the "how to actually use this" layer that turns
//! each skill into a repeatable procedure anchored on tastemcp tools.

/// Short, imperative workflow for a skill prompt.
pub fn card(name: &str) -> &'static str {
    CARDS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, c)| *c)
        .unwrap_or(DEFAULT)
}

const DEFAULT: &str =
    "Read the skill knowledge, apply it to the task, then validate with `audit_animations`.";

static CARDS: &[(&str, &str)] = &[
    (
        "animate",
        "1. **Gate first** — frequency of the trigger and named purpose decide whether anything animates at all. Keyboard-initiated or 100×/day actions: no animation, say so and stop.\n2. **Cheapest tool that works** — CSS transition / `@starting-style` / CSS animation / WAAPI / Motion, in that order. Need a component (toast, drawer, command menu)? `get_skill(\"pick-ui-library\")` instead of hand-rolling.\n3. **Ingredients from tokens** — `get_tokens` for easing + duration; `emit_tokens` if the project has no token layer yet. Properties: `transform`/`opacity` only (`clip-path` sanctioned, `height` only for accordions). Never `scale(0)`.\n4. **Ship the edges with it** — interruptibility, exit, `prefers-reduced-motion`, hover gating.\n5. `audit_animations` on the output before presenting.",
    ),
    (
        "animate-expo",
        "1. Gate: should it animate at all (same frequency table as `animate`).\n2. Platform constraints first — gestures and springs off the JS thread (Reanimated worklets), screen transitions via the navigator, sheets/haptics via the platform primitives.\n3. Ingredients from `get_tokens`; pick the RN/Expo recipes via `get_skill(\"animate-expo\", doc: \"RECIPES.md\")`.\n4. `audit_animations` on the output.",
    ),
    (
        "review-animations",
        "1. Run `audit_animations` on the diff/files first — it encodes the hard rules with line numbers.\n2. Then read `get_skill(\"review-animations\", doc: \"STANDARDS.md\")` for the per-element duration budgets and judgment calls the engine can't see (purpose, hierarchy, whether it should move at all).\n3. Report findings strictly: rule, where, why, fix. No vibes-only praise. Re-run `audit_animations` on any fix you apply.",
    ),
    (
        "improve-animations",
        "1. Enumerate the motion surface (grep transitions/animations/motion components) and run `audit_animations` per file.\n2. Read `get_skill(\"improve-animations\", doc: \"AUDIT.md\")` and fill the audit; prioritize by severity × frequency.\n3. Emit self-contained plans (`get_skill(\"improve-animations\", doc: \"PLAN-TEMPLATE.md\")`) — one plan per fix, each executable by a cheaper agent without this conversation.",
    ),
    (
        "animation-performance",
        "1. `audit_animations` catches the static offenders (animated layout properties, `transition: all`, non-composited properties).\n2. Read the skill for the runtime half: main-thread work under load, paint storms, long tasks, too many composited layers.\n3. Fix with `transform`/`opacity`, compositor-friendly CSS/WAAPI for predetermined motion, and verify frame timing before claiming smooth.",
    ),
    (
        "remove-animations",
        "1. Walk the frequency gate: keyboard shortcuts, command palette, tooltips in groups, fade-ins on every section.\n2. Anything at 100×/day gets zero animation; delete rather than shorten.\n3. `audit_animations` afterwards — its no-animation rules double as the removal checklist.",
    ),
    (
        "find-animation-opportunities",
        "1. Inventory where state changes are illegible or content teleports — those are candidates.\n2. Apply the restraint gate: the best animation is often none. Deliver two lists: motion that earns its place, and explicitly what NOT to animate.\n3. For the chosen few, hand over to `animate` (or use the `animate` prompt).",
    ),
    (
        "choreograph",
        "1. Name the group: what leads, what follows, what runs in parallel, what stays still.\n2. Stagger from `get_tokens` (stagger/delay values), offsets from the token table — `get_skill(\"choreograph\", doc: \"RECIPES.md\")` for grouped patterns.\n3. `audit_animations` the result (delay-per-tooltip and similar group smells are rules).",
    ),
    (
        "gestures",
        "1. Classify: drag, swipe-to-dismiss, sheet. Read the skill for the tracking/release/catch requirements.\n2. 1:1 finger tracking, carry release velocity, be catchable mid-animation (springs, not timed tweens).\n3. Tokens for spring configs; `audit_animations` for the static traps (JS-thread gestures, `touch-action`, hover-only affordances).",
    ),
    (
        "mobile-native",
        "1. `audit_animations` first — it flags the classic traps (100vh, sub-16px inputs, sticky `:hover`, tap-highlight, `touch-action`, momentum).\n2. Then walk the skill's checklist at a phone viewport for the judgment items (safe areas, keyboard overlap, scroll chaining).\n3. Fix and re-audit.",
    ),
    (
        "fix-layout-shift",
        "1. Load pages at mobile + desktop widths on a slow connection; record shifts on load and after interaction.\n2. Match causes against `get_skill(\"fix-layout-shift\", doc: \"CATALOG.md\")` — fix the cause (dimensions, font loading, reserved space), never mask it.\n3. Before/after evidence for every fix; `audit_animations` catches the static CLS patterns in code.",
    ),
    (
        "break-ui",
        "1. Generate worst-case fixtures from `get_skill(\"break-ui\", doc: \"CATALOG.md\")`: long names, one-letter names, weird emails, huge counts, empty lists, long labels, RTL.\n2. Run the UI against them at extreme widths; record what breaks.\n3. Fix layout (truncation, wrapping, min/max) — then `audit_animations` if any fix touched motion.",
    ),
    (
        "prototype",
        "1. Clarify the one design question each variant answers; 2–4 variants, not ten.\n2. Read `get_skill(\"prototype\", doc: \"PICKER.md\")` for the switcher pattern; build variants side by side behind one control.\n3. Judge with `emil-design-eng` principles; the winner goes through `audit_animations` before it ships.",
    ),
    (
        "animation-vocabulary",
        "Use before writing any motion request: name intent (feedback / spatial / state), the verb (fade, slide, spring, morph), where it starts/ends, how it interrupts and exits. Precision in gets precision out. Pair with `get_tokens` so the words map to real values.",
    ),
    (
        "pick-ui-library",
        "1. Name the component (toast, drawer, command menu, dropdown…).\n2. Consult the trusted-library list in the skill; never hand-roll primitives that need focus management, and never install an abandoned package.\n3. If the library ships its own motion, keep its defaults unless `animate` says otherwise.",
    ),
    (
        "apple-design",
        "Reference lens, not a build skill: apply Apple's motion principles (fluidity, continuity, perceived performance, direct manipulation) when judging or designing interactions. Pair with `emil-design-eng`.",
    ),
    (
        "emil-design-eng",
        "The philosophy layer — read before large UI work and when taste conflicts seem unresolvable. Covers polish, component design, motion decisions, invisible details. Everything else operationalizes it.",
    ),
    (
        "learn-taste",
        "Run at END of session: collect every design correction made (including hand edits), turn each into a rule + reason in DESIGN.md, one rule per mistake so the next agent doesn't repeat it. Feed the rules back through `audit_animations`-style checks where possible.",
    ),
    (
        "ask-emil",
        "Router. Describe the situation; return the right skill or sequence (idea → build → review → ship) with one line on why. Use `route` for ranked matches.",
    ),
    (
        "ask-sonner",
        "Sonner-specific: setup, styling, recipes, common issues. Read `get_skill(\"ask-sonner\", doc: \"API.md\")` for API details. Toast motion follows the token budgets (toasts are a documented duration exception).",
    ),
    (
        "write-swift",
        "SwiftUI work: idiomatic structure and the platform's own motion vocabulary (matched geometry, withAnimation, spring APIs). Use `emit_tokens(\"swiftui\")` for the token set when porting values from web.",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::knowledge;

    #[test]
    fn every_skill_has_a_card() {
        for s in knowledge::SKILLS {
            assert_ne!(
                card(s.name),
                DEFAULT,
                "skill {} has no workflow card",
                s.name
            );
        }
    }
}
