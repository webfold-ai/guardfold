# Contributing to `jev-as-judge-bench`

This is the **bench member**'s contribution guide. The library
crate (`/src/`) has its own conventions in
[`/CONTRIBUTING.md`](../../CONTRIBUTING.md).

## Scope

PRs to this member are welcome if they:

- Add a new comparability backend (a system we haven't measured yet
  on the same four splits).
- Add a new synthetic split that matches a JEV-paper task family
  and is reproducible from the paper's described methodology.
- Tighten the drift detector's logic (e.g. per-class β for F1
  instead of fixed 5pp).
- Improve the report readers — adding a new artefact
  (e.g. `attention_rollout.png`) that ships with the bench.

PRs that don't fit are not closed; they're redirected to the parent
`guardfold/` repo where the relevant surface lives.

## Dev setup

```bash
cargo build --release -p jev-as-judge-bench --bin jev-as-judge-bench
JEV_BENCH_DIR=$PWD/benches/jev-as-judge \
    ./target/release/jev-as-judge-bench --backend=both \
        --baseline benches/jev-as-judge/report.json \
        --drift-tolerance 1.0
```

The 1pp tolerance is the strict setting; if the bench's drift
detector reports CLEAN, the PR is good to merge.

## Capture scripts

`scripts/capture_laya.py`, `scripts/capture_jev.py`,
`scripts/capture_competitor.py` — one-shot captures, produced locally and never committed (git-ignored). The
Rust consumer reads their NDJSON output; the bench itself is
offline-only (no Python in the binary, no `reqwest`).

If you add a new capture script:

- It must output `splits/<name>/<backend>_outputs.jsonl` (one
  record per test row) and `splits/<name>/<backend>_summary.json`
  (per-split accuracy / mean_conf / wall_secs).
- The Rust consumer must read it via the wirefold codec
  (not `serde_json`); the `laya_backend.rs::read_laya_outputs`
  function is the template.

## Commit messages

Conventional Commits, scoped to the bench:

- `bench: …` for bench-side changes
- `bench(scripts): …` for capture-script changes
- `bench(docs): …` for this directory's docs / changelog

## Releases

The bench version is bumped in lockstep with the parent `guardfold/`
crate (`/Cargo.toml`'s `[workspace.package].version`). The release
workflow at `/workflows/release.yml` bumps both atomically. There
is **no independent release of just the bench** — that would
defeat the comparability claim, since the bench's headline numbers
are tied to the substrate's version.
