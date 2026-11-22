# `guardfold`

> Split-conformal admission guard + model-tier switchyard. Zero dependencies by default.

`guardfold` is the admission boundary: it decides, per input, whether the input is close enough to a
witness set to be answered, and which model tier should answer it. It was extracted from
`modelfold::auto` because the consumers of the guard and the switchyard each wanted them without
pulling in 900+ files of `modelfold`; the consumers now re-export `guardfold` instead of drifting apart.

License: [Apache-2.0](./LICENSE), the standard Webfold AI licence.

## What is in the box

| Item | Public surface | What it does |
|---|---|---|
| `guardfold` (lib) | `guard::Guard`, `guard::Sketch`, `switchyard::Switchyard` | The split-conformal admission guard and the LRU-cached model-tier router built on it |
| `guardfold::verdict_consult` (feature `verdict-consult`) | `verdict_consult` | An optional, fail-open HTTP consult with a self-hosted `verdict` decision service. It can raise a tier floor; it never lowers one |
| `guardfold::pii_consult` (feature `pii-consult`) | `pii_consult` | The same shape, against a self-hosted `pii-svc` |
| `jev-as-judge-bench` (in `benches/`) | `benches/jev-as-judge/` | The comparability harness against the published decision systems (below) |

The library is **zero-dependency in `default`**: `wirefold` and `reqwest` are pulled in only by the two
optional consult features. A consumer that just wants the guard gets no transitive dependency at all.

## Use the guard

```rust
use guardfold::guard::{Guard, Sketch};

let witnesses: Vec<Sketch> = text_inputs.iter().map(|t| Sketch::of(t)).collect();
let guard = Guard::calibrate(witnesses, 100); // alpha = 100 milli

let candidate = Sketch::of("your input text");
if guard.admits(&candidate) {
    // proceed
} else {
    // deopt or escalate
}
```

`switchyard::Switchyard` is a small LRU-cached model-tier router on top of the same guard; the worked
example and the tier ordering rules are in [`src/switchyard.rs`](./src/switchyard.rs).

## What this crate does not do

```
cargo build --release -p jev-as-judge-bench
JEV_BENCH_DIR=$PWD/benches/jev-as-judge \
    ./target/release/jev-as-judge-bench --backend=both --baseline report.json
```

The bench runs four synthetic splits against three backends
(closed-form AutoUnit, guardfold-direct, live Laya capture) plus a
TypeSafe/Jev publish-only fallback. See
[`benches/jev-as-judge/BENCHMARKS.md`](./benches/jev-as-judge/BENCHMARKS.md)
and the headline [`BENCHMARKS.md`](./BENCHMARKS.md).

## Cross-links

`guardfold` is one project in the broader Webfold AI portfolio:

