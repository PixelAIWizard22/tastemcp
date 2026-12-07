# tastemcp

**Design & animation taste, as a computable MCP server.**

Agent skills like [emilkowalski/skills](https://github.com/emilkowalski/skills) give coding
agents superb UI/animation judgment — as prose. You load 300 lines into context and hope the
model follows them. `tastemcp` rebuilds that corpus as a Rust MCP server where the taste is
**executable**:

| Layer | What it does | MCP surface |
| --- | --- | --- |
| **Rule engine** | Deterministic static analysis of animation/UI code: `ease-in` on entrances, `scale(0)`, animated layout properties, invented cubic-béziers, duration over budget, keyboard-triggered motion, missing `prefers-reduced-motion`, mobile-native traps… Structured findings with rule id, line, reason, fix. | `audit_animations`, `audit_report` |
| **Token service** | The canonical easing / duration / spring / scale values with per-element budgets. Query them (`get_tokens`) or generate the code layer (`emit_tokens`: CSS, Tailwind, motion.dev, Reanimated, SwiftUI). Never invent a `cubic-bezier` again. | `get_tokens`, `emit_tokens` |
| **Knowledge layer** | The full skill corpus (21 skills + ~6k lines of recipes, standards and catalogs), embedded and served just-in-time: slice by section, search across docs, route by intent. Agent-hostile ceremony stripped at serve time. | `route`, `list_skills`, `get_skill`, `search_skills`, `skill://` resources |
| **Workflow cards** | Each skill as a repeatable procedure anchored on the tools above — including a final `audit_animations` gate before anything ships. | prompts: `animate`, `review-animations`, `improve-animations`, … |

The review standards are no longer a PDF-equivalent an agent might skim. They are a test suite
your code fails.

## Install — zero dependencies

No Rust, no Node, no Python, no brew. One static binary (macOS arm64/x86_64,
Linux musl static, Windows) — the only shared libraries it needs are the
system's own:

```sh
curl -fsSL https://raw.githubusercontent.com/PixelAIWizard22/tastemcp/main/install.sh | sh
# npx alternative for the Node crowd (installs the same binary):
#   npx tastemcp --help
```

And registration is one command — it writes your client's config (with a backup):

```sh
tastemcp mcp-install opencode     # or: claude | cursor | zed | json (snippet)
```

Contributors can still `cargo install --path .`. ffmpeg stays optional (films
fall back to a pure-Rust GIF), and `tastemcp film` bundles its own OFL font, so
it renders even on a container with no fonts installed.

## What a session looks like

> **you:** make the sidebar collapse feel snappy
>
> **agent:** `route("sidebar collapse transition")` → *animate, choreograph, animation-performance*
> → `get_skill("animate", section: "Easing and duration")` → `get_tokens(element: "drawer")` →
> writes the transition with `--ease-drawer` at 240ms → `audit_animations(code)` →
> **clean — no rule violations found**

Versus the prose-only loop: 300 lines loaded, an invented `cubic-bezier(0.4, 0, 0.2, 1)`, a
`width` transition, and nobody notices.

## Gate your CI (one line)

```yaml
- uses: PixelAIWizard22/tastemcp@main
  with: { paths: src }        # fails the check on error-level findings
```

or raw: `tastemcp audit --fail-on error src/` (exit 1 crosses the threshold;
`--fail-on warn|off` to tune). Deterministic — same input, same verdict, no
model in the loop.

## `tastemcp film` — code-made films

A film engine in the same binary, inspired by lemo-opuscar's approach and
rebuilt clean-room (zero CC BY-NC content — see ATTRIBUTION.md). It wins on
ergonomics where the reference hurts:

| | lemo-opuscar | `tastemcp film` |
| --- | --- | ---|
| Styles | 99 hand-written prompt essays | **data**: palette × texture × motion grammar, composable (`base = "volt"` + overrides) |
| Project | a folder per film | **one `film.toml`** |
| Install | plugin + `~/lemo-opuscar` download + Python/Node deps | **the one binary you already have** |
| Output | agent writes a whole render pipeline | frames in pure Rust → H.264 via ffmpeg, **animated-GIF fallback when ffmpeg is absent** |

```sh
tastemcp film init          # scaffold film.toml
tastemcp film styles        # volt · graphite · ivory · blueprint · riso · bauhaus · terminal · ember
tastemcp film render        # → film.mp4 (or film.gif + frames)
```

```toml
[film]
style = "ivory"          # any builtin, or a .toml that composes one
[[shot]]
kind = "title"           # title | kinetic | outro
text = "Your title"
subtitle = "a small line beneath"
```

The motion dogfoods the token service: enter curves come from `get_tokens`
(canonical béziers, solved per frame in Rust) and exits run the reconciled
`exit_ratio`. Shot grammar: title (staggered letter rise + drawn rule), kinetic
(word-wave), outro. A working demo: `demo/film.toml` → `demo/tastemcp-promo.gif`.

## The tools

- **`audit_animations(code, path?, strict?)`** — the rule engine. Deterministic findings,
  each with severity, line, excerpt, reason and fix: **95 rules** — `TM001–TM072` (core
  corpus: easing, physicality, choreography, mobile-web, layout-shift, worst-case data,
  RN/Expo, SwiftUI) and `GS001–GS023` (GSAP lifecycle: orphan tweens, unregistered plugins,
  shipped dev tooling, eased scrubs, per-item triggers, dangling listeners,
  per-frame allocations, stacked froms… — upstream rules that map onto core
  rules aren't duplicated: layout-property→TM018, paint-property→TM019,
  ungated-hover→TM027, state-per-event→TM023). Sanctioned exceptions are encoded:
  `clip-path` ("the sanctioned fourth"), accordion `height`, modals exempt from the
  trigger-origin rule, Sonner's 400ms `ease` toast, hold-to-confirm's 2s `linear` fill.
  Deliberate violations waive with `<RULE>-ok — reason` on the line or 8 lines above.
  (`audit_report` returns the same as machine-readable JSON.)
- **`get_tokens(category?, element?, name?)`** — canonical values and per-element budgets
  ("how fast may a toast be?").
- **`emit_tokens(format, names?)`** — `css` · `tailwind` · `motion` · `react-native` · `swiftui`.
- **`route(intent)` / `list_skills` / `get_skill(name, section?, doc?)` / `search_skills(query)`**
  — just-in-time knowledge. `get_skill("animate", "Easing and duration")` returns the easing
  table, not the whole skill. Five **packs** extend the corpus — `gsap`, `gate` (tool decision
  gate), `svg-lottie`, `design` (anti-slop), `agent-craft` — clean-room distillations of vetted
  third-party corpora (see ATTRIBUTION.md).
- **`scan_content(content)`** — the infection scanner, also at `tastemcp scan <path>`: prompt
  injection, role escapes, concealment, compliance/emotional pressure, exfiltration recipes,
  hidden-comment directives, zero-width steganography, opaque payloads. Every third-party
  corpus passes it before merging; the embedded corpus is held clean by CI.

Prompts mirror the skill names (`animate`, `animate-expo`, `review-animations`,
`improve-animations`, `find-animation-opportunities`, `remove-animations`, `choreograph`,
`gestures`, `mobile-native`, `fix-layout-shift`, `break-ui`, `prototype`, `learn-taste`,
`pick-ui-library`, `animation-performance`, `animation-vocabulary`, `apple-design`,
`emil-design-eng`, `ask-emil`, `ask-sonner`, `write-swift`) and each comes back as a workflow
card ending in the audit gate. Resources (`skill://<name>`, `rules://catalog`) expose the raw
corpus for clients that prefer reading.

## Why an MCP and not just skills?

1. **Determinism.** "Never `ease-in` on UI" becomes a finding with a line number, every time,
   for every agent, on every CI run — not a suggestion a model may forget mid-context.
2. **One source of truth for values.** Tokens are queried and generated, so a codebase stops
   accumulating orphaned `cubic-bezier(0.33, 1, 0.68, 1)` variants.
3. **Context cost.** A slice of one table beats a full skill dump; the corpus loads where it
   matters and stays out of where it doesn't.
4. **Composability.** Any MCP client — Claude Code, OpenCode, Cursor, CI bots — gets the same
   taste. It can gate a PR.

## Roadmap

- [x] v0.1 — rule engine, token service, knowledge layer, 21 workflow prompts
- [x] Per-project token overrides (tastemcp.toml — extend, don't fork, whitelisted in lint)
- [ ] `fix-layout-shift` runtime harness (drive a real browser at 2 widths, record CLS)
- [ ] `break-ui` worst-case fixture generator
- [ ] Rule packs per stack (React, Vue, Svelte, SwiftUI, Expo) and editor diagnostics (LSP)
- [ ] Publish: crates.io, MCP directory, `npx` wrapper

## Provenance

Built on [Emil Kowalski's skills](https://github.com/emilkowalski/skills) (MIT,
© Emil Kowalski) — the corpus is embedded verbatim in [`knowledge/`](knowledge/), served with
improvements at runtime. See [ATTRIBUTION.md](ATTRIBUTION.md). The rule engine, token service
and MCP server are original work, MIT as well.

Every rule id and token value carries its corpus source (`animate/SKILL.md §Easing and duration`,
`review-animations/STANDARDS.md:41–47`, …), so the taste is auditable — you can always ask
*why* a finding exists.

## Development

```sh
cargo test                       # 27 unit tests: token values, rule behavior, corpus integrity
python3 tests/mcp_smoke.py       # end-to-end MCP protocol smoke test (stdio)
```

## License

MIT
