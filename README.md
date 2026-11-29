# `guardfold`

> **Preview build.** Research code, not published to crates.io (`publish = false`), no stability, compatibility or support guarantee, results not peer reviewed.

> Split-conformal admission guard + model-tier switchyard. Zero dependencies by default.

`guardfold` is an admission boundary: it decides, per input, whether the input is close enough to a
witness set to be answered by a fast path, and which model tier should answer it. It was extracted from a
larger crate so that consumers could use the guard and the switchyard without pulling in the rest.

## What is in the box

| Item | Public surface | What it does |
|---|---|---|
| `guardfold` (lib) | `guard::Guard`, `guard::Sketch`, `switchyard::Switchyard` | The split-conformal admission guard and the LRU-cached model-tier router built on it |
| `guardfold::verdict_consult` (feature `verdict-consult`) | `verdict_consult` | An optional, fail-open HTTP consult with a self-hosted decision service. It can raise a tier floor; it never lowers one |
| `guardfold::pii_consult` (feature `pii-consult`) | `pii_consult` | The same shape, against a self-hosted PII-redaction service |
| `jev-as-judge-bench` (in `benches/`) | `benches/jev-as-judge/` | A **SYNTHETIC** comparability harness (its own workspace; see below) |

The library is **zero-dependency in `default`**: `wirefold` and `reqwest` are pulled in only by the two
optional consult features.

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

The guarantee, stated as in `src/guard.rs`: *if* a future input is exchangeable with the witnesses it is
admitted with probability at least `1 - alpha`. It is **not** an out-of-distribution detector.

## Build

```sh
cargo build --release
cargo test --release
```

The library depends only on the optional git dependency `webfold-ai/wirefold` (feature-gated). The bench in
`benches/jev-as-judge/` is a separate workspace and additionally depends on `webfold-ai/modelfold`; it is not
needed to build or test the library.

## The bench and its numbers

`benches/jev-as-judge/` reproduces the *shape* of a published judge-comparison setup on **SYNTHETIC**,
hand-written splits (a few dozen rows each; no external dataset is redistributed), comparing the guard with
a closed-form baseline and with captured outputs of third-party systems. It is a regression harness, not a
claim: **no accuracy or comparison numbers are stated in this README.** The result files in that directory
(`report.md`, `pareto.md`, `swot.md`, ...) are generated outputs on synthetic data, have no confidence
intervals, and no claim row with a receipt, a control and a same-data baseline backs them. The comparisons
against named third-party systems are not endorsements, evaluations or fair benchmarks of those systems.
See [`BENCHMARKS.md`](./BENCHMARKS.md).

## Licence and attribution

Apache-2.0, see [LICENSE](LICENSE) and [NOTICE](NOTICE). The guard is a re-implementation of a published
split-conformal admission design; sources, priors and anything unverified are in
[ATTRIBUTION.md](ATTRIBUTION.md) and [CLEANROOM.md](CLEANROOM.md). Security reports: [SECURITY.md](SECURITY.md). Contributing:
[CONTRIBUTING.md](CONTRIBUTING.md).

*Not legal advice. Lifted-code and licence findings need counsel review.*
