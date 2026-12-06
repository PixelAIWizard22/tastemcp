# Agent Craft

> Distilled from `mattpocock/skills` (MIT), rewritten. Values verbatim.
> Domain: how an agent should decompose, verify, debug, and write for other agents.

## Deep modules (the vocabulary that pays for itself)

Module = anything with an interface and implementation. Interface = *everything a caller must know*: signature, invariants, ordering constraints, error modes, config, performance. **Depth** = behavior per unit of interface learned.

- **The deletion test**: delete the module — complexity vanishes → pass-through; complexity reappears across N callers → earning its keep.
- **The interface is the test surface.** Wanting to test past the interface means the module is the wrong shape. "If a test has to change when the implementation changes, it is testing past the interface."
- **One adapter is a hypothetical seam. Two adapters are a real one.** Do not add a seam unless something actually varies.
- Accept dependencies, do not create them (`processOrder(order, paymentGateway)`). Return results, do not mutate.
- Dependency categories decide treatment: in-process → merge · local-substitutable → deepen, test with the stand-in · remote-but-owned → ports & adapters · true external (Stripe…) → injected port + mock adapter. **Replace tests, do not layer them** when a shallow module becomes deep.

## Work decomposition

- **Tracer bullets**: every ticket is a narrow but COMPLETE vertical slice (schema → API → UI → tests), demoable alone, sized for one fresh context. Prefactor first: "make the change easy, then make the easy change."
- **Wide refactor** = expand–contract: new form beside old → migrate call sites in blast-radius-sized batches, CI green each → delete old form.
- Tickets form a task graph with blocking edges; work the **frontier** (all blockers closed). Every subagent starts with a fresh context window and receives **context pointers** (paths, URLs), never duplicated content.

## Requirements: grilling

Map decisions as a design tree; ask in **rounds**; the **frontier** = questions whose prerequisites are settled. Ask the whole frontier at once, numbered, each with a recommended answer worded so "yes" accepts it. Never ask a human for facts you can look up — look them up; only decisions belong to humans. Done when the frontier is empty. **Do not act until understanding is confirmed.**

Specs: problem, solution, a long numbered list of user stories, implementation decisions (contracts and types — **no file paths or line numbers**), testing decisions, out of scope. Sketch seams at the highest level possible; the ideal number of new seams is one.

ADRs only when all three hold: hard to reverse · surprising without context · a real trade-off. 1–3 sentences. When a decision changes: new ADR, old approach listed as considered, delete the old file ("Git keeps it").

Glossary: pick one term per concept (`_Avoid_:` the synonyms), 1–2 sentences of what it **is**, not what it does; no general programming words.

## TDD discipline

Red before green. One seam, one test, one minimal implementation per cycle. **Refactoring is not in the loop** — it belongs to review. Test only at pre-agreed seams (write them down; one line each on what they catch and miss).

The two forbidden test shapes: **implementation-coupled tests** (mocking own collaborators, call-count assertions) and **tautological tests** (expected value recomputed the same way as the code — expectations must come from an independent source: a literal, a worked example, the spec). Mock only system boundaries: external APIs, time/randomness, sometimes DB/FS. Prefer per-operation interfaces over one generic fetcher.

## Debugging gates

**No red-capable command, no hypothesis work.** Phase 1 is building one tight, deterministic, fast reproduction. Loop construction ranked: failing test → CLI snapshot diff → headless browser → trace replay → throwaway harness → fuzz → `git bisect run` → differential old-vs-new.

Then: minimise until every remaining element is load-bearing · 3–5 ranked **falsifiable** hypotheses ("If X causes it, then changing Y does Z") shown before testing · instrument one variable at a time (debugger > targeted logs > never log-everything; tag logs `[DEBUG-xxxx]` so cleanup is one grep) · a flaky 50% repro is debuggable, 1% is not — raise the rate first · the winning hypothesis goes in the commit message.

**Prove the rules bite** (the completion bar for any config or gate): run it → pass · add a known violation → it FAILS with the named rule · revert → pass. "A config that does not fail on a violation is worthless."

## Review & PRs

Two axes kept separate — Standards (repo docs + refactoring smells) and Spec (fidelity to the request) — reported side by side, never merged or re-ranked. Spec review needs evidence: before → after output, screenshots S-tier.

PR body: `Summary` (smallest visual: pseudocode, call tree, file tree), `Evidence` (before→after), `Merge Danger` (Door: one-way/two-way; Blast Radius: one word).

Fowler smell baseline worth naming: mysterious name · duplicated code · feature envy · data clumps ("a type wanting to be born") · primitive obsession · repeated switches · shotgun surgery · divergent change · speculative generality (delete it) · message chains · middle man · refused bequest.

## Writing for agents

- **Context pointer** = target + the branches that trigger reaching it. A must-have target behind a weakly-worded pointer is a variance bug. Front-load the leading word; one trigger per branch.
- Two budgets: **context load** (tokens always loaded) and **cognitive load** (a human remembering what exists). Progressive disclosure test: inline what every branch needs; push behind a pointer what only some branches reach. Failure mode: sprawl.
- **Completion criteria** need both clarity (done vs not-done — vague bounds cause premature completion) and demand (forces the legwork: "every modified model accounted for").
- Repeated compact tokens (*tight*, *red*, *frontier*, *tracer bullet*) beat re-explained sentences; coined words cost definitions.
- **Negation is a failure mode**: "steering by prohibition drags the forbidden behavior into context." Prompt the positive target; use prohibitions only as hard guardrails beside it.
- Prune docs against the environment: `package.json`, config and `--help` are sources of truth, and a doc restating them is a cache — keep only what lookups cannot reveal (unwritten conventions, reasons, gotchas). Hunt no-ops ("be thorough" → "relentless"). Default fate is sediment.
- Phase-boundary decisions at context limits, in order: continue if the next phase needs this one or the ~150k smart zone has room · clear if the context is irrelevant · handoff if something must travel · subagent if the task is doable AFK · compact with an explicit instruction.

## Good citizenship

AI-generated triage comments open with a disclaimer. Redact secrets (`<REDACTED>`) in any handoff or log. Never write into a repo you do not own without explicit confirmation. Date every durable claim; supersede, do not edit.
