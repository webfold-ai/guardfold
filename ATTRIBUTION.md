# Attribution

What `guardfold` is built from: the upstream design it follows, the papers it cites, the in-house modules it
carries, and its dependencies. `NOTICE` carries the notices that must be retained; `THIRD-PARTY.md` lists every
locked dependency with its licence.

## Upstream design (Apache-2.0)

| what | where | source | licence |
|---|---|---|---|
| Split-conformal admission guard (the admit/deopt rule, `k = ceil((n+1)(1-alpha))` threshold over leave-one-out Jaccard nonconformity) | `src/guard.rs` | RightNow-AI/auto, ADR-0007 to ADR-0014; paper "Auto: The AGI Compiler", arXiv:2607.04542; https://github.com/RightNow-AI/auto | Apache-2.0 (the upstream `LICENSE` file is the Apache License 2.0; the upstream repository has no `NOTICE` file; observed 2026-11-29) |

How it was done: implemented in this repository from the published specification (the upstream ADRs and the
paper). The sketch differs from upstream's: this guard hashes word unigrams and bigrams (FNV-1a-32), upstream
uses a character-trigram sketch; the difference is documented in `src/guard.rs`. Upstream is Apache-2.0, and its
licence and attribution are retained here and in `NOTICE`. A line comparison of `src/guard.rs` (408 lines) with
upstream `crates/auto-runtime/src/guard.rs` (commit e7bcde3, 2026-07-07) found 6 of this file's 236 distinct lines
longer than 25 characters in common, all generic Rust idioms (for example `if self.witnesses.is_empty() {`).

## Papers cited

- Angelopoulos & Bates, "A Gentle Introduction to Conformal Prediction and Distribution-Free Uncertainty
  Quantification", arXiv:2107.07511 — the split-conformal quantile with the finite-sample `(n+1)` correction
  (cited in `src/guard.rs`).
- Vovk, Gammerman & Shafer, *Algorithmic Learning in a Random World* (Springer, 2005) — conformal prediction,
  the exchangeability guarantee the guard states.
- Chen et al., "FrugalGPT", arXiv:2305.05176, and Ong et al., "RouteLLM", arXiv:2406.18665 — the general idea of
  cost-aware model routing behind the switchyard (ideas only; no code).
- Li, Miao, Krishnan & Padman, "JEV-as-a-Judge: Accept When Confident, Escalate When Unsure", arXiv:2609.26550 —
  the setup the bench in `decision-evals/jev-as-judge` of `webfold-ai/agent-evals` reproduces on synthetic data.
  No data from the paper is redistributed there; the four splits are written for that repository, modelled on
  the shape of public sets (for example HHH alignment: Askell et al. 2021, arXiv:2112.00861), and no third-party
  rows are copied.

## In-house modules (same owner, moved between in-house repositories)

| module | file | moved from | evidence |
|---|---|---|---|
| `pii_consult` | `src/pii_consult.rs` | the former `sentryfold` repository | the file's own header: "Ported from the former `sentryfold` repository (its `pii_consult` module)"; the `Cargo.toml` comment on the `pii-consult` feature says the same |
| `verdict_consult` | `src/verdict_consult.rs` | `ai-gateway` | the file's own header: "Extracted out of `ai-gateway`'s own hand-copy (2026-09-21)"; the `Cargo.toml` comment on the `verdict-consult` feature says the same |
| switchyard (model-tier router, LRU cache) | `src/switchyard.rs` | `modelfold::auto::switchyard` | the file's own header (`auto::switchyard`); `Cargo.toml` and `README.md` describe it as extracted from `modelfold` |

## Public domain

FNV-1a 32-bit hashing (Fowler, Noll, Vo) and the Jaccard distance (Jaccard, 1901), in `src/guard.rs`.

## Dependencies

The default build has no third-party dependencies. With the optional features (`verdict-consult`,
`pii-consult`) the root lockfile has 158 third-party packages; the bench workspace lockfile has 28. Every package
is listed in [THIRD-PARTY.md](THIRD-PARTY.md) with its licence and source, generated with `cargo metadata
--locked --all-features` on the build box. All licences are permissive (MIT, Apache-2.0, ISC, BSD-3-Clause,
Unicode-3.0, Unlicense, BSL-1.0 and combinations of them); none is copyleft-only. Git dependencies are
`webfold-ai/wirefold`, `webfold-ai/apeiron`, `webfold-ai/tokenizer`, `webfold-ai/transcode` (all public,
Apache-2.0) and `webfold-ai/modelfold` (private, Apache-2.0; bench workspace only).

## Relicensing history

The repository was first licensed under `MIT`, then `FSL-1.1-ALv2` (2026-09-26), then `Apache-2.0` (2026-11-07
to 2026-11-12). It is Apache-2.0 now (`LICENSE`). Because of the FSL period, a version under a licence that is
not OSI-approved exists in the history.

## Owner confirmations

- The copyright holder is `<<COPYRIGHT HOLDER - owner to confirm>>` and the year is 2026 (used in `LICENSE` and `NOTICE`).
- Every contributor to the MIT and FSL-1.1-ALv2 versions agreed to the move to Apache-2.0.
- `pii_consult` (from `sentryfold`) and `verdict_consult` (from `ai-gateway`) are in-house code of the same owner and are covered by that same Apache-2.0 relicensing.
