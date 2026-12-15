# Changelog

## 0.5.1 — 2026-12-15

Release-prep bump so the published release assets carry checksums (fleet CI can drop `DDL_ALLOW_UNVERIFIED_RELEASE`).

- chore: declare the tool environment and convert CI to the lock (DDL-5f0m) ([f72e47b](https://github.com/charly-vibes/podras/commit/f72e47b))
- fix(ci): the smoke runs ah — declare ah 0.13.0 as a repo-local row (a gate tool outside the fleet pins, registry-managed) ([3d9b938](https://github.com/charly-vibes/podras/commit/3d9b938))

## 0.5.0 — 2026-12-14

Gates, agents-doc, native ddl lookup, piped envelope defaults.
