# Attribution

`tastemcp` distills five third-party skill corpora. Every rule id, token value
and knowledge pack carries its source. Please keep this file when publishing.

## 1. Core corpus (embedded verbatim, served with runtime improvements)

**Emil Kowalski's skills for designers and engineers** —
<https://github.com/emilkowalski/skills> — Copyright (c) Emil Kowalski, **MIT**.
Unmodified copies live in [`knowledge/skills/`](knowledge/) (normalized only by
stripping invisible formatting characters); upstream license text at
[`knowledge/LICENSE-UPSTREAM`](knowledge/LICENSE-UPSTREAM).

## 2. Packs (clean-room distillations — rewritten in our structure, values verbatim)

| Pack | Source | License |
| --- | --- | --- |
| `packs/gsap.md` | [mehShekari/gsap-motion](https://github.com/mehShekari/gsap-motion) | MIT |
| `packs/gate.md` | [propiter/motion-craft](https://github.com/propiter/motion-craft) | Apache-2.0, © propiter |
| `packs/svg-lottie.md` | [iart-ai/web-animation-skills](https://github.com/iart-ai/web-animation-skills) | MIT |
| `packs/design.md` | [MengTo/Skills](https://github.com/MengTo/Skills) + [VoltAgent/awesome-claude-design](https://github.com/VoltAgent/awesome-claude-design) | MIT (both) |
| `packs/agent-craft.md` | [mattpocock/skills](https://github.com/mattpocock/skills) (the `pr` skill itself credits Dex Horthy / Humanlayer's `show-me`) | MIT |

Apache-2.0 requires keeping notices: the `gate` pack is a rewritten
distillation of propiter's motion-craft concepts and value tables; see their
repository for the original and its license text.

**Inspiration only (no content reused):** [lemomo-ai/lemo-opuscar](https://github.com/lemomo-ai/lemo-opuscar)
— its style prompts and guides are CC BY-NC 4.0 and are NOT embedded here; the
film engine is a from-scratch design inspired by the approach.

## 3. Provenance in the rule engine

- `TM001–TM072` — semantics from the Emil Kowalski corpus (`source` field per rule).
- `GS001–GS023` — lifecycle rule semantics from gsap-motion's audit (MIT);
  upstream rules already covered by core rules are mapped, not duplicated
  (layout-property→TM018, paint-property→TM019, ungated-hover→TM027,
  state-per-event→TM023).
  Upstream measured per-rule precision on a 14-project public corpus and drops
  error rules below 95% precision to warn; we preserve that discipline and
  carry the waivers mechanic (`<RULE>-ok — reason`) across all rule sets.
- `SAFE001–SAFE009` (the infection scanner) — original work in this repository.

## 4. Original work

The rule engine implementation, token service, knowledge layer, infection
scanner and MCP server are original work, released under MIT (see `LICENSE`).

## Ingest discipline (how third-party content enters this repo)

1. `tastemcp scan <path>` over the source — anything error-level blocks the merge.
2. Clean-room distillation: concepts and values rewritten in our structure.
3. The merged text must pass `embedded_corpus_is_clean` (CI test).
4. Source + license recorded above and in each pack's header.
