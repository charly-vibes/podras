## Context

podras v0.3.1 ships two lenses (brief now-lens, roadmap why-lens) over
git-committed evidence plus human curation. Capability definitions already
live in `openspec/specs/`, owned by the openspec CLI; the podras openspec
reader (`src/readers/specs.rs`) already walks both subtrees cheaply (directory
names, newest mtimes, H1 titles, 14-day stale horizon). A third lens needs no
new evidence source — only a join the openspec CLI does not perform and an
optional curated lifecycle layer openspec does not model at all.

Direction decided 2026-12-02 with the maintainer: hybrid model (derived
activity + curated lifecycle), standalone lens command, brief envelope stays
capability-free — a deliberate deviation from the roadmap lens's
additive-envelope precedent (decision 24).

## Goals / Non-Goals

- Goals:
  - One typed read (`podras capabilities --json`) answers: which capabilities
    exist, which have changes in flight, which are deprecated, spec ages.
  - Lifecycle status exists only as a human decision record, never inferred.
  - Roadmap-lens discipline: read-only, bounded, deterministic, advisory
    warnings with exit 0, `--as-of` pinning.
- Non-Goals:
  - No lifecycle verbs in this change (stage-⑦ analog, deferred).
  - No fleet view — ddl ingests the per-repo envelope.
  - No spec-vs-test correspondence checking — espectacular's `ah check`.
  - No brief/roadmap narrative edits — both stay frozen (decision 16
    precedent).
  - No git-activity inference ("touched recently" is activity in the changes
    store, not a lifecycle signal).

## Decisions

- **Decision 27 — third lens, envelope-independent.** `podras capabilities`
  emits its own envelope, `schema_version = "capabilities.v1"`; `brief --json`
  and `roadmap` gain no capability object. Deviation from decision 24's
  additive-object pattern, accepted because the capability inventory is not a
  now- or why-fact and would grow the cold-return envelope every cold reader
  must parse. Alternatives: additive `capabilities{}` in the brief envelope
  (rejected — couples three lenses to one schema bump); brief-only render
  (rejected — violates lens separation).
- **Decision 28 — definitions linked, never duplicated.** Capability ids are
  `openspec/specs/<id>/` directory names; requirement counts come from
  `### Requirement:` headers; in-flight change ids come from active (non-
  `archive/`) `changes/<change>/specs/<capability>/` directories. Cheap,
  dependency-free, same discipline as the specs reader. The curated file stores
  no requirements, only judgments.
- **Decision 29 — two status axes, never conflated.** `activity` is derived:
  `in-flight` when the in-flight delta list is non-empty, else `quiescent` —
  the vocabulary is activity, never `stable`/`active`/`deprecated`.
  `lifecycle_status` is curated or null; the lens SHALL NOT default it. This
  is decision 20's rule (horizon stored, not computed) applied to capabilities.
- **Decision 30 — optional curated file, absent is legal.**
  `.podras/capabilities.toml` annotates; its absence renders a present lens
  with `lifecycle_status = null` everywhere. Deviation from the roadmap
  precedent (`roadmap_missing` hard error from the lens command): the roadmap
  lens's subject *is* its state file, while the capabilities lens's primary
  evidence is the openspec tree. Malformed/unreadable curated file is a hard
  domain error (`capabilities_parse_error` for unknown keys or TOML syntax,
  one aggregated `capabilities_invalid` for semantic violations) in
  `podras capabilities` only — no other command reads it, so no other command
  can fail on it.
- **Decision 31 — warnings advisory, lens-local, never a verdict.** New
  `CapabilitiesWarningKind` (serde `snake_case`), carried in `warnings[]`,
  never `health.signals` — the capabilities envelope has no verdict field at
  all. Codes: `deprecated_capability_touched` (curated `deprecated` +
  non-empty in-flight), `orphan_delta` (active delta targeting a capability
  with no `openspec/specs/<id>/` directory — legal for proposed-new
  capabilities, still worth naming), `unknown_curated_id` (curated id with no
  spec directory — typo or rename), `capabilities_review_overdue`
  (`last_reviewed` absent ⇒ `unknown`, passed ⇒ `stale`, fired either way,
  detail names which). All advisory, exit 0, nothing mutated
  (`reads-never-mutate` invariant holds).
- **Decision 32 — bounded, deterministic.** Entries sorted by `id`, bound 25,
  `truncation` declared as the shared `model::Truncation` (`applied` plus
  `omitted_counts` keyed by section — one envelope convention with
  brief/roadmap, here keyed `capabilities`), and per-entry in-flight omission
  declared by `in_flight_total` carrying the full pre-bound count; warnings
  computed over retained entries and never naming a dropped one; identical inputs under
  `--as-of` are byte-identical apart from `generated_at`
  (`brief-is-deterministic` invariant holds). An openspec-root-absent repo
  renders an empty inventory (`capabilities: []`) with the evidence row
  reporting missing — required so fleet-sweep repos without openspec pass.
