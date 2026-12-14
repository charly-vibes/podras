# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- podras-ply — Configure TAP_GITHUB_TOKEN secret for release channel updates (status: open; priority: 1; age: 9d)
- podras-bap — Implement add-write-stdout-hygiene: honor output-format auto-detect on lens verbs (status: in_progress; priority: 2; age: 0d)
- podras-ebn — Implement add-brief-drift-check: ship the brief drift gate as a podras verb (status: in_progress; priority: 2; age: 0d)
- podras-roe — Implement add-source-freshness-gate: enforce source currency (podras brief --fresh) (status: in_progress; priority: 2; age: 0d; blocked by: podras-ebn)

## Blocked / waiting

- podras-roe — Implement add-source-freshness-gate: enforce source currency (podras brief --fresh) (status: in_progress; priority: 2; age: 0d; blocked by: podras-ebn)

## Next / ready

- podras-ply — Configure TAP_GITHUB_TOKEN secret for release channel updates (status: open; priority: 1; age: 9d)

## Parked

none

### Needs re-triage

none

## Recent

- 1708fdd16722923c8d0877ab6b4e2f9af48d4ba4 feat(brief): piped lens verbs default to JSON envelope (podras-bap) (2026-12-14T20:21:31Z)
- e7b0750804a2013dd858f95d61964f860cde2dcf chore(tests): apply cargo fmt to agents_doc tests (2026-12-14T20:14:04Z)
- afc6176f85a7e4ca7c4c8dcd48f810123ad075a0 chore(tests): satisfy clippy 1.100 — needless borrows, unused import (2026-12-14T20:13:41Z)
- 120643e914f5fb0e298c717b3e580352f6f2ff7a docs(research): pi harness context ingestion record (podras-cgn) (2026-12-14T20:13:40Z)
- 6a06c159aa059c707a0110bc31331dac73905e7e feat(config): native .ddl/podras/ state lookup with PODRAS_DIR override (podras-d22) (2026-12-14T20:13:40Z)
(120 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 39 commits in the 14-day window link no tracker id or open work-item path: 126bdb39bd484dbdb7672fd7399277d1444817cb (chore(release): regen renders at cli 0.3.1 (missed in the bump commit)); 1c67bcea0ba7657301c0bb57fece3781b396db74 (feat(capabilities): capabilities.v1 envelope, render, CLI surface (cap-lens T4)); 1eaa0128cc474a6073b88d3c8da233c737ef5e29 (fix(capabilities): curated file is a hard error in every mode, --schema included); 22ee6ddb1515d0c8da1a4138055dc56bda72ed3e (ci: raise job timeout 10m -> 30m — the pipeline outgrew the ceiling); 28731e6d6506f23e1b61a59aa9f45bb1c598dbc5 (ci: install kaya-vibes@0.4.1 — the kaya crate was renamed upstream); 2951e17982a4de197e9e5a99f1e1e04ab22372b6 (chore: regenerate committed renders at rebased HEAD); 2b3e7352da1b49f9de7ae1fa532d101a3216c979 (chore(whisper): close-session handoff + render/binary-lag env note); 30837589c401723caed69c151257b4efc3973291 (chore(wai): close session (v0.3.0 released, handoff 2026-12-01)); 30ffed038b5d2bee306c858653de159186ef04af (test(capabilities): validation experiments + fleet-sweep lens checks (cap-lens T6)); 3279c833bc1093de61f21b915fc673bfbd8bf3dc (chore(record): capture scheduled snapshot); 3539cbdc1caf305925896866bd26c2bb6caca269 (fix(harvest): dot-suffixed references resolve again; one git call per spec change); 39e5c1fdbf456035b619a4945cc7494bdc9986ca (deps: genesis-vibes 0.17 — envelope cli_version, with_provenance version arg); 3c4227746df080ceb9a746074d5e5ea0c13a6456 (ci(release): fail tag builds when committed renders drift); 448ef2ee366acd1c6472b71fd0adfbeabdb2d205 (fix(guard): normalize HEAD-relative git recency from the drift comparison); 495cfad508778178f1927e8fc86479db848a600e (chore(roadmap): admit podras's own decision record (v0.3.0 invariants live)); 4a21063d577e7937bcfdd46fbcb8e03ea0fb03be (ci: full-history checkouts — record-lag and render-drift need the same git view as local runs); 4c25edcea3f7b2976d9e8a23246b1712dbaa7bcf (chore(espectacular): scenario contracts for the synced invariants requirements); 4c89e9ba59cca0f7febab5ec10181af57ea25e16 (docs(openspec): add-capabilities-lens — capabilities lens proposal); 506bdfb944ea4ddbbec69c531cede412f46dca43 (feat(capabilities): committed renders, drift gate, init line, docs (cap-lens T5)); 533604665b32286f85b3f49a1c318f19942767e5 (chore(whisper): close-session #2 — v0.3.1 + drift-gate lessons); 59dbb23fc66b392d58319ec129b453a9eebbe16d (chore(beads): close gh#1-3 tickets after implementation (6 closed, lanes/estimates/acceptance on file)); 62c9fdbe7812db6d1acad136ec7a9447a6a06900 (docs(openspec): add invariants lens proposal (add-invariants-lens)); 656c53930d3f4974469108ad35545fc063ee7b7e (ci: probe commit — HEAD moves past the committed render (drift normalization check)); 745e34c2affda61d8dfe68f1beeee630dc329f80 (chore(release): bump to 0.3.1); 767a9af0f04766f59db7cd52cd2d46628abda3f3 (feat(capabilities): join, activity, advisory warnings (cap-lens T3)); 7718b00c0f0afd371a413a11993314f4a7030f01 (feat(capabilities): inventory reader + curated file (cap-lens T1, T2)); 7ad147e36504fed43d5da4a47b6ece551e3f415e (ci: run the committed-renders drift gate on every push); 7f3b5ff6279ec7455cc2b985e2569ede910e0415 (feat(roadmap): invariants lens — schema, render, envelope, warning (add-invariants-lens)); 95df1491ea4716de87e378e7893cd50e26b922b3 (chore(beads): sync tracker — open gh#1-3 tickets with review fixes); 9c774292c4e6a624334c61b9f5d41d5bb11b5b4e (chore(release): bump to 0.3.0); a6e5ca051ea50ba857c61ec0b3694e7d644750fc (fix(roadmap): render unadmitted bets as admitted: none, never a fabricated date); c8d5e1aae86098dc8398b03cd8ddc41eda3989f9 (chore(record): capture scheduled snapshot); d92858c381096ba9c86c693b2e9c86a92888b697 (chore(openspec): archive add-invariants-lens (delta row sync + render regen)); d959b38d7900fe9ce25ef8acf063d5469983a3f2 (docs(invariants): enforced_by is a scenario or spec reference, resolved against spec/change ids); de433a1d9cc1a50dd366253c88dea958d732d683 (chore(record): capture scheduled snapshot); df1b73e5e683750faad5ef06bbfc3199ef3e076f (chore(gates): arm EGRP gates via ddl init --gates (DDL-c0a9.11)); ea4108d2dfc1fc4012ea8badd15098c9e6d9c922 (chore(release): bump to 0.4.0); fa5ba5162f1ee054c912b6c4d5b1df1e1613df2e (docs(openspec): tick add-capabilities-lens tasks 1-6 complete); fce28448e1aa67c1efbcce9ce67f33c1a0b4202b (chore(wai): close session #2 (v0.3.1 shipped, CI gates hardened)); spec_change_without_bead: openspec changes link no tracker id: `add-brief-drift-check` changed 0 days ago, `add-capabilities-lens` changed 9 days ago, `add-source-freshness-gate` changed 0 days ago, `add-write-stdout-hygiene` changed 0 days ago
- signal: orphan commits — 39 commits in the 14-day window link no tracker id or open work-item path: 126bdb39bd484dbdb7672fd7399277d1444817cb (chore(release): regen renders at cli 0.3.1 (missed in the bump commit)); 1c67bcea0ba7657301c0bb57fece3781b396db74 (feat(capabilities): capabilities.v1 envelope, render, CLI surface (cap-lens T4)); 1eaa0128cc474a6073b88d3c8da233c737ef5e29 (fix(capabilities): curated file is a hard error in every mode, --schema included); 22ee6ddb1515d0c8da1a4138055dc56bda72ed3e (ci: raise job timeout 10m -> 30m — the pipeline outgrew the ceiling); 28731e6d6506f23e1b61a59aa9f45bb1c598dbc5 (ci: install kaya-vibes@0.4.1 — the kaya crate was renamed upstream); 2951e17982a4de197e9e5a99f1e1e04ab22372b6 (chore: regenerate committed renders at rebased HEAD); 2b3e7352da1b49f9de7ae1fa532d101a3216c979 (chore(whisper): close-session handoff + render/binary-lag env note); 30837589c401723caed69c151257b4efc3973291 (chore(wai): close session (v0.3.0 released, handoff 2026-12-01)); 30ffed038b5d2bee306c858653de159186ef04af (test(capabilities): validation experiments + fleet-sweep lens checks (cap-lens T6)); 3279c833bc1093de61f21b915fc673bfbd8bf3dc (chore(record): capture scheduled snapshot); 3539cbdc1caf305925896866bd26c2bb6caca269 (fix(harvest): dot-suffixed references resolve again; one git call per spec change); 39e5c1fdbf456035b619a4945cc7494bdc9986ca (deps: genesis-vibes 0.17 — envelope cli_version, with_provenance version arg); 3c4227746df080ceb9a746074d5e5ea0c13a6456 (ci(release): fail tag builds when committed renders drift); 448ef2ee366acd1c6472b71fd0adfbeabdb2d205 (fix(guard): normalize HEAD-relative git recency from the drift comparison); 495cfad508778178f1927e8fc86479db848a600e (chore(roadmap): admit podras's own decision record (v0.3.0 invariants live)); 4a21063d577e7937bcfdd46fbcb8e03ea0fb03be (ci: full-history checkouts — record-lag and render-drift need the same git view as local runs); 4c25edcea3f7b2976d9e8a23246b1712dbaa7bcf (chore(espectacular): scenario contracts for the synced invariants requirements); 4c89e9ba59cca0f7febab5ec10181af57ea25e16 (docs(openspec): add-capabilities-lens — capabilities lens proposal); 506bdfb944ea4ddbbec69c531cede412f46dca43 (feat(capabilities): committed renders, drift gate, init line, docs (cap-lens T5)); 533604665b32286f85b3f49a1c318f19942767e5 (chore(whisper): close-session #2 — v0.3.1 + drift-gate lessons); 59dbb23fc66b392d58319ec129b453a9eebbe16d (chore(beads): close gh#1-3 tickets after implementation (6 closed, lanes/estimates/acceptance on file)); 62c9fdbe7812db6d1acad136ec7a9447a6a06900 (docs(openspec): add invariants lens proposal (add-invariants-lens)); 656c53930d3f4974469108ad35545fc063ee7b7e (ci: probe commit — HEAD moves past the committed render (drift normalization check)); 745e34c2affda61d8dfe68f1beeee630dc329f80 (chore(release): bump to 0.3.1); 767a9af0f04766f59db7cd52cd2d46628abda3f3 (feat(capabilities): join, activity, advisory warnings (cap-lens T3)); 7718b00c0f0afd371a413a11993314f4a7030f01 (feat(capabilities): inventory reader + curated file (cap-lens T1, T2)); 7ad147e36504fed43d5da4a47b6ece551e3f415e (ci: run the committed-renders drift gate on every push); 7f3b5ff6279ec7455cc2b985e2569ede910e0415 (feat(roadmap): invariants lens — schema, render, envelope, warning (add-invariants-lens)); 95df1491ea4716de87e378e7893cd50e26b922b3 (chore(beads): sync tracker — open gh#1-3 tickets with review fixes); 9c774292c4e6a624334c61b9f5d41d5bb11b5b4e (chore(release): bump to 0.3.0); a6e5ca051ea50ba857c61ec0b3694e7d644750fc (fix(roadmap): render unadmitted bets as admitted: none, never a fabricated date); c8d5e1aae86098dc8398b03cd8ddc41eda3989f9 (chore(record): capture scheduled snapshot); d92858c381096ba9c86c693b2e9c86a92888b697 (chore(openspec): archive add-invariants-lens (delta row sync + render regen)); d959b38d7900fe9ce25ef8acf063d5469983a3f2 (docs(invariants): enforced_by is a scenario or spec reference, resolved against spec/change ids); de433a1d9cc1a50dd366253c88dea958d732d683 (chore(record): capture scheduled snapshot); df1b73e5e683750faad5ef06bbfc3199ef3e076f (chore(gates): arm EGRP gates via ddl init --gates (DDL-c0a9.11)); ea4108d2dfc1fc4012ea8badd15098c9e6d9c922 (chore(release): bump to 0.4.0); fa5ba5162f1ee054c912b6c4d5b1df1e1613df2e (docs(openspec): tick add-capabilities-lens tasks 1-6 complete); fce28448e1aa67c1efbcce9ce67f33c1a0b4202b (chore(wai): close session #2 (v0.3.1 shipped, CI gates hardened))
- signal: spec change without bead — openspec changes link no tracker id: `add-brief-drift-check` changed 0 days ago, `add-capabilities-lens` changed 9 days ago, `add-source-freshness-gate` changed 0 days ago, `add-write-stdout-hygiene` changed 0 days ago

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-12-14T20:14:11Z | fresh | none |
| git | present | 2026-12-14T20:21:31Z | fresh | none |
| openspec | present | 2026-12-14T20:00:21Z | fresh | none |
| whisper | present | 2026-12-03T09:53:10Z | fresh | none |
| curation | present | 2026-11-18T21:12:09Z | stale | none |

Curation: updated_at 2026-11-18T21:12:09Z; confirmed_at none.

Freshness: generated_at 2026-12-14T20:34:11Z; per-source observed_at and staleness are listed above.