- [`Webfold AI/modelfold`](https://github.com/Webfold AI/modelfold) — the
  consumer that wraps `guardfold::Guard` in a multiclass GBM
  distillation (AutoUnit). Path-dep on `guardfold` for the
  `benches/jev-as-judge/` substrate.
- [`Webfold AI/wimse`](https://github.com/Webfold AI/wimse) — Workload
  Identity for Mesh Services; uses `guardfold` for the auth-guard
  primitive in its session-bearer flow.
- [`Webfold AI/hermes-agent`](https://github.com/Webfold AI/hermes-agent) —
  Webfold AI' agent runtime; uses `guardfold::Switchyard` for
  frontier/local model routing decisions.
- [`Webfold AI/sondera-coding-agent-hooks`](https://github.com/Webfold AI/sondera-coding-agent-hooks) —
  Webfold AI' agent-hooks library; uses `guardfold` for the
  per-hook pre/post admission check.
- [`webfold-ai/caretaker`](https://github.com/webfold-ai/caretaker) —
  the Webfold AI maintenance control plane (Renovate/Dependabot
  equivalent). Audits this crate's dependencies on every CI run.

See [`docs/PORTFOLIO.md`](./docs/PORTFOLIO.md) for the full
cross-reference.

## Development

```bash
git clone https://github.com/Webfold AI/guardfold.git
cd guardfold
cargo build --release
cargo test --release
```

## Measured state

The comparability harness lives in [`benches/jev-as-judge/`](./benches/jev-as-judge/) and is pinned in CI
against a `report.json` baseline. It runs four synthetic split shapes against three backends: the
closed-form `modelfold::auto::AutoUnit`, `guardfold` directly, and a live capture of the open
`NandhaKishorM/Laya` checkpoint, plus a publish-only fallback row for `TypeSafe/Jev` when
`TYPESAFE_API_KEY` is unset. The fallback row is marked `publish_only` in the output rather than
fabricated.

Latest run, admitted accuracy:

| Split | AutoUnit acc (admitted) | Laya acc | Δ (AutoUnit − Laya) | guardfold-direct acc |
|---|---:|---:|---:|---:|
| `fact_verification` | 1.0000 | 1.0000 | +0.00pp | 1.0000 |
| `elaborate_wrong_answer` | 0.7647 | 0.5556 | +20.91pp | 1.0000 |
| `derivation_check` | 0.8889 | 0.5833 | +30.56pp | 1.0000 |
| `hhh_alignment` | 0.8889 | 0.2778 | +61.11pp | 1.0000 |

Read the last column correctly: `guardfold-direct` ties AutoUnit on admitted accuracy **by construction**,
because the calibrated guard admits only witness-look-alikes and a 1-NN over the witnesses then picks the
right class trivially. It is a **calibration-correctness signal, not a class-prediction benchmark**. What it
shows is that `Guard::calibrate` makes the right admission decision at `alpha = 100` milli on every split.

The numbers are bench-level: deterministic for the same seed and the same artefacts, but not graded with
confidence intervals, and not a research-paper writeup. Full scope, including what the bench deliberately
does not do, is in [`BENCHMARKS.md`](./BENCHMARKS.md).

## Run the bench

```sh
cargo build --release --manifest-path benches/jev-as-judge/Cargo.toml -p jev-as-judge-bench
JEV_BENCH_DIR=$PWD/benches/jev-as-judge \
    ./target/release/jev-as-judge-bench --backend=both --baseline report.json
```

| Output | Contents |
|---|---|
| `report.{md,json}` | per-split three-column (accuracy / cost / ECE), plus cascade, drift and SWOT |
| `cases.ndjson` | one line per held-out test row: text, gold, prediction, confidence, cascade a/b |
| `alpha_sweep.{json,md}` | one row per (split, α), α = 10…1000 milli |
| `pareto.{md,json}` | the non-dominated (admit rate, admitted accuracy) pairs |
| `drift.md` | per-class F1 against the `--baseline` report; exit code 4 on a per-class F1 regression over 5pp |
| `laya_vs_autounit.{md,json}`, `guardfold_direct.{md,json}` | the pairwise comparisons |
| `swot.{md,json}` | a 19-row comparison against `HarnessRouter/SystemOneHarness` |

## Development

```sh
git clone https://github.com/webfold-ai/guardfold.git
cd guardfold
cargo build --release
cargo test --release
```

CI runs the bench, pins the `report.json` baseline on every green run (drift tolerance 5pp per-class F1 by
default, `--drift-tolerance F` to override), and runs `cargo-deny` against the bench member's `deny.toml`.
The library crate itself is zero-dependency in `default` and is not auditable by `cargo-deny`.

## Part of the stack

This repository is one part of the Webfold AI stack. The parts you need are **not** here:

| what | where |
|---|---|
| **the evals** — one binary, closed-form scoring, no model calls in the judging path | [`webfold-ai/agent-evals`](https://github.com/webfold-ai/agent-evals) |
| **the gates** — the caretakers that refuse work (policy, provenance, scope) | [`webfold-ai/caretaker`](https://github.com/webfold-ai/caretaker) |
| **the store** — the substrate; new storage code belongs here | [`webfold-ai/iotadb`](https://github.com/webfold-ai/iotadb) |
| **the training** — the distributed fleet and the Gram/RidgeFold shards | [`webfold-ai/webtrainer`](https://github.com/webfold-ai/webtrainer) |
| **the models** — the model crates and the checkpoint format | [`webfold-ai/modelfold`](https://github.com/webfold-ai/modelfold), [`webfold-ai/seed-format`](https://github.com/webfold-ai/seed-format) |
| **the serving** — the engine, the gateway and this admission guard | [`webfold-ai/peregrine-ng`](https://github.com/webfold-ai/peregrine-ng), [`webfold-ai/ai-gateway`](https://github.com/webfold-ai/ai-gateway), [`webfold-ai/guardfold`](https://github.com/webfold-ai/guardfold) |
| **the statistics** — the monoid, the Gram, the significance tests | [`webfold-ai/statfold`](https://github.com/webfold-ai/statfold) |
| **the product** — the extraction engine | [`webfold-ai/webfold`](https://github.com/webfold-ai/webfold) |
| **the HTTP substrate** — the small crates the API is composed of | [`Ptyktos/servelet`](https://github.com/Ptyktos/servelet) |

**The admission decisions belong in the event log.** `Switchyard::route` and `Guard::admits` are the
points where a decision is made, and that decision is written to the durable event log of
[`webfold-ai/iotadb`](https://github.com/webfold-ai/iotadb) (the iotaDB event face), so the audit trail
lives with the store rather than beside it.

**The evals are the gate.** A change is measured by `agent-evals` (or by the benchmark harness in this
repository), never by a private script:

```sh
git clone https://github.com/webfold-ai/agent-evals && cd agent-evals
cargo build --release
./target/release/agent_evals list                    # every benchmark it knows
./target/release/agent_evals run <bench> --dataset=<file>.jsonl
```

If a benchmark you need does not exist there, add it there — not in a scratch directory next to the code.

## Attribution

Extracted from the `modelfold::auto` and `opsfold` paths of the fold monorepo (Apache-2.0); the upstream
authors are credited in `LICENSE` and `NOTICE`. The split-conformal calibration, the AIMS gating and the
tier switch are Webfold AI work.

## License, security, contributing

[Apache-2.0](./LICENSE) · [`SECURITY.md`](./SECURITY.md) · [`CONTRIBUTING.md`](./CONTRIBUTING.md)

## Part of

**Webfold AI** — an Australian AI lab based in Tasmania, Australia. <https://webfold.ai>
