# pi (pi-mono) context ingestion and PODRAS reach path

- **Ticket**: bd podras-cgn ("does the pi harness ingest AGENTS.md or any repo document?")
- **Date**: 2026-12-14
- **Status**: answered. Mechanism confirmed from pi docs and source at `main` (badlogic/pi-mono,
  npm `@earendil-works/pi-coding-agent`, published docs at pi.dev). Reach verdict given below.
- **Method note**: web research only (docs + source on GitHub), plus local repo reads
  (`AGENTS.md`, `.agents/skills/beads/`, `.wai/` layout, git history of `AGENTS.md`).
  No podras code, tests, openspec, or `.beads/` state was modified.

## Question

(a) What does the pi coding agent actually load into context: AGENTS.md? CLAUDE.md? skills?
extensions? project docs? (b) What is the recommended reach path for PODRAS's always-on
`PODRAS:START/END` block — pi skill, pi extension, or init-emitted pointer — or is it
not reachable?

## Findings (a): pi's context-ingestion mechanism

**Yes — pi ingests repo documents, specifically AGENTS.md/CLAUDE.md, fully and automatically.**

1. **Context files (the core mechanism).** At startup pi loads one context file per
   directory, first existing candidate wins:
   `AGENTS.override.md` > `AGENTS.md` > `AGENTS.MD` > `CLAUDE.md` > `CLAUDE.MD`
   (candidates array, `loadContextFileFromDir`, resource-loader.ts). Discovery walks
   **cwd + every ancestor directory**, plus the agent directory (`~/.pi/agent/`) as a
   global file; dedup by real path; a nested linked worktree's own copy shadows the main
   repo's file. Source: `loadProjectContextFiles` in
   [src/core/resource-loader.ts](https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/src/core/resource-loader.ts);
   user-facing docs: [docs/configuration.md §Context files](https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/docs/configuration.md).

