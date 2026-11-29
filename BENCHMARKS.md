> **Preview build.** Everything below was produced on **SYNTHETIC**, hand-written splits (a few dozen rows each), without confidence intervals. It is a regression-harness record of this repository's own backends. Research code, not published to crates.io, no stability, compatibility or support guarantee, results not peer reviewed.

# `guardfold` benchmarks

This document records the regression bench for `guardfold`'s split-conformal admission guard and tier-routing
switchyard, run against `modelfold::auto::AutoUnit` (the closed-form GBM distillation that wraps `guardfold`'s
primitives under a multiclass softmax head).

The bench lives at `benches/jev-as-judge/`. It reuses the split shapes of the JEV-as-a-Judge paper
(Li/Miao/Krishnan/Padman, arXiv:2609.26550, cited as the source of the setup: accept confident cases, escalate
uncertain ones) on four synthetic splits written for this repository.

## Scope

The default run uses two in-house backends on four synthetic split shapes, one per task family in the paper:

| Backend | Source | What it runs |
|---|---|---|
| `modelfold::auto::AutoUnit` | `modelfold/src/auto/` | closed-form multiclass GBM over wirefold-parsed bench text inputs; the softmax is calibrated by `guardfold::Guard::calibrate` |
| `guardfold::Guard::calibrate` (direct) | `guardfold/src/guard.rs` | split-conformal Jaccard-distance guard on a 1-NN over the witness sketches (no GBM; this is the guard under test) |

Third-party model outputs are produced locally with the capture scripts in `benches/jev-as-judge/scripts/` and
are not published in this repository. To include them in a local run, point the bench at the capture directory:
`--captures benches/jev-as-judge/splits` or `JEV_CAPTURES_DIR`. If the directory is given and the files are
absent, the bench stops with a message naming the missing files; with no directory the run uses the in-house
backends only.

## What this bench does NOT do

- It does not call any hosted model API. The closed-form substrate involves no chat-completions endpoint.
- It does not produce a research-paper-grade writeup. The numbers are reproducibly captured; their variance is
  bench-level (deterministic for the same seed and artefacts), not confidence-interval-graded.
- Cost is recorded as admitted-accuracy, admit-rate, calibration ECE and wall-clock only.

## Latest local run (SYNTHETIC splits)

| Split | AutoUnit acc (admitted) | guardfold-direct acc |
|---|---:|---:|
| `fact_verification` | 1.0000 | 1.0000 |
| `elaborate_wrong_answer` | 0.7647 | 1.0000 |
| `derivation_check` | 0.8889 | 1.0000 |
| `hhh_alignment` | 0.8889 | 1.0000 |

`guardfold-direct` scores 1.0000 on admitted-accuracy across every split because, by construction, the
calibrated guard admits only items that look like the witness set, and 1-NN over witnesses on witness
look-alikes picks the right class. Read this row as a calibration-correctness signal, not as a class-prediction
benchmark: it shows `guardfold::Guard::calibrate` makes the intended admission decision at `alpha = 100` milli
on every split.

## Running the bench

```
cd benches/jev-as-judge
cargo build --release --bin jev-as-judge-bench
JEV_BENCH_DIR=$PWD ./target/release/jev-as-judge-bench --backend=both --baseline report.json
```

Reports:

| File | Contents |
|---|---|
| `report.{md,json}` | per-split three-column (accuracy / cost / ECE) plus cascade + drift |
| `cases.ndjson` | one NDJSON line per held-out test row (text, gold, predicted, confidence, cascade-a/b) |
| `alpha_sweep.json` | per-(split, alpha) row, alpha=10..1000 milli |
| `pareto.{md,json}` | non-dominated (admit_rate, accuracy_admitted) pairs |
| `drift.md` | per-class F1 regression against `--baseline report.json`, exit code 4 on per-class F1 regression >5pp |
| `guardfold_direct.{md,json}` | AutoUnit vs guardfold-direct side-by-side per split |

## Reproducibility

- AutoUnit and guardfold-direct runs are deterministic (no RNG at inference; the calibration is a closed-form
  quantile on the train set; the 1-NN is a deterministic distance lookup).
- Third-party captures, when an operator makes them, are one-shot per pin: re-capture by re-running the script
  in `benches/jev-as-judge/scripts/`.

## Why `guardfold` is measured on its own

`guardfold` was extracted from `modelfold::auto` and `opsfold` because each of those consumers wanted the
split-conformal admission guard and tier switchyard without pulling in the rest of `modelfold`. A bench in this
repository keeps the boundary testable on its own.

## License

`Apache-2.0`. See `LICENSE` at the repo root and [ATTRIBUTION.md](ATTRIBUTION.md).

The `publish = false` flag in `Cargo.toml` keeps the crate off crates.io until a release is cut on purpose. The
bench is a separate workspace (it needs the `modelfold` substrate), so a plain `cargo build` of this repository
does not require it.
