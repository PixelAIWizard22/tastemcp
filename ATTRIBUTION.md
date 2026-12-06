# Attribution

`tastemcp` embeds and builds on **Emil Kowalski's skills for designers and
engineers** — <https://github.com/emilkowalski/skills> — Copyright (c) Emil
Kowalski, released under the **MIT License**. The unmodified corpus lives in
[`knowledge/`](knowledge/) and the full upstream license text is preserved at
[`knowledge/LICENSE-UPSTREAM`](knowledge/LICENSE-UPSTREAM).

What tastemcp adds on top:

- a **Rust rule engine** (`audit_animations`) that turns the corpus's review
  standards into deterministic static-analysis findings;
- a **canonical animation token service** (`get_tokens`, `emit_tokens`) so
  easing/duration/spring values are queried and generated instead of recalled;
- a **just-in-time knowledge layer** (slicing by heading, intent routing,
  agent-hostile ceremony stripped) and an MCP surface (tools, prompts,
  resources) so any MCP client can use the corpus.

All reproduced prose in `knowledge/` remains (c) Emil Kowalski under MIT. The
rule engine, token service and MCP server are original work in this repository,
also released under MIT. Please keep this attribution file when publishing.