- **Decision 33 — agent surface.** `podras capabilities [--json]
  [--as-of <date>] [--write] [--schema]`; `--write` emits committed
  `CAPABILITIES.md` (lens only) + `CAPABILITIES.json` (capabilities envelope)
  with generated-never-authored semantics; the committed-render drift gate
  covers both when present. `podras init` adds one AGENTS.md line:
  "`.podras/capabilities.toml` is a human decision record; agents read the
  lens, never edit it." Verbs (`stabilize|deprecate`) are the stage-⑦ analog,
  deferred to a future change.

## Risks / Trade-offs

- **Third command, third schema** → agents must run another read for the
  inventory. Mitigation: the envelope reuses the established envelope
  scaffolding (`ok`, `envelope_version`, `as_of`, `generated_at`), so parsing
  cost is marginal; the schema ships via `podras capabilities --schema` from
  day one.
- **Curated lifecycle rots** (the exact failure hand docs die of) →
  `capabilities_review_overdue` plus per-entry `since` make age visible;
  harvest may later propose stale review candidates (future change), mirroring
  roadmap decision 21.
- **`orphan_delta` noise** in repos that draft deltas before creating the spec
  directory → the warning is informational by design; it names the change and
  the target id so the human can decide (admit the new capability by creating
  the spec directory, or fix the delta path).
- **Drift-gate scope growth** → CAPABILITIES renders join the existing gate
  mechanism only when the files are committed; repos that never run `--write`
  are unaffected.

## Migration Plan

Purely additive; no migration. `podras init` on existing repos refreshes the
managed block with the one new line (idempotent, byte-identical on second
run). Repos without `.podras/capabilities.toml` get a present lens with null
lifecycle; no envelope or brief change at all.

## Open Questions

- Should harvest later propose `capabilities_review` candidates when
  `last_reviewed` passes (roadmap decision-21 pattern)? Deferred; not in this
  change.
- Should `superseded_by` be validated against the specs tree? Rendered as-is
  for v1; validation is cheap to add if it causes confusion.
- Corpus investigation (2026-12-02, v2: 10,750 project-scoped human prompts
  across pi/codex/omp histories, single operator, human-typed only) shows a
  recurring "do we have X?" question family (282 multi-label hits, 2.6%
  prevalence; 65% phrased as imperatives). Target split (keyword-seeded +
  macro buckets, approximate ±5pp): ≈51–56% repo-internal state (features,
  specs, config, docs — the lens's subject), ≈26% work-state (brief/tracker
  domain), ≈19% outside-the-repo (world choices, personal-data projects).
  v1 answers only openspec-declared capabilities and warns on unresolvable
  curated ids; the declarable-vs-docs-only split inside the repo-internal
  share is unmeasured (dossier open question). Should curated entries later
  be allowed to declare non-openspec capabilities (a fourth lifecycle
  subject), or does that scope creep past what podras can verify? Deferred;
  needs a design decision before any verb change. See
  ~/cotorreo/distilled/project-orientation-questions/findings.md (v2) —
  single-operator corpus; hypothesis-grade, not user research.
- Answerability baseline (external, 2026-12-02 multi-provider run, 10/16
  providers — ~/cotorreo/synthesized/project-orientation-questions/synthesis.md):
  unanimous "partially real". `openspec list --specs` + git answer
  existence, change linkage, rough age in two commands; nothing provides the
  staleness-honest join (curated lifecycle + in-flight linkage + per-spec
  age + typed envelope). The lens claims the join, never enumeration;
  ADR tools own status vocabulary; Backstage's catalog is the org-scale
  prior art. Convergent falsification thresholds (beating openspec+git+ADR
  by ≥25–30% time or accuracy; no confident-wrong regressions on decoys)
  and three cheapest-kill experiments are in the synthesis; experiment 1
  (public-repo lifecycle sweep) gates the fleet-sweep baseline update.
- Kill experiment 1 EXECUTED (2026-12-02, synthesis.md): 20 public openspec
  repos, 213 of 676 specs sampled — informal lifecycle markers on 21.6% of
  sampled specs (prose only; structured REMOVED deltas 0), age spread common
  (13/20 repos).
  Verdict: **shrink, not abandon** — two commands derive id/in-flight/age,
  so the lens ships as v1 designed (curated lifecycle optional-null, join +
  typed envelope + staleness honesty as the claim; no wild-lifecycle
  inference). Experiments 2–3 (5-dev pilot, 2-week dogfood) remain open.
- Fleet-sweep baseline update (18/18 → including the lens) lands with
  implementation, not with this proposal.
