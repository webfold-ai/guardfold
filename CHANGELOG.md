# Changelog

All notable changes to `guardfold` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
under the [Apache-2.0](./LICENSE) license.

## [Unreleased]

### Added
- **`benches/jev-as-judge/`** — workspace-member benchmark. Reproduces the
  JEV-as-Judge paper (Li/Miao/Krishnan/Padman, arXiv:2609.26550) against the
  `guardfold::Guard` substrate; three backends (closed-form
  `modelfold::auto::AutoUnit`, `guardfold::Guard` direct, live
  `NandhaKishorM/laya` capture) plus a documented
  `TypeSafe/Jev` publish-only fallback. See
  [`benches/jev-as-judge/BENCHMARKS.md`](./benches/jev-as-judge/BENCHMARKS.md)
  and [`BENCHMARKS.md`](./BENCHMARKS.md) for the public comparability
  claim.
- **`verdict_consult` feature** (renamed from `tim_consult`) — opt-in
  HTTP consult with a self-hosted `verdict` decision service that can raise
  (never lower) a `Switchyard`'s tier floor before `route` runs. Pulls
  `hashtrinity` + `reqwest` only when enabled.
- **Workspace cargo project** — `guardfold/` is now a Cargo workspace with
  the `guardfold` library crate and the `benches/jev-as-judge` bench
  crate as members. Path-deps to modelfold (substrate) + hashtrinity
  (codec) only; the library crate's own `default` feature is still
  zero-deps.

### Changed
- **License** — relicensed from `FSL-1.1-ALv2` to `Apache-2.0` on 2026-11-11 (`LICENSE` replaced with the Apache License 2.0 text).
- **License** — `MIT` → `FSL-1.1-ALv2` (Functional Source License,
  Version 1.1, ALv2 Future License). The `LICENSE` file is the standard
  Ptyktos text; the conversion date is 2030-01-01.
- **CI** — `modelfold/.github/workflows/jev-as-judge-bench.yml` moved
  to `guardfold/.github/workflows/jev-as-judge-bench.yml` (correct
  paths for the new home).

## [0.1.0] — 2026-09-XX (initial extraction)

### Added
- **`guard::Guard`** — split-conformal admission guard. FNV-1a 32-bit
  word unigram sketch, Jaccard distance, calibrated on witness
  sketches at any `alpha_milli` in `(0, 1000)`. Returns a `Proceed` /
  `Trip` decision and a documented `GuardError` for each failure mode
  (no witnesses, malformed input, alpha out of range). Zero external
  dependencies.
- **`switchyard::Switchyard`** — model-tier router built on top of
  `Guard::admit`. Least-recently-used checkpoint loading, tier floor
  + ceiling, dead-letter queue for permanently rejected decisions.
- **Extraction history** — this pair was hand-copied, byte-for-byte,
  into `modelfold::auto`, `opsfold`, `bedrock`, and `bedrock-fix` because
  none of those crates wanted to pull in 900+ files of `modelfold` just
  for ~1,250 lines of guard + switchyard. This crate is the
  deduplicated, dependency-clean extraction (the four consumers now
  re-export `guardfold` instead of drifting apart).
