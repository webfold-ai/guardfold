# Changelog — `jev-as-judge-bench`

This file tracks the bench member at
`guardfold/benches/jev-as-judge/`. The library crate's CHANGELOG is
at [`/CHANGELOG.md`](../../CHANGELOG.md); this one focuses on the
bench surface (artefact files, capture scripts, run flags, reports).

The format is [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
under [Apache-2.0](../../LICENSE).

## [Unreleased]

### Changed
- **Release cleanup** — committed third-party model outputs, the comparison tables built from them and the
  `swot.*` comparison files were removed from the tree; the capture scripts stay. Third-party outputs are
  produced locally and read with `--captures DIR` / `JEV_CAPTURES_DIR`; the default run uses the in-house
  backends only.
- **Zoning** — moved from `modelfold/evals/jev-as-judge/` to
  `guardfold/benches/jev-as-judge/` (workspace member of the
  guardfold repo). The bench's path-dep on modelfold is now
  `../../../modelfold` from its new home; the path-dep on guardfold
  is `../..`. AutoUnit (modelfold) stays a substrate; guardfold is
  the headline now.
- **CLI flag default** — `--backend` now defaults to `guardfold`
  (was unset; ran AutoUnit-only). The new dispatcher:

  ```
  None | Some("guardfold") -> guardfold-direct (default)
  Some("autounit")         -> AutoUnit only (legacy headline)
  Some("both")             -> guardfold-direct + AutoUnit baseline
  Some(other)              -> warn + default to guardfold-direct
  ```

  AutoUnit now runs ALWAYS as a regression baseline (so the drift
  detector's hash stays shape-stable across backend choices).
- **Caretaker pass** — `CHANGELOG.md` (this file), `CONTRIBUTING.md`,
  `SECURITY.md`, `LICENSE`, `README.md`, `Dockerfile`,
  `.dockerignore`, `.github/dependabot.yml`, `.github/CODEOWNERS`,
  `docs/PORTFOLIO.md` added. Each file is bench-scoped (the
  workspace-level equivalents live at the parent `guardfold/`
  directory).
- **wirefold-only I/O** — every `serde_json` reader and writer
  replaced with `wirefold::codec::parse_surface(Surface::Json,…)`
  + `render_surface(Surface::Json,…)`. The bench's direct deps
  are exactly `wirefold` + `modelfold` + `guardfold`.
- **Capture script** — `scripts/capture_jev.py` added; local-only,
  its outputs are not committed.

### Added
- **`--drift-tolerance F`** — explicit percentage-point tolerance
  for the drift detector (default 5pp; lower for stricter CI). The
  report.md / drift.md print the chosen tolerance.
- **`cases.ndjson`** — one NDJSON line per held-out test row,
  carried alongside the report.md.
- **`alpha_sweep.json` / `pareto.{md,json}`** — sweep + Pareto-front
  table; both have headlined rows in the report.

## [0.1.0] — 2026-09 (initial)

### Added
- Four synthetic splits — `fact_verification`,
  `elaborate_wrong_answer`, `derivation_check`, `hhh_alignment`
  — reproduced offline from the JEV-as-Judge paper
  (Li/Miao/Krishnan/Padman, arXiv:2609.26550, §4).
- AutoUnit and guardfold-direct backends with side-by-side
  comparison tables.
- Cascade readings (median-of-training-confidence threshold; guard
  threshold as a documentary comparator).
- Pareto front over the α-sweep at α ∈ {10, 50, 100, 200, 500, 1000}.
- Drift detector against a pinned `report.json` baseline.
- Streaming SHA-256 binary fingerprint (memory-bounded; FIPS 180-4
  vectors verified).
- 6/6 unit tests pass (2 FIPS 180-4 SHA vectors, 2 Pareto
  front tests, 2 cost-parity tests).
