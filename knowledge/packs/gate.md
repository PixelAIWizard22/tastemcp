# Tool Gate & Motion Patterns

> Distilled from `propiter/motion-craft` (Apache-2.0, © propiter), rewritten. Values verbatim.
> Domain: choosing the cheapest tool that works, and the named patterns worth building.

## The decision gate

Climb only when the rung below genuinely cannot express it:
**CSS → @starting-style → Motion → View Transitions → GSAP** (Lottie sideways, for After Effects exports only).

| Need | Tool | Not |
| --- | --- | --- |
| hover / focus / press / colour state | CSS `transition` | a JS animation lib |
| enter/exit on mount, no JS state | CSS `@starting-style` | `useEffect(setMounted)` dance |
| enter/exit tied to React state, layout shift, gestures | Motion (`motion/react`) | hand-rolled refs + `setState` |
| same-page or cross-page element morph | View Transitions API | heavy JS |
| orchestrated timeline, scrub, pin, SVG draw/morph | GSAP + ScrollTrigger | CSS (cannot orchestrate/scrub) |
| designer-authored vector export | lottie-web / dotLottie | rebuilding by hand |

Pre-gate frequency check: seen constantly (shortcuts, command palette) → no animation at all · often (hovers) → minimal/fast or nothing · occasional (modals, drawers, toasts) → standard purposeful · rare/first-run → delight allowed. Every animation answers: orientation, feedback, continuity, or explanation. If you cannot say which in a sentence, delete it.

## The patterns (with their numbers)

1. **Staggered reveal** — delay 0/60/120ms, step 40–80ms; `translateY(16px)` → 0, 0.6s `--ease-out-expo`.
2. **Optimistic press** — `transition: transform 120ms`, `:active { scale(0.97) }` (range 0.95–0.98).
3. **Origin-aware popover** — `transform-origin` bound to the trigger (Radix/Base UI var), 160ms, closed `scale(0.96)`. Modals stay centered.
4. **Shared-element morph** — `document.startViewTransition(() => update())` + matching `view-transition-name`; fallback Motion `layoutId`.
5. **Drag-to-dismiss** — dismiss if `|offset| > THRESHOLD || velocity > 0.4` px/ms; damping past the boundary; pointer capture; springs.
6. **Scroll-scrub with pin** — `{ scrub: true, start: "top top", end: "+=100%", pin: true }`; follow the scrollbar, never drive it.
7. **Skeleton → content** — `opacity 240ms`; a faster shimmer makes the wait feel shorter.
8. **Height expand** — the grid trick: `grid-template-rows: 0fr → 1fr`, 240ms, `> div { overflow: hidden }`; or `interpolate-size: allow-keywords`.
9. **Number ticker** — rAF interpolation or spring + transform; reduced motion snaps to the final value.
10. **Reduced variant** — required for every pattern: keep the opacity fade (≤200ms), drop translation/scale/spin.

## Curves (own family — do not mix with the core token set mid-component)

```css
--ease-out-expo:     cubic-bezier(0.16, 1, 0.30, 1);   /* entrances, workhorse */
--ease-out-quint:    cubic-bezier(0.22, 1, 0.36, 1);
--ease-out-quart:    cubic-bezier(0.25, 1, 0.50, 1);   /* tooltip/popover */
--ease-in-out-cubic: cubic-bezier(0.65, 0, 0.35, 1);   /* on-screen move/morph */
--ease-in-out-quart: cubic-bezier(0.76, 0, 0.24, 1);
--ease-drawer:       cubic-bezier(0.32, 0.72, 0, 1);   /* sheets */
--ease-in-quint:     cubic-bezier(0.64, 0, 0.78, 0);   /* full exit only */
--ease-back-out:     cubic-bezier(0.34, 1.56, 0.64, 1);/* playful overshoot, rare */
```

Springs (Motion): `{ type: "spring", duration: 0.5, bounce: 0.2 }` Apple-style · `stiffness 300, damping 30` classic · `stiffness 500, damping 32` snappy UI · `stiffness 150, damping 18` soft weighty sheets. Bounce 0.1–0.3, playful/drag only.

Durations: press 80–150ms · hover 100–200ms · tooltip 120–200ms · dropdown 150–250ms · modal/drawer 200–350ms · page/hero reveal 400–700ms. Interactive UI under ~300ms. **Exits ~30% faster than entrances.** `ease-in` is allowed exactly once: accelerating fully off-screen.

## Anti-patterns (the slop catalog)

`transition: all` · animating width/height/top/left/margin/padding · `scale(0)` entrances · `ease-in` on anything the user waits to see · built-in `ease` everywhere (reads default, not designed) · >300ms interactive UI · equal enter/exit speed · animation on high-frequency actions · ungated `:hover` transforms · keyframes on rapidly re-triggered elements · missing `prefers-reduced-motion` · `transform-origin: center` on anchored popovers · bounce on professional surfaces · scroll-jacking · ten micro-animations at once · permanent `will-change` · Motion `x/y/scale` shorthands under load · heavy `blur()` masking (keep ≤ 8px and brief; the core ceiling is 20px).

## Reduced motion done right

`0.01ms, not 0s` — `animation-duration: 0.01ms !important; transition-duration: 0.01ms !important; animation-iteration-count: 1 !important` (0s breaks `transitionend` listeners; without `iteration-count: 1` infinite loops keep churning). Then deliberately re-enable comprehension-aiding fades on top. The global net alone over-removes.
