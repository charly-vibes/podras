# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- podras-ply — Configure TAP_GITHUB_TOKEN secret for release channel updates (status: open; priority: 1; age: 21d)
- podras-ies — Enroll podras in ddl gates standard (status: open; priority: 2; age: 0d)

## Blocked / waiting

none

## Next / ready

- podras-ply — Configure TAP_GITHUB_TOKEN secret for release channel updates (status: open; priority: 1; age: 21d)
- podras-ies — Enroll podras in ddl gates standard (status: open; priority: 2; age: 0d)

## Parked

none

### Needs re-triage

none

## Recent

- 18cd24a22eacf0cfc29e9ccf2c833fb8b28878d3 chore(record): capture scheduled snapshot (2026-12-16T00:30:24Z)
- 2329ea02487fbac0ac887259f0162e280958583a Merge pull request #7 from charly-vibes/feat/fleet-pass-0.15.0 (2026-12-15T20:02:45Z)
- ec42b65c5fc3bb114881e9cc6e735365501d6351 chore: briefs re-rendered by the 0.5.1 binary this branch ships (drift gate) (2026-12-15T19:59:03Z)
- 7072eab185fb897ff5ff360afe73ff5c1839f22d chore: micro-pass follow-up - add .wai symlink for released wai (2026-12-15T19:39:40Z)
- b67caf1e14daa8472d98dff8b1c35601a197279f chore: micro-pass follow-up - bump CI bootstrap ddl 0.14.2 to 0.15.1 (2026-12-15T19:37:39Z)
(160 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 30 commits in the 14-day window link no tracker id or open work-item path: 06b17ab461fc1d31dfed6db1d0c21231a0e63254 (docs(openspec): add friction-derived proposals — write-stdout-hygiene, brief-drift-check, source-freshness-gate); 0ac9c418812ecdc4b73c5c5b7770a7022d3bf866 (fix(brief): date openspec changes from git, not checkout mtimes); 18cd24a22eacf0cfc29e9ccf2c833fb8b28878d3 (chore(record): capture scheduled snapshot); 1997dcc0cba640589b118ae074779612d33da3a5 (test(harvest): align fixtures with git-dated openspec changes); 39242e304418622edd5e4cdc97093c8e83e3b501 (chore: micro-pass - bajan 0.4.2, ddl 0.15.1 bootstrap, wai relocation symlink); 39b7fb9ad9e47e3922b2e6a81a80cfdcf28bc3da (chore(record): capture scheduled snapshot); 3d9b938dba1af2fe6ae4124f241ac78bfe4c5cd8 (fix(ci): the smoke runs ah - declare ah 0.13.0 as a repo-local row (a gate tool outside the fleet pins, registry-managed)); 64d61e0737b32edcf5bc341014e23b3efd9a009f (chore(release): 0.5.0 renders from committed whisper state); 6c432465dc861124969095ff1912f1d2b1cde615 (chore(gates): renders from the post-close export (export before render)); 6d37445358cdddd4cf7c394c3de9a9c4e64d6946 (chore(gates): regenerate renders at recorded clock; export tracker); 7072eab185fb897ff5ff360afe73ff5c1839f22d (chore: micro-pass follow-up - add .wai symlink for released wai); 7aa74a19921e23d96edc2ea98f7ff4d8c67774f8 (chore(gates): renders at recorded clock); 853c149dbd15ca3e0bd411ea48894af1794fce3a (chore(release): podras 0.5.0); 884e09eb6954e167da30a0b79b1a4926f7fe432d (fix(review): land all nine rule-of-5 findings); 9e3324c59e48848fea099da3039914809a5ef50d (test(harvest): seed the unlinked change inside the harvest window); afc6176f85a7e4ca7c4c8dcd48f810123ad075a0 (chore(tests): satisfy clippy 1.100 — needless borrows, unused import); b5e4d2fbe1989ca86e1d09a08b4641637079d5c3 (chore(bd): roe close evidence with landing sha); b67caf1e14daa8472d98dff8b1c35601a197279f (chore: micro-pass follow-up - bump CI bootstrap ddl 0.14.2 to 0.15.1); b8e981d138ffa92c989dd0b5034bdb54a92f4531 (chore: fleet pass - ddl 0.15.0, verified bajan/kaya/podras releases, retire versions.ddl.toml, drop unverified escape); c8d5e1aae86098dc8398b03cd8ddc41eda3989f9 (chore(record): capture scheduled snapshot); d3c5a82756d52599fba985cd925373b9c3bd7b0a (chore(bd): ply note — 0.5.0 also shipped without tap channels); d3e85c9f90ed3da3afb0f1fbec2081e0ccc3c0a9 (Merge remote-tracking branch 'origin/main'); df1b73e5e683750faad5ef06bbfc3199ef3e076f (chore(gates): arm EGRP gates via ddl init --gates (DDL-c0a9.11)); e69262a2694fd3db8715f60c1d12da5766c0247f (chore(bd): close 65i with landing sha; export; renders at recorded clock); e7b0750804a2013dd858f95d61964f860cde2dcf (chore(tests): apply cargo fmt to agents_doc tests); ec42b65c5fc3bb114881e9cc6e735365501d6351 (chore: briefs re-rendered by the 0.5.1 binary this branch ships (drift gate)); f08b36d7d14cec106581471a065f98c93032b112 (ci(release): publish provenance.json - ddl refuses charly-vibes downloads without it (v0.5.1 got its manifest uploaded post-hoc from the published digests)); f131ca396df4a7206ddcf23a259d97f27c74773d (chore(bd): ticket main.rs file-gate overflow from gate dispatch growth); f3faf0f83e64dac1c8fc27867aaff5ed1dbe5c24 (test(harvest): name the tracker in the in-window change commit); f72e47b0a73c554b1b87edae28a07960523a7391 (chore: declare the tool environment and convert CI to the lock (DDL-5f0m)); spec_change_without_bead: openspec changes link no tracker id: `add-brief-drift-check` changed 10 days ago, `add-source-freshness-gate` changed 10 days ago, `add-write-stdout-hygiene` changed 10 days ago
- signal: orphan commits — 30 commits in the 14-day window link no tracker id or open work-item path: 06b17ab461fc1d31dfed6db1d0c21231a0e63254 (docs(openspec): add friction-derived proposals — write-stdout-hygiene, brief-drift-check, source-freshness-gate); 0ac9c418812ecdc4b73c5c5b7770a7022d3bf866 (fix(brief): date openspec changes from git, not checkout mtimes); 18cd24a22eacf0cfc29e9ccf2c833fb8b28878d3 (chore(record): capture scheduled snapshot); 1997dcc0cba640589b118ae074779612d33da3a5 (test(harvest): align fixtures with git-dated openspec changes); 39242e304418622edd5e4cdc97093c8e83e3b501 (chore: micro-pass - bajan 0.4.2, ddl 0.15.1 bootstrap, wai relocation symlink); 39b7fb9ad9e47e3922b2e6a81a80cfdcf28bc3da (chore(record): capture scheduled snapshot); 3d9b938dba1af2fe6ae4124f241ac78bfe4c5cd8 (fix(ci): the smoke runs ah - declare ah 0.13.0 as a repo-local row (a gate tool outside the fleet pins, registry-managed)); 64d61e0737b32edcf5bc341014e23b3efd9a009f (chore(release): 0.5.0 renders from committed whisper state); 6c432465dc861124969095ff1912f1d2b1cde615 (chore(gates): renders from the post-close export (export before render)); 6d37445358cdddd4cf7c394c3de9a9c4e64d6946 (chore(gates): regenerate renders at recorded clock; export tracker); 7072eab185fb897ff5ff360afe73ff5c1839f22d (chore: micro-pass follow-up - add .wai symlink for released wai); 7aa74a19921e23d96edc2ea98f7ff4d8c67774f8 (chore(gates): renders at recorded clock); 853c149dbd15ca3e0bd411ea48894af1794fce3a (chore(release): podras 0.5.0); 884e09eb6954e167da30a0b79b1a4926f7fe432d (fix(review): land all nine rule-of-5 findings); 9e3324c59e48848fea099da3039914809a5ef50d (test(harvest): seed the unlinked change inside the harvest window); afc6176f85a7e4ca7c4c8dcd48f810123ad075a0 (chore(tests): satisfy clippy 1.100 — needless borrows, unused import); b5e4d2fbe1989ca86e1d09a08b4641637079d5c3 (chore(bd): roe close evidence with landing sha); b67caf1e14daa8472d98dff8b1c35601a197279f (chore: micro-pass follow-up - bump CI bootstrap ddl 0.14.2 to 0.15.1); b8e981d138ffa92c989dd0b5034bdb54a92f4531 (chore: fleet pass - ddl 0.15.0, verified bajan/kaya/podras releases, retire versions.ddl.toml, drop unverified escape); c8d5e1aae86098dc8398b03cd8ddc41eda3989f9 (chore(record): capture scheduled snapshot); d3c5a82756d52599fba985cd925373b9c3bd7b0a (chore(bd): ply note — 0.5.0 also shipped without tap channels); d3e85c9f90ed3da3afb0f1fbec2081e0ccc3c0a9 (Merge remote-tracking branch 'origin/main'); df1b73e5e683750faad5ef06bbfc3199ef3e076f (chore(gates): arm EGRP gates via ddl init --gates (DDL-c0a9.11)); e69262a2694fd3db8715f60c1d12da5766c0247f (chore(bd): close 65i with landing sha; export; renders at recorded clock); e7b0750804a2013dd858f95d61964f860cde2dcf (chore(tests): apply cargo fmt to agents_doc tests); ec42b65c5fc3bb114881e9cc6e735365501d6351 (chore: briefs re-rendered by the 0.5.1 binary this branch ships (drift gate)); f08b36d7d14cec106581471a065f98c93032b112 (ci(release): publish provenance.json - ddl refuses charly-vibes downloads without it (v0.5.1 got its manifest uploaded post-hoc from the published digests)); f131ca396df4a7206ddcf23a259d97f27c74773d (chore(bd): ticket main.rs file-gate overflow from gate dispatch growth); f3faf0f83e64dac1c8fc27867aaff5ed1dbe5c24 (test(harvest): name the tracker in the in-window change commit); f72e47b0a73c554b1b87edae28a07960523a7391 (chore: declare the tool environment and convert CI to the lock (DDL-5f0m))
- signal: spec change without bead — openspec changes link no tracker id: `add-brief-drift-check` changed 10 days ago, `add-source-freshness-gate` changed 10 days ago, `add-write-stdout-hygiene` changed 10 days ago

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-12-24T19:46:52Z | fresh | none |
| git | present | 2026-12-16T00:30:24Z | stale | none |
| openspec | present | 2026-12-14T20:40:55Z | fresh | none |
| whisper | present | 2026-12-03T09:53:10Z | stale | none |
| curation | present | 2026-11-18T21:12:09Z | stale | none |

Curation: updated_at 2026-11-18T21:12:09Z; confirmed_at none.

Freshness: generated_at 2026-12-24T19:47:57Z; per-source observed_at and staleness are listed above.
