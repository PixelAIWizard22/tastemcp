# SVG, Lottie, Page Transitions, Glass

> Distilled from `iart-ai/web-animation-skills` (MIT), rewritten. Values verbatim.
> Domain: the four techniques the core corpus does not cover.

## SVG animation

**Stroke draw-on** — `stroke-dasharray: var(--len); stroke-dashoffset: var(--len)` → animate offset to 0 (`draw 1.4s ease forwards`). Length via `path.getTotalLength()` (geometry only; text must become paths; pad `len + 1`; compound `d` draws all subpaths at once — split and stagger `animation-delay`). Visible fraction = `1 − dashoffset / pathLength`. **No-JS variant**: `pathLength="1"` then dasharray/offset `1` → 0. Direction follows point order. Set the start value before the transition (one rAF tick).

**Morphing** — naive morphing needs identical command counts; use GSAP MorphSVG (free since 3.12) with `shapeIndex: "auto"`, `type: "rotational"` for organic shapes, `map: "size" | "position" | "complexity"`, or Flubber `interpolate(a, b, { maxSegmentLength: 2 })`. Icon toggles: 3 `<line>`s, `translateY(6px) rotate(±45deg)`, 0.25s — **`transform-box: fill-box` is essential for SVG rotation**.

**Motion paths** — GSAP MotionPath `{ path, align, autoRotate, alignOrigin: [0.5, 0.5] }`; CSS `offset-path: path(...)` + `offset-rotate: auto`; SMIL `<animateMotion><mpath href="#track"/></animateMotion>`. Loops use `ease: "none"`.

**Gradients/filters** — animate `gradientTransform` (sheen: translate −1 → 1 over 2s); `feDisplacementMap`/`feGaussianBlur` are paint-heavy — sparing.

**SVGO for animation**: `removeViewBox: false, cleanupIds: false, mergePaths: false, convertShapeToPath: false, removeHiddenElems: false, inlineStyles: false`, plus `removeDimensions` and `prefixIds` (id collisions = last definition wins).

## Lottie

- `.lottie` (dotLottie) over `.json`: 60–80% smaller, bundles animations/images/theming. Prefer `@lottiefiles/dotlottie-web` over legacy `lottie-web`.
- Control: `play/pause/stop/setSpeed/setMode("forward"|"reverse"|"bounce"|"reverse-bounce")/setFrame/setSegment`; `totalFrames`/`duration` valid only after `load`; `destroy()` on unmount.
- Scroll-driven: `autoplay: false` + `setFrame(progress × (total − 1))`; freeze/unfreeze offscreen via IntersectionObserver.
- Theming: `manifest.themes` + `setThemeData({...})`; hand-patching shape colors is brittle — last resort.
- **AE export**: expressions are unsupported (bake to keyframes) — the "#1 source of looks wrong in product". Also unsupported: most effects, 3D layers/cameras, audio. Text → shapes or enable Glyphs. Trim the work area exactly.
- Reduced motion: never autoplay a loop — static frame or a play control.

## Page transitions (Next.js App Router)

Why `AnimatePresence` exit "never fires": App Router unmounts the old route immediately. Exit needs (1) a wrapper that persists, (2) a child `key` that changes per route, (3) the outgoing subtree still rendering its OLD content (else it renders the new route's data — the FrozenRouter trick: snapshot `LayoutRouterContext` and re-provide it).

`app/template.tsx` remounts per navigation (unlike `layout.tsx`) + `AnimatePresence mode="wait" initial={false}` + `<PageTransition key={pathname}>`. Durations 0.2–0.4s; slow exits with `mode="wait"` feel laggy.

Modern alternative: View Transitions — `@view-transition { navigation: auto; }`, guard `if (document.startViewTransition) startViewTransition(() => router.push(href))`, `::view-transition-old(root) { animation: fade 0.25s both reverse; }`.

Debug order: wrapper mounted → stable changing key → `exit` on a direct `motion.*` child → `mode="wait"` → FrozenRouter → `'use client'` everywhere → single child under `mode="wait"`.

## Glassmorphism

Four ingredients: frost `backdrop-filter: blur(16px) saturate(160%)` (+ `-webkit-` for Safari) · translucency alpha 0.08–0.18 · edge: hairline border brighter than the fill + masked 1px top-left-lit ring · depth: `0 8px 32px rgba(0,0,0,0.25)` + inset highlights.

Tiers: light chrome `blur(8–12px)` / alpha 0.08–0.14 · heavy modal `blur(24–40px)` / alpha 0.10–0.18 · dark glass `rgba(0,0,0,0.3)`. Glass needs a busy backdrop — over flat color it does nothing. Anti-banding: noise tile overlay at `opacity: 0.04` (≤ 0.06).

Motion: animate transform/box-shadow/background and **snap** blur (animating blur radius is the most expensive path). Specular sweep: skewed −15° white gradient, `sweep 4s ease-in-out infinite`. Liquid-glass refraction (`feTurbulence` 0.008 0.012 → `feDisplacementMap scale=22`, churn 12–20s): `scale` 8–14 subtle, 20–30 pronounced, >40 molten — one hero element only.

Performance: limit glass count (a dozen tanks scroll FPS); never stack `backdrop-filter`s (quadratic); cap radius at 40px over large areas; promote with `translateZ(0)` and drop `will-change` after.

A11y, non-negotiable: `@media (prefers-reduced-transparency: reduce)` → solid surface, `backdrop-filter: none`, drop grain · `@supports not (backdrop-filter: blur(1px))` → near-solid fallback · verify ≥ 4.5:1 body / ≥ 3:1 large text against the brightest region of the backdrop.

## Reduced motion, tiered (WCAG 2.3.3 / C39 / 2.2.2)

1. **Remove** (vestibular triggers): parallax, large-area slides, big scale/zoom, 3D spin, auto carousels/marquees, smooth-scroll hijacking, scroll-jacked pinned scenes, motion paths.
2. **Soften**: replace displacement with a ≤200ms opacity fade (a 600ms slide-in becomes a 150ms cross-fade) so elements do not teleport.
3. **Keep**: opacity fades, color/background transitions, focus-ring transitions, loading indicators, essential motion.

Global net (`0.01ms !important` + `iteration-count: 1` + `scroll-behavior: auto`), then intentional Tier-3 overrides on top. JS: `matchMedia` change listener for live OS toggles; GSAP `matchMedia()` with both branches; do not instantiate Lenis when reduced. Auto-motion over 5s needs a pause control (`aria-pressed` + `animation-play-state: paused`) regardless of the query.
