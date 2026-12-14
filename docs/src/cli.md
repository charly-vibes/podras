# CLI reference

Every subcommand and flag, from `podras --help` (v1.1 + roadmap lens).

```
Per-repository project status brief for humans and AI agents

Usage: podras <COMMAND>
```

Global format flags: with neither `--json` nor `--human`, the lens verbs auto-detect — piped or redirected stdout gets the JSON envelope, a TTY gets the narrative. Pass `--human` for narrative output when piped. In JSON mode, `--write` prints its report to stderr so stdout carries only the envelope.

## `podras brief`

Render the project status brief.

| Flag | Meaning |
|---|---|
| `--json` | Emit the typed JSON envelope |
| `--write` | Write `BRIEF.md` and `BRIEF.json` |
| `--as-of <AS_OF>` | Pin the observation instant (`YYYY-MM-DD`) |
| `--out-dir <OUT_DIR>` | Directory for the render pair; requires `--write` |
| `--check [DATE]` | Verify committed renders against a fresh regeneration instead of rendering |
| `--fresh [SOURCE...]` | Verify source currency instead of rendering; optional sources narrow the judged set |

Exit 0 always; the envelope carries warnings, never failures, for missing best-effort sources. Identical inputs under `--as-of` produce identical output.

### `--check`: the committed-render drift gate

`podras brief --check` regenerates the committed renders into a temporary directory and compares content, never writing the tree. Exit codes: `0` on match, `1` on drift (stderr names the divergent artifact), `2` on usage or dependency errors — including running outside a podras repository. With no committed renders at all the gate exits `0` with a note on stderr. Stdout stays empty on every exit path, so the verb composes directly in hooks and CI:

```
podras brief --check
```

The evaluation date resolves per render: the explicit `[DATE]` argument, then `PODRAS_DRIFT_AS_OF`, then the render's recorded `as_of` (falling back to the date prefix of `generated_at` for renders written before `as_of` was recorded). Volatile fields (wall-clock stamps, git recency) and clone-local provenance (mtimes, absolute paths) are normalized away, so the gate fails on content drift only — committing the renders or cloning the repository is never drift. A committed pair with one file missing is a usage error. When the repository also has a committed `CAPABILITIES.md`/`CAPABILITIES.json` pair, it is gated the same way.

### `--fresh`: the source-currency gate

`podras brief --fresh` judges how recent each selected source's last observation is, using the same declared thresholds as the brief (beads and git 7 days, openspec, whisper, and curation 14) and the same per-source `staleness` results the envelope carries — no separate freshness logic. With no `SOURCE` arguments all five declared sources (`beads`, `git`, `openspec`, `whisper`, `curation`) are judged; naming sources narrows the set, for wiring sites where one source's lag is expected. `--as-of` pins the evaluation date for deterministic re-checks. `--fresh` conflicts with `--write`, `--out-dir`, `--check`, and `--json`, renders nothing, and keeps stdout empty so gates compose in hooks. Everything after `--fresh` parses as a source name — a date-like token is rejected as unknown; pass evaluation dates through `--as-of`.

Exit codes: `0` when every selected source is fresh, `1` when one is stale (stderr names the source, its observed date, the threshold, and the refresh command), `2` on usage errors or when a selected source cannot be evaluated — an undeclared name, or a source with no readable data (`unknown`, not `stale`):

```
podras brief --fresh beads curation
```

`podras brief` itself never enforces this: it stays fault-resistant and exits 0 on degraded sources. The gate is the only place staleness becomes an exit code.


## `podras roadmap`

Render the roadmap lens: identity, bets, and boundaries.

| Flag | Meaning |
|---|---|
| `--json` | Emit the typed JSON envelope |
| `--write` | Write `ROADMAP.md` and `ROADMAP.json` |
| `--as-of <AS_OF>` | Pin the evaluation date (`YYYY-MM-DD`) |
| `--out-dir <OUT_DIR>` | Directory for the render pair; requires `--write` |

Reads `.podras/roadmap.toml`; missing file is a hard error here (unlike `brief`).

## `podras capabilities`

Render the capabilities lens: openspec-derived capability inventory, activity and lifecycle, in-flight changes, and advisory warnings — enums and counts, never prose or verdicts.

| Flag | Meaning |
|---|---|
| `--json` | Emit the typed JSON envelope (`capabilities.v1`) |
| `--schema` | Emit the lens JSON Schema (2020-12 dialect) |
| `--write` | Write `CAPABILITIES.md` and `CAPABILITIES.json` |
| `--as-of <AS_OF>` | Pin the evaluation date (`YYYY-MM-DD`) |
| `--out-dir <OUT_DIR>` | Directory for the render pair; requires `--write` |

The entry list is bounded at 25; the truncation is the shared envelope shape (`truncation.applied` plus `truncation.omitted_counts`, here keyed `capabilities`), and warnings never name a dropped entry. Each entry's `in_flight` list is capped at 10 sorted change ids, with `in_flight_total` carrying the full pre-bound count as the declared omission; the evidence row is the openspec status only. Spec directories whose names are not slugs stay on the derived axis but can never be annotated — the curated grammar is slugs only. Exit-code semantics: advisory warnings exit 0 — a malformed `.podras/capabilities.toml` is the one hard domain error this command raises (`capabilities_parse_error` / `capabilities_invalid`), in every mode including `--schema`, because a broken human decision record cannot be degraded into defaults. `--write` fully regenerates the pair; hand edits are overwritten, never merged.

## `podras harvest`

Surface mismatch candidates without changing any state.

| Flag | Meaning |
|---|---|
| `--json` | Emit the typed JSON envelope |
| `--as-of <AS_OF>` | Pin the evaluation date (`YYYY-MM-DD`) |

Discovery is not commitment: harvest proposes, humans decide. Idempotent and provenance-preserving.

## `podras focus`

Select the curated focus item.

```
Usage: podras focus <ID>    # issue id to focus
```

Select-or-replace: the previous focus is demoted automatically with a notice. Cap is N=1 by construction (`max_focus` configurable); exceeding it is a health warning, never a block.

## `podras park`

Park an item until a resurface trigger.

```
Usage: podras park --reason <REASON> --resurface <RESURFACE> <ID>
```

| Flag/arg | Meaning |
|---|---|
| `<ID>` | Issue id to park |
| `--reason <REASON>` | Why the item is parked |
| `--resurface <RESURFACE>` | `YYYY-MM-DD` date or `event:<name>` trigger |

Both flags are mandatory; parking without a trigger is a graveyard.

## `podras init`

Scaffold curation state and the AGENTS.md managed block. No flags. Idempotent: creates `.podras/curation.toml` and writes the managed block (drift-checkable, provenance footer) telling agents the house rules — run `brief --json` first, freshness first, beads owns lifecycle, never edit `.podras/*.toml`.

## `podras schema`

Emit the brief JSON Schema. No flags. The published schema for the `schema_version: "brief.v1"` envelope.

## `podras help`

Print the top-level message or the help of any subcommand: `podras help <COMMAND>`.
