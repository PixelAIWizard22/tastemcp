# Design Systems & Anti-Slop

> Distilled from `MengTo/Skills` and `VoltAgent/awesome-claude-design` (both MIT), rewritten.
> Domain: visual identity, tokens, and the reflex patterns that make UI look generated.
> (Only vetted entries from these corpora are represented — see ATTRIBUTION.md.)

## The anti-slop gate

"A slop pattern is a choice made by reflex rather than for the product." Before polishing, run:

1. **One focal point per viewport. One primary action per flow.**
2. **Proximity before containers. Hierarchy before labels.**
3. **The remove-test**: remove it mentally — if meaning survives and clarity improves, delete it.
4. New colors, fonts, radii, shadows, spacing outside the local system require a stated reason.

Named sins: purple-to-blue gradients everywhere · tracked uppercase eyebrows on every heading · cards-in-cards · bento grids by fashion · tiny mono labels pretending to be technical · `scale` hover that moves the target away from the pointer · pulsing dots faking live data · rainbow palettes (one accent only).

Audit output shape: Priority × Class, 5–8 findings max. P0 blocks completion/accessibility or shows deceptive proof → P3 polish.

## The design system file (DESIGN.md)

Nine sections, and "keep token, rule, and rationale in the same file":

1. Visual theme & atmosphere · 2. color palette **with semantic roles** (→ CSS variables) · 3. typography rules (type scale + fallbacks) · 4. component styling (buttons/inputs/cards/nav with states) · 5. layout principles (spacing scale, grid, whitespace rhythm) · 6. depth & elevation (shadow tokens, surface hierarchy) · 7. do's and don'ts · 8. responsive behavior (breakpoints, touch targets, collapse rules) · 9. agent prompt guide (→ generated SKILL.md).

When no system exists: define one before polishing — type roles, spacing rhythm, palette, radii, borders, shadows, imagery, icons, motion.

## Typography

- Roles over sizes: display / heading / body / micro-label. H1 tight leading (≈1.05) at 700; body readable at 400; micro labels wider tracking, never below 11px; body 16–18px (16px floor for inputs — iOS zooms below it).
- Display can be fluid: `clamp(3rem, 8vw, 8.5rem)`; single family pushed across weights beats three families.
- Prose measure capped (~65ch) independently of display width. Reserve descender space. Inspect at 320px and with enlarged text.

## Depth & shadows

Three-strength elevation ladder, one strength per component state, never stacked or tinted. Shape pattern (measured): sm = `0 2px 3px -1px rgba(0,0,0,0.1)` + 1px ring `rgba(25,28,33,0.08)` · md = six-layer 6%-alpha stack ending `0 24px 24px -12px …` · lg = six-layer up to `0 100px 80px rgba(0,0,0,0.12)`. The ring (`0 0 0 1px`) matters more than the blur.

## Reusable SVG asset contract

One self-contained `<svg viewBox="0 0 480 360">` (4:3) per asset, **presentation attributes only** — no `<style>`, no `class`, no `<script>`/`<image>`/`<foreignObject>`, no external `href`/`url()` (page CSS must not clobber it; sandbox must survive it). Prefix every id per asset (`dk-`, `cr2-`) — inlined assets share a document and unprefixed gradient ids silently collide (last definition wins). Lint rejects off-palette colors.

## Aesthetic presets vs systems

Named aesthetic moods (clean-minimal-beige, dark-glass, editorial-tech, …) and brand studies ("Stripe — signature purple gradients, weight-300 elegance") are **presets, not rulebooks**: pick one, then run the anti-slop gate against the product, because a preset applied by reflex is itself slop.
