# GSAP Motion Craft

> Distilled from `mehShekari/gsap-motion` (MIT), rewritten. Numeric values verbatim.
> Domain: orchestrated motion — timelines, ScrollTrigger, SVG, lifecycle.

## The pipeline (run in order)

`intent → precedent → targets → trigger → motion language → technique → timeline → implementation → performance → a11y → validate`

- **Intent** — what the visitor should feel or understand. Motion carries meaning (hierarchy, causality, continuity, state, personality) or it goes.
- **Precedent** — grep the codebase's existing animation first. Its triggers, easing, durations, stagger shape and naming are the house language.
- **Technique** — minimum set that works; justify every plugin out loud, and decline it when a transform does the job (never substitute quietly).
- **Timeline** — labels and relative positions, never a pile of `delay` chains.
- **Reduced motion is a design, not a switch** — the reduced branch must set the END state.

## GSAP eases (feel → value)

| Ease | Feel | Use |
| --- | --- | --- |
| `power2.out` | quick start, soft landing | default entrances |
| `power3.out` / `power4.out` | sharper, expensive | cinematic / premium intents |
| `power2.in` | gathers, then leaves | exits only |
| `power2.inOut` | symmetric | moving between two resting states |
| `none` | mechanical, constant | **anything looping**, scrub, marquee |
| `back.out(1.4)` | overshoot | playful — never two at once |
| `elastic.out(1, 0.4)` | wobble | rarely; reads as a toy |
| `sine.inOut` | gentle breath | ambient loops |
| `expo.out` | dramatic arrival | one hero moment |

Failure rules: a non-`none` ease on a repeating tween makes the seam visible; `inOut` on an entrance feels pushed. House curve: `CustomEase.create("brand", "M0,0 C0.16,1 0.3,1 1,1")`.

## Feelings → values

| Intent | Duration | Ease | Note |
| --- | --- | --- | --- |
| cinematic | 600–900ms | `power3.out` | `expo.out` once; 1s+ is one hero beat |
| premium | 350–500ms | `power3.out` | no overshoot |
| playful | 200–350ms | `back.out(1.4)` | one element only |
| alive (loops) | 1s+ | `sine.inOut` / `none` | |
| technical | 200–500ms | `none` / `power2.out` / stepped | |
| organic | 600–900ms | `sine.inOut` | overlapping |

Durations read as: 80–150ms instant · 200–300ms responsive · 350–500ms deliberate · 600–900ms considered · 1s+ a performance. Stagger: 0.03–0.06s wave · 0.08–0.12s countable (3–6 items) · 0.15s+ sequence. Over 8 items use total: `stagger: { amount: 0.6, from: "start" }`. Overlap beats at 60–75% of the previous. Exits run 60–70% of entrance duration.

## Lifecycle (React)

- `useGSAP` (`@gsap/react`): runs before paint (`from`/`set` flash nothing), auto context cleanup, survives StrictMode. Tweens built in handlers/promises need `contextSafe`; inside `mm.add` use the callback's second arg `(context, contextSafe)`.
- `gsap.context(fn, root)`: scopes selectors; `revert()` restores inline styles (what unmount wants), `kill()` only stops tweens. Auto-collects tweens, timelines, ScrollTrigger, Observer, Draggable, SplitText, matchMedia. **Timers, window/document listeners, Resize/IntersectionObserver are yours.**
- `gsap.matchMedia` — register BOTH conditions (`prefers-reduced-motion: no-preference` **and** `: reduce`). A reduced-only registration leaves everyone's branch dead and the page silently ships no animation. The reduced branch sets the end state (a `from` that never runs leaves the element invisible). Honors mid-session preference flips; plain `matchMedia().matches` does not.

## ScrollTrigger

- Play once in view: no `scrub`, normal easing. Motion tied to scroll: `scrub: true` + `ease: "none"`. Slight lag: `scrub: 1` (the number is catch-up seconds).
- `toggleActions: "play none none reverse"` = the usual reveal; `"play none none none"` plays once.
- One trigger + stagger for a group — never a trigger per item.
- Pins: no `overflow: hidden` ancestor on the scroll axis; pin adds wrapper + spacer (breaks sibling/`:first-child` selectors); `position: sticky` is cheaper when there is no timeline. Under Lenis use `pinType: "transform"` on fine pointers, `"fixed"` on coarse.
- Lenis wiring: one clock — `lenis.on("scroll", ScrollTrigger.update)`, `gsap.ticker.add(raf, false, true)`, `gsap.ticker.lagSmoothing(0)`, never `autoRaf: true`. `ScrollTrigger.refresh()` after fonts, images and route changes.

## Per-stack adapters

- **Vue/Nuxt** — create in `onMounted` inside a context, `onUnmounted(() => ctx.revert())`. `<KeepAlive>` deactivates, not unmounts: `onActivated`/`onDeactivated`.
- **Svelte** — `$effect` → context + returned `ctx.revert()`. Target `data-*` attributes (the compiler rewrites classes).
- **Astro** — build on `astro:page-load`, revert on `astro:before-swap`, `ScrollTrigger.refresh()` on `astro:after-swap`. Avoid `client:visible` for entrance animations (race).
- **Three.js** — GSAP is orchestration only. Tween `mesh.position`/`.rotation`/`.scale`/`material`/`uniforms.*` (not `mesh`). Set `transparent: true` before animating opacity. `camera.lookAt` overwrites tweened rotation — tween a proxy. ctx.revert covers tweens only; Three disposal and the rAF loop are yours.
- **R3F** — `useFrame` = continuous clock logic, GSAP = transitions. `frameloop="demand"` needs `onUpdate: invalidate`. Never 3D values in React state.
- **Vanilla** — `mountReveal(root)` returns `() => ctx.revert()` as the whole teardown contract.

## SVG constraints

- Inline the SVG; `viewBox` required (MotionPath aligns in user units).
- DrawSVG drives `stroke-dasharray/-offset`: `"0%"`, `"100%"`, `"50% 100%"`, `"20% 20%"`. `pathLength="…"` rescales the dash maths — remove it.
- MorphSVG: both sides must be `<path>` (`convertToPath(...)` otherwise); keep node counts within ~3× or it "reads as a smear"; targets unpainted (`fill="none" stroke="none"`) but **still rendered** (`display:none` leaves no geometry); hardcode `findShapeIndex()` results.
- MotionPath: `align` is the one people forget; `alignOrigin: [0.5, 0.5]`; `start: 1, end: 0` reverses the path for RTL.
- Transform origin: set `transformOrigin`/`svgOrigin` no later than the first scale/rotate/skew. A `fromTo` whose origin sits only in to-vars leaves SVG elements offset (offset = origin distance from top-left × the scale delta). Fix: origin in from-vars, `gsap.set` first, or `smoothOrigin: false`.
- Generated export classes (`.st1`, `.cls2`) collide between inlined SVGs — convert to attributes.
