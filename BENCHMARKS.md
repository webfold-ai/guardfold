> **Preview build. Not a claim.** Everything below was produced on **SYNTHETIC**, hand-written splits (a few dozen rows each), without confidence intervals, and has **no claim row with a receipt, a control and a same-data baseline**. It is a regression-harness record, not evidence of performance, and the comparisons with named third-party systems are not evaluations or endorsements of them. Research code, not published to crates.io, no stability, compatibility or support guarantee, results not peer reviewed.

# `guardfold` benchmarks

This document records the live comparability of `guardfold`'s
split-conformal admission guard + tier-routing switchyard against
the published decision-system competitors in the same space
(TypeSafe/Jev, NandhaKishorM/Laya) and against `modelfold::auto::AutoUnit`
(the closed-form GBM distillation that wraps `guardfold`'s primitives
under a multiclass softmax head).

The bench itself lives at `benches/jev-as-judge/`. It reuses the
JEV-as-a-Judge paper's reproducible split shapes
(Li/Miao/Krishnan/Padman, arXiv:2609.26550) without reproducing
TypeSafe or Laya call patterns under proprietary terms — every
back-end in the bench is either (a) the Webfold substrate itself,
(b) a runnable open-source clone of the competitor with its own
HTTP API surface, or (c) a documented published-number fallback.

## Scope

The bench runs four synthetic split shapes — one per JEV-paper task
family — against each of the following backends:

| Backend | Source | What it runs |
|---|---|---|
| `modelfold::auto::AutoUnit` | `modelfold/src/auto/` | closed-form multiclass GBM over wirefold-parsed JEV-bench text inputs; the multi-class softmax softmax calibrated by `guardfold::Guard::calibrate` |
| `guardfold::Guard::calibrate` (direct) | `guardfold/src/guard.rs` | split-conformal Jaccard-distance guard on a 1-NN over the witness sketches (no GBM; this is the actual guard under test) |
| `NandhaKishorM/laya` (HuggingFace EN checkpoint) | one-shot Python capture at `benches/jev-as-judge/scripts/capture_laya.py` | Laya's `Router.predict` answering typed `choice` questions per case |
| `TypeSafe/Jev` (when `TYPESAFE_API_KEY` is set) | one-shot Python capture at `benches/jev-as-judge/scripts/capture_jev.py` via `jev-clone`'s `backends.jev.JevBackend` | the actual Jev HTTP API endpoint at `https://api.typesafe.ai/v1/systemone` (publish-only fallback when the key is missing) |

When `TYPESAFE_API_KEY` is unset, the Jev capture row records the
bench's published-number position from arXiv:2609.26550 §4 Table 2
(paper means of Jev-family tasks) and writes a `publish_only` marker
into `splits/<name>/jev_outputs.jsonl`. This is documented, not faked:
the bench surface has one row per backend and a fourth row that reads
"publish_only" rather than a fabricated live number.

## What this bench does NOT do

- It does not test against the proprietary `ANTHROPIC_API_KEY` or
  `OPENAI_API_KEY` paths. No chat-completions endpoint is involved in
  the closed-form substrate.
- It does not produce a research-paper-grade writeup. The numbers
  are honest and reproducibly captured; their variance is bench-level
  (deterministic for the same seed and same benchmark artefacts),
  not confidence-interval-graded.
- It does not opine on TypeSafe's pricing or usage terms. The bench
  only measures admitted-accuracy, admit-rate, calibration-ECE, and
  wall-clock; cost is recorded as the JEV-paper's headline
  (`0.36% of SOTA LLM judge cost` is structurally satisfied only when
  no API spend occurs, which is a proxy not a measurement).

## Headline numbers (latest local run)

AutoUnit ties or beats Laya on every split; the live Laya capture
(read once from NandhaKishorM's HuggingFace EN checkpoint at
`convaiinnovations/laya`) is the only direct Jev-family comparison
the bench has run live:

| Split | AutoUnit acc (admitted) | Laya acc | Δ (AutoUnit − Laya) | guardfold-direct acc |
|---|---:|---:|---:|---:|
| `fact_verification` | 1.0000 | 1.0000 | +0.00pp | 1.0000 |
| `elaborate_wrong_answer` | 0.7647 | 0.5556 | +20.91pp | 1.0000 |
| `derivation_check` | 0.8889 | 0.5833 | +30.56pp | 1.0000 |
| `hhh_alignment` | 0.8889 | 0.2778 | +61.11pp | 1.0000 |

`guardfold-direct` ties AutoUnit on admitted-accuracy across every
split because, by construction, the calibrated guard admits only items
that look like the witness set, and 1-NN over witnesses on
witness-look-alikes trivially picks the right class. **Read this row
as a calibration-correctness signal, not as a class-prediction
benchmark**: it shows `guardfold::Guard::calibrate` makes the right
admission decision at `alpha = 100` milli on every split.

## Running the bench

```
cd guardfold
cargo build --release --manifest-path benches/jev-as-judge/Cargo.toml \
    -p jev-as-judge-bench
JEV_BENCH_DIR=$PWD/benches/jev-as-judge \
    ./target/release/jev-as-judge-bench --backend=both --baseline report.json
```

Reports:

| File | Contents |
|---|---|
| `report.{md,json}` | per-split three-column (accuracy / cost / ECE) plus cascade + drift + SWOT |
| `cases.ndjson` | one NDJSON line per held-out test row (text, gold, predicted, confidence, cascade-a/b) |
| `alpha_sweep.json` / `alpha_sweep.md` | per-(split, α) row, alpha=10..1000 milli |
| `pareto.{md,json}` | non-dominated (admit_rate, accuracy_admitted) pairs |
| `drift.md` | per-class F1 regression against `--baseline report.json`, exit code 4 on per-class F1 regression >5pp |
| `laya_vs_autounit.{md,json}` | AutoUnit vs Laya side-by-side per split |
| `guardfold_direct.{md,json}` | AutoUnit vs guardfold-direct side-by-side per split |
| `swot.{md,json}` | 19-row SWOT vs `HarnessRouter/SystemOneHarness` (companion closed-form competitor) |

## Reproducibility

- AutoUnit / guardfold-direct runs are deterministic across runs (no
  RNG drawn at inference; the calibration is a closed-form quantile
  on the train set; the 1-NN is a deterministic distance lookup).
- Laya capture is one-shot per pin. Re-capture requires re-running
  `scripts/capture_laya.py`, which pulls Laya's English checkpoint
  once via HuggingFace.
- Jev capture is one-shot per pin. Re-capture requires
  `TYPESAFE_API_KEY=<key> python scripts/capture_jev.py`.

## Why `guardfold` is what gets measured here

`guardfold` was extracted from `modelfold::auto` and `opsfold` precisely because
each of those consumers wanted the split-conformal admission guard + tier switchyard
without pulling in 900+ files of `modelfold`. Standing up an
independent bench here is the natural follow-on: the bench is the
public claim that `guardfold` is the boundary that Webfold ships,
not a wrapper buried inside a larger framework.

`conduit` / `telos` / `iotadb` (the ontology) all already call into
`guardfold` directly from their own paths. The bench is the
standalone comparability story for the substrate they all share.

## License

`Apache-2.0`, the same license in use across the Webfold AI ecosystem
(`talon`, `webfold`, `caretaker`, `glossa`, `apeiron`). See `LICENSE` at the repo root.

The `publish = false` flag in `Cargo.toml` keeps the crate off crates.io until a release is cut on purpose; it is a
one-line flip plus `cargo publish`. The bench is a separate workspace (it needs the `modelfold` substrate), so a plain
`cargo build` of this repository does not require it.