2. **Where the content lands.** Loaded context files are injected **verbatim into the
   system prompt**, each wrapped as `<project_instructions path="...">` inside the
   `project_context` section (`renderProjectContext` in
   [src/core/system-prompt.ts](https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/src/core/system-prompt.ts)).
   Context-file discovery **does not require project trust**
   ([configuration.md](https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/docs/configuration.md)).
   The startup header lists what was loaded (e.g. `[Context] AGENTS.md`) — see
   [issue #3539](https://github.com/badlogic/pi-mono/issues/3539).

3. **SYSTEM.md / APPEND_SYSTEM.md.** Separate from context files:
   `<agent-dir>/SYSTEM.md` replaces the whole default system prompt and
   `APPEND_SYSTEM.md` appends to it (`addendum` section); project-level `.pi/SYSTEM.md`
   / `.pi/APPEND_SYSTEM.md` exist too — the trusted project file **replaces** (not
   combines with) the agent-dir file. Project `.pi/` loads only after project trust.
   Source: [configuration.md](https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/docs/configuration.md).

4. **Skills: indexed, not ingested.** Pi scans skill locations and puts only each skill's
   **name, description, and path** into the system prompt's `skills` section
   (`formatSkillsForPrompt`); the full `SKILL.md` body loads on demand (progressive
   disclosure, or forced via `/skill:name`). Locations: `~/.pi/agent/skills/`,
   `.pi/skills/`, plus Agent Skills locations `~/.agents/skills/` and `.agents/skills/`
   (project tree, discovery from cwd through ancestors, stopping at the repo root).
   Source: [docs/skills.md](https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/docs/skills.md).
   Concretely, this repo's `.agents/skills/beads/` is advertised to pi at startup; its
   body is *not* always-on.

5. **Extensions: code hook, not doc ingestion.** Extensions are TypeScript modules
   auto-discovered from `~/.pi/agent/extensions/` and (post-trust) `.pi/extensions/`.
   They can modify the system prompt via the `before_agent_start` event
   (`event.systemPrompt`, mutable `event.systemPromptOptions` incl. `sections`,
   `appendSystemPrompt`, `forceSystemPrompt`), inject context, and register
   tools/commands.
   Source: [docs/extensions.md](https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/docs/extensions.md).

6. **Other repo docs: not ingested.** README.md, docs/, BRIEF.md etc. are **not**
   auto-loaded. The only doc references in the system prompt are paths to pi's *own*
   README/docs/examples (`getReadmePath`/`getDocsPath`/`getExamplesPath`, `docs`
   section of system-prompt.ts), "read only when the user asks about the harness".

## Findings (b): reach path for PODRAS's always-on block

**Verdict: REACHABLE — already reached. Recommended path: the repo-root `AGENTS.md`
managed block that `podras init` already emits. No new pi artifact is needed.**

Reasoning:
- The block is present and current: `AGENTS.md` at the podras repo root carries the
  `<!-- PODRAS:START --> … <!-- PODRAS:END -->` block with provenance
  `generator=podras version=0.13.2`; in the tree since the 2026-11-18 dogfood commit
  (0043135, "chore: dogfood podras — managed block").
- pi ingests exactly this file into the system prompt for **any** session started in the
  repo or below it, with no project trust and no user configuration — the strongest
  possible reach for an instructions block (finding a.1/a.2).
- A **pi skill is the wrong tool** for always-on content: at startup only
  name/description/path enter the prompt; the body loads only when the model chooses or
  `/skill:` forces it (finding a.4) — not always-on.
- A **pi extension is unnecessary** here (code + trust surface for what a context file
  already does). It is the correct escalation only if PODRAS later needs *active*
  behavior in pi (e.g. a `podras` tool, a gate on tool calls, or prompt patching);
  then a `.pi/extensions/` module using `before_agent_start` is the hook (finding a.5).
- An **init-emitted pointer is redundant**: pi already reads the real file; a pointer
  (e.g. "see BRIEF.md") inside the existing block is fine, but no separate marker file
  is needed.
- Residual knobs, only if scope changes: `~/.pi/agent/AGENTS.md` for machine-global
  reach across all repos; `.pi/APPEND_SYSTEM.md` for a system-prompt addendum that
  survives even an `AGENTS.override.md` (but requires project trust, and replaces the
  agent-dir file rather than combining).

**Tension with the local 0/227 session evidence** (0 podras-mentioning pi sessions
contain PODRAS:START, read AGENTS.md, or touch BRIEF.md/BRIEF.json). Hypotheses, not
conclusions [INFERENCE]:
1. Sessions analyzed ran in working directories outside the podras repo tree — pi's
   discovery is cwd + ancestors only, so off-repo sessions see no context file.
2. Because pi *pre-loads* AGENTS.md into the system prompt, the model never issues a
   `read` on it; if the analysis scanned only user/assistant messages or tool calls,
   ingested-block sessions are invisible to it (system-prompt content lives in the
   session's system message sections per pi's session format).
3. Sessions predating 2026-11-18 predate the block.
Suggests the error-analysis should filter on sessions whose cwd was inside the repo,
post-2026-11-18, and include system-message sections before concluding non-reach.

## Sources

- https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/docs/configuration.md (context files, agent dir, `.pi/`, SYSTEM.md/APPEND_SYSTEM.md, trust rules)
- https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/src/core/resource-loader.ts (`loadContextFileFromDir` candidates, ancestor walk, agent dir, worktree shadowing)
- https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/src/core/system-prompt.ts (`project_context`/`project_instructions`, `skills`, `addendum`, `docs` sections)
- https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/docs/skills.md (progressive disclosure, `.agents/skills/` locations)
- https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/docs/extensions.md (auto-discovery locations, `before_agent_start` system-prompt mutation)
- https://github.com/badlogic/pi-mono/issues/3539 (startup `[Context]` header lists AGENTS.md; APPEND_SYSTEM.md not listed there)
- https://github.com/badlogic/pi-mono/blob/main/packages/coding-agent/docs/usage.md (startup header lists loaded instructions/resources)
- Local: podras `AGENTS.md` provenance comment; `git log -- AGENTS.md` (block since 0043135, 2026-11-18); `.agents/skills/beads/SKILL.md`

## Confidence

- (a) High — mechanism read directly from docs and source at `main`; behavior may drift
  on future pi releases (repo moved under earendil-works org; `@mariozechner/*` names
  now legacy aliases).
- (b) High on the mechanism-level verdict (AGENTS.md is natively ingested, always-on,
  no trust); the 0/227 session count remains unexplained pending the cwd/date/message-
  kind filters above — hypotheses 1–3 are inferences, not findings.
