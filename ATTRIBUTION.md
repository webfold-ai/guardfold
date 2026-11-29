# Attribution

Preview build. Priors, algorithms, lifted code, third-party inputs and dependencies behind `guardfold`.
Anything not verifiable from this repository alone is **UNVERIFIED**; it is never assumed fine.

*Not legal advice. Lifted-code findings need counsel review.*

Method: source headers and comments searched for `ported / adapted / based on / derived from / copied /
vendored`; the guard compared with its cited sources; no external repository was diffed line by line.

## A. Lifted, ported or re-implemented code

| what | where | source | licence | how much | permission | status |
|---|---|---|---|---|---|---|
| Split-conformal admission guard ("restood from" the Auto design; the doc says the Jaccard sketch matches Auto's v0/v1 guard "exactly") | `src/guard.rs` | RightNow-AI/auto, ADR-0007 to ADR-0014; paper "Auto: The AGI Compiler", arXiv:2607.04542; repo https://github.com/RightNow-AI/auto | Apache-2.0 (LICENSE file observed; no NOTICE file observed) | re-implemented from the ADRs and paper; whether the upstream source was read or copied is **UNVERIFIED** | Apache-2.0 grants it for copied code if attribution and notices are kept | **UNVERIFIED** how much; this file and `NOTICE` carry the attribution |
| Split-conformal quantile with the finite-sample `(n+1)` correction | `src/guard.rs` | Angelopoulos & Bates, "A Gentle Introduction to Conformal Prediction", arXiv:2107.07511; Vovk et al. | n/a | reimplemented from the paper | n/a | ok |
| `pii_consult` module | `src/pii_consult.rs`, `Cargo.toml` comment | "ported from the former `sentryfold` repository" (an in-house repository) | **UNVERIFIED** (in-house; licence at the time not checked) | ported (adapted) | in-house; **UNVERIFIED** | **UNVERIFIED** |
| `verdict_consult` module | `src/verdict_consult.rs` | "moved out of ai-gateway's own hand-copy (2026-09-21)" (an in-house repository) | **UNVERIFIED** | moved/adapted | in-house; **UNVERIFIED** | **UNVERIFIED** |
| Switchyard (model-tier router, LRU cache) | `src/switchyard.rs` | extracted from `modelfold::auto::switchyard` (in-house); general idea of cost-aware model routing (e.g. FrugalGPT, Chen et al., arXiv:2305.05176; RouteLLM, Ong et al., arXiv:2406.18665) | n/a | in-house extraction; ideas only from the papers | n/a | ok (in-house provenance **UNVERIFIED**) |
| FNV-1a 32-bit hash, Jaccard distance | `src/guard.rs` | public-domain FNV hash (Fowler, Noll, Vo); Jaccard (1901) | public domain / n/a | reimplemented | n/a | ok |

## B. Third-party material in the bench (`benches/jev-as-judge/`)

| what | where | source | licence | how much | status |
|---|---|---|---|---|---|
| Bench design reproducing the setup of "JEV-as-a-Judge: Accept When Confident, Escalate When Unsure" | `benches/jev-as-judge/` | Li, Miao, Krishnan, Padman, arXiv:2609.26550; the paper's numbers are cited as a publish-only fallback | paper terms **UNVERIFIED** | design reproduced; the paper's data is not redistributed (splits were re-created by hand, see each split's README) | **UNVERIFIED**: permission to quote published numbers |
| Four synthetic splits (`splits/*/train.jsonl`, `test.jsonl`) | `benches/jev-as-judge/splits/` | written for this repo, modelled on the *shape* of public sets (HHH alignment: Askell et al. 2021, arXiv:2112.00861) | original, Apache-2.0 | no third-party rows copied (stated in the split READMEs; not independently checked) | ok |
| `laya_outputs.jsonl`, `laya_*.json/md` | `splits/*/`, `benches/jev-as-judge/` | captured outputs of the third-party model `NandhaKishorM/Laya` | the model's licence **UNVERIFIED** (the GitHub repository has a `LICENSE` file; text and the Hugging Face model licence were not read) | model outputs on our synthetic inputs, committed | **UNVERIFIED**: confirm the model licence permits publishing outputs and comparisons |
| `TypeSafe/Jev` rows, `HarnessRouter/SystemOneHarness` comparison (`swot.*`) | `benches/jev-as-judge/` | third-party commercial or published systems; the bench uses their published numbers and, when a key is set, their API | terms of service **UNVERIFIED** | comparative statements about named third parties | **UNVERIFIED**: counsel to review comparative claims and API terms before publishing |
| `scripts/capture_*.py` | `benches/jev-as-judge/scripts/` | in-house capture scripts (Python; out of scope of the Rust-only rule for new work) | in-house | in-house | ok |

## C. Dependencies

The default build has **no** third-party dependencies. With the optional features (`verdict-consult`,
`pii-consult`) the lock has 159 packages; every licence is listed in [THIRD-PARTY.md](THIRD-PARTY.md). No
copyleft-only and no unknown licences were found. Git dependencies: `webfold-ai/wirefold` (public). The bench
workspace additionally depends on `webfold-ai/modelfold` (private), `apeiron`, `tokenizer`, `transcode`
(public); its 30-package lock was not licence-audited here (**UNVERIFIED**).

## D. Relicensing

The first licence was `MIT`, then `FSL-1.1-ALv2` (2026-09-26), then `Apache-2.0` (2026-11-07 to 2026-11-12).
Whether every contributor consented is **UNVERIFIED** (owner action); the FSL period means a version under a
non-OSI licence was committed at least in history. `LICENSE` has no copyright holder line; `NOTICE` carries a
placeholder the owner must confirm.
