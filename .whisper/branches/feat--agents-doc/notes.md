- 2026-12-14T18:39:14Z [id:d59f9aaf7c1047d49459a8f02406d46507d3adc9683b4db71a55052370c3ed98] (#podras-proposals) Format: 1
  Timestamp: 2026-12-14T18:20:00Z (approx; composed at stash time)
  Repo: /var/home/sasha/para/areas/dev/gh/charly/podras (github charly-vibes/podras)
  Branch: feat/agents-doc
  HEAD: df1b73e
  Session: omp 01a2757b-1442-7181-abec-718c0eaaf799
  Topic: podras-proposals
  Previous entry: none
  
  Objective: turn the podras friction error-analysis (pi/omp/codex transcripts, 60d window) into validated change proposals and clean tracker tickets. Analysis and proposal authoring done; implementation deliberately not started.
  
  Phase: review (proposals authored, tickets remediated; awaiting human approval to apply).
  
  Current state:
  - Three openspec changes exist UNCOMMITTED in the worktree: add-write-stdout-hygiene (format auto-detect plumbing; bug root-caused at src/main.rs:278-314), add-brief-drift-check (drift gate verb; script at scripts/guards/brief-drift.sh becomes wrapper), add-source-freshness-gate (source-currency gate). All `openspec validate --strict` green.
  - Two candidate proposals were falsified during grounding and dropped: staleness-in-render (already exists at src/render/markdown.rs:170) and harvest body-scan (already exists in src/harvest/git.rs orphan_commit_candidates). Do not re-propose.
  - bd: 8 open tickets fully remediated (files, base_commit=df1b73e, estimates, lanes/complexity, Meter + anti-goals). podras-roe BLOCKED by podras-ebn (clap conflicts_with check). Per-ticket parked notes added (bd-primary). bd ready order: ebn/bap parallel-safe, then roe; r3f/iz4/cgn independent; ply is hitl (TAP_GITHUB_TOKEN credentials).
  - bd export modified but uncommitted (.beads/issues.jsonl).
  
  Authorization limits: openspec apply requires explicit human approval per proposal; conservative git profile — nothing committed or pushed this session. Do NOT touch the foreign agents-doc WIP on this branch: modified src/commands.rs, src/main.rs, src/lib.rs and untracked src/agents_doc.rs, tests/agents_doc.rs, .beads/hooks belong to another session implementing podras-iz4; the proposals reference those files but no proposal work modified them.
  
  Exact next action: on approval of a proposal, run `openspec instructions apply --change <id> --json`, claim its ticket (`bd update <id> --claim`), then follow tasks.md red-green items; run the ticket Meter (e.g. `cargo test --test drift_gate && just brief-drift` for ebn).
  
  Validation: openspec validate --strict green x3; bd preflight re-run clean (files/base/estimates NONE missing); just ci NOT run (no source changed by this session).
  
  Unresolved: pi harness reach answer waits on podras-cgn research; staleness-banner idea is dead (premise false). Unknowns: exact stash timestamp (approximated), whether human wants proposals committed before approval (default: no).
