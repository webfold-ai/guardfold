> **Preview build.** Everything below was produced on **SYNTHETIC**, hand-written splits (a few dozen rows each), without confidence intervals. It is a regression-harness record, not evidence of performance. Research code, not published to crates.io, no stability, compatibility or support guarantee, results not peer reviewed.

# jev-as-judge-bench (in `guardfold`)

Reproduction of the setup of the JEV-as-a-Judge paper (Li/Miao/Krishnan/Padman, arXiv:2609.26550) on the
*guardfold* substrate. It lives in this repo as its own workspace: `guardfold/benches/jev-as-judge/`. The
substrate under test is `guardfold::Guard` itself.

## What the bench covers

Two in-house backends, four synthetic splits:

- `modelfold::auto::AutoUnit` — closed-form GBM wrapper around `guardfold::Guard` (kept as a regression
  baseline).
- `guardfold::Guard::calibrate` *direct* — split-conformal Jaccard over the witness sketches, no GBM.

## Third-party model outputs are produced locally and are not published

The capture scripts in `scripts/` run third-party models or hosted APIs on this bench's synthetic test rows.
Their outputs (`splits/<name>/*_outputs.jsonl`, `*_summary.json`) are produced on the operator's machine, are
git-ignored, and are deliberately not committed or published. The default run does not need them.

To include a local capture in a run:

```
./target/release/jev-as-judge-bench --captures benches/jev-as-judge/splits
# or: JEV_CAPTURES_DIR=benches/jev-as-judge/splits
```

The directory is expected to hold `<split>/laya_outputs.jsonl` and `<split>/laya_summary.json` for each split.
If `--captures` is given and those files are missing, the bench exits with status 2 and a message naming the
missing files. The resulting table is written into the captures directory (`captures_vs_autounit.{md,json}`),
not into the repository.

## Run

```
cd benches/jev-as-judge
cargo build --release --bin jev-as-judge-bench
JEV_BENCH_DIR=$PWD ./target/release/jev-as-judge-bench --backend=both --baseline report.json
```

`--backend` choices:
- `guardfold` (default) — run `guardfold::Guard` direct
- `autounit` — run `modelfold::auto::AutoUnit` only
- `both` — both, side-by-side in their own files

`--drift-tolerance F` — percentage-point F1-regression tolerance for the gate (default `5.0`; lower for
stricter CI).

`--baseline PATH` — pinned `report.json` to diff against. Exit code 4 on per-class F1 regression over the
tolerance.

`--captures DIR` — optional local third-party capture directory (see above).

## Capture procedure (one-shot, network optional, local only)

- `scripts/capture_laya.py` — downloads a public Hugging Face checkpoint and saves
  `splits/<name>/laya_outputs.jsonl`.
- `scripts/capture_jev.py` — calls a hosted HTTP API when `TYPESAFE_API_KEY` is set and writes
  `splits/<name>/jev_outputs.jsonl`.
- `scripts/capture_competitor.py` — OpenAI-compatible chat-completions wrapper (`COMPETITOR_BASE_URL` /
  `COMPETITOR_MODEL` / `COMPETITOR_API_KEY` / `COMPETITOR_NAME`).

## Direct deps

```
jev-as-judge-bench
├── wirefold  (JSON parse + render — no serde_json)
├── modelfold    (AutoUnit substrate via ::auto::AutoUnit)
└── guardfold    (the substrate under test via ::guard::Guard::calibrate)
```

No Python in the binary. No `reqwest`. No `serde_json`. CI gate at `../../.github/workflows/jev-as-judge-bench.yml`.
