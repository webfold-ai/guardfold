> **Preview build. Not a claim.** Everything below was produced on **SYNTHETIC**, hand-written splits (a few dozen rows each), without confidence intervals, and has **no claim row with a receipt, a control and a same-data baseline**. It is a regression-harness record, not evidence of performance, and the comparisons with named third-party systems are not evaluations or endorsements of them. Research code, not published to crates.io, no stability, compatibility or support guarantee, results not peer reviewed.

# jev-as-judge-bench (in `guardfold`)

JEV-as-a-Judge paper reproduction (Li/Miao/Krishnan/Padman, arXiv:2609.26550)
on the *guardfold* substrate. Sits inside this repo as a workspace
member: `guardfold/benches/jev-as-judge/`. The substrate under test
is `guardfold::Guard` itself; the bench measures three comparators
plus one published-numbers fallback.

## What the bench covers

Five backends, four splits, three guard-fold-class objectives:

- `modelfold::auto::AutoUnit` — closed-form GBM wrapper around
  `guardfold::Guard`. (legacy, kept as a regression baseline.)
- `guardfold::Guard::calibrate` *direct* — split-conformal Jaccard
  over the witness sketches, no GBM. (Headline.)
- `NandhaKishorM/laya` — captured offline by `scripts/capture_laya.py`,
  read here from wirefold-parsed NDJSON.
- `TypeSafe/Jev` — captured offline by `scripts/capture_jev.py`
  when `TYPESAFE_API_KEY` is set; falls back to paper-published
  numbers (arXiv:2609.26550 §4 Table 2) when not.
- `HarnessRouter/SystemOneHarness` — structural comparability only,
  in `swot.md` (the SWOT is the Substrate Opposed To benchmark Of Truth).

## Run

```
cd guardfold
cargo build --release -p jev-as-judge-bench --bin jev-as-judge-bench
JEV_BENCH_DIR=$PWD/benches/jev-as-judge \
    ./target/release/jev-as-judge-bench \
    --backend=both --baseline benches/jev-as-judge/report.json
```

`--backend` choices:
- `guardfold` (default) — run `guardfold::Guard` direct
- `autounit` — run `modelfold::auto::AutoUnit` only (legacy headline)
- `both` — both, side-by-side in their own files

`--drift-tolerance F` — percentage-point F1-regression tolerance for
the gate (default `5.0`; lower for stricter CI).

`--baseline PATH` — pinned `report.json` to diff against.
Exit code 4 on per-class F1 regression over the tolerance.

## Captures (one-shot, network optional)

- `scripts/capture_laya.py` — pulls NandhaKishorM/laya from
  HuggingFace (English checkpoint), saves
  `splits/<name>/laya_outputs.jsonl`.
- `scripts/capture_jev.py` — calls TypeSafe/Jev HTTP API when
  `TYPESAFE_API_KEY` is set, otherwise writes publish-only
  fallbacks to `splits/<name>/jev_outputs.jsonl`.
- `scripts/capture_competitor.py` — vendor-neutral OpenAI-compatible
  chat-completions wrapper (`COMPETITOR_BASE_URL` /
  `COMPETITOR_MODEL` / `COMPETITOR_API_KEY` / `COMPETITOR_NAME`).

## Direct deps

```
jev-as-judge-bench
├── wirefold  (JSON parse + render — no serde_json)
├── modelfold    (AutoUnit substrate via ::auto::AutoUnit)
└── guardfold    (the actual substrate under test via ::guard::Guard::calibrate)
```

No Python in the binary. No `reqwest`. No `serde_json`. CI gate at
`../../.github/workflows/jev-as-judge-bench.yml`.
