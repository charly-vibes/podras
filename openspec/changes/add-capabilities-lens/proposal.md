# Change: Add the capabilities lens — capability definitions and status

## Why

The brief answers *what is happening now*; the roadmap answers *why*. Nothing
joins the *what-exists* axis into one typed read: which capabilities this repo
defines, which have changes in flight, what lifecycle each carries, and how
old each spec is. Capability definitions live in `openspec/specs/<capability>/spec.md`
and openspec owns them — podras must not duplicate them. `openspec list --specs`
enumerates definitions, nothing joins them with the active change deltas, and
the brief envelope carries only one aggregate openspec source row. ddl answers
this fleet-wide; per-repo it is a gap.

Evidence base (2026-12-02, see Impact):

- **The gap is "partially real"** — unanimous verdict of a 10-provider
  answerability review. `openspec list --specs` + git answer existence,
  change linkage, and rough age in two commands; what nothing provides is
  the **staleness-honest join** (curated lifecycle + in-flight linkage +
  per-spec age + typed envelope). This lens claims the join, never
  enumeration — ADR tools own status vocabulary, Backstage's catalog is the
  org-scale prior art.
- **Demand signal (hypothesis-grade, single operator):** capability-shaped
  asks ("do we have X?") run at 2.6% multi-label prevalence across 10,750
  project-scoped human prompts; ≈51–56% target repo-internal state.
- **No structured lifecycle data exists in the wild:** a 20-public-repo
  sweep (213 of 676 specs sampled) found only informal prose markers
  (21.6% of sampled specs; structured REMOVED deltas: zero everywhere). The
  curated lifecycle file is therefore optional by design: absent ⇒
  `lifecycle_status = null`, never manufactured, and the join + typed
  envelope carry the value.
- The rule that bites (design decision 20 — computed horizons rejected
  because "it infers commitment from observable work") splits the answer in
  two: *activity* is derivable, *lifecycle* (`experimental|stable|deprecated`)
  is a human judgment and must be a curated decision record, never inferred.

## What Changes

- **`podras capabilities [--json] [--as-of <date>] [--write] [--schema]`** — a
  third read-only lens, sibling of `brief` and `roadmap`: an inventory of
  capabilities derived from the openspec tree (`specs/*/` directory names as
  ids, `### Requirement:` header counts, active `changes/*/specs/<capability>/`
  deltas as in-flight change ids), joined with an optional curated lifecycle
  layer. The brief envelope stays capability-free: the lens emits its own
  typed envelope with `schema_version = "capabilities.v1"`.
- **`.podras/capabilities.toml`** — a new optional git-committed decision
  record, sibling of `curation.toml` and `roadmap.toml`, holding `[[capabilities]]`
  entries: `id` (must resolve to an `openspec/specs/` directory), `status`
  (closed enum `experimental|stable|deprecated`), optional `owner`, `since`,
  `superseded_by`, plus top-level optional `last_reviewed`. Humans are its only
  writers; agents never edit it. Verbs are deferred (roadmap stage-⑦ analog).
  An absent file is legal — the lens still renders the derived inventory with
  `lifecycle_status = null` everywhere; a malformed or unreadable file is a
  hard domain error (`capabilities_parse_error` / `capabilities_invalid`) in
  `podras capabilities` only.
- **Advisory warnings, exit 0, lens-local** — `deprecated_capability_touched`,
  `orphan_delta` (active delta with no spec directory), `unknown_curated_id`,
  `capabilities_review_overdue`. Sorted by code then subject; never in
  `health.signals`; no mutation of anything.
- **Bounded, deterministic envelope** — entries sorted by id, bound 25, declared
  truncation, `--as-of` byte-identical semantics; `--write` emits committed
  `CAPABILITIES.md` (lens only) + `CAPABILITIES.json` (capabilities envelope)
  with generated-artifact semantics and drift-gate coverage.
- **`podras init`** gains one capabilities AGENTS.md line; README command table
  and `docs/src/cli.md` gain the lens row.

## Impact

- Affected specs: new capability `capabilities-v1` — the delta under
  `specs/capabilities-v1/spec.md`. `brief-v1` and `roadmap-v1` are untouched:
  lens separation is itself a requirement.
- Affected code: new `src/capabilities/` (inventory, file, warnings, render),
  `src/commands.rs` wiring, `src/write.rs` committed-render support, drift
  guard coverage, `podras init` managed block, schema emission.
- Explicitly out of scope: verbs (`stabilize|deprecate`), lifecycle inference
  from git activity, fleet aggregation (ddl ingests `podras capabilities
  --json` instead), spec-vs-test correspondence (espectacular's `ah check`).

Evidence lineage for this proposal:

- Demand + method: `~/cotorreo/distilled/project-orientation-questions/findings.md`
  (v2) and `raw/project-orientation-questions/classifier.py` (single-operator
  corpus; hypothesis-grade).
- Answerability verdict + falsification protocol:
  `~/cotorreo/synthesized/project-orientation-questions/synthesis.md`
  (10-provider run, 2026-12-02).
- Wild-lifecycle sweep: kill experiment 1 in the same synthesis
  (20 repos; 213 of 676 specs sampled; verdict "shrink, not abandon" — this
  proposal is the shrunk form: join + typed envelope, no enumeration claim,
  curated lifecycle optional-null).
