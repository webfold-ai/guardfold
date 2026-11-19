# `guardfold`

> Split-conformal admission guard + model-tier switchyard. Zero
> dependencies by default. Ptyktos substrate.

`guardfold` was extracted from `modelfold::auto` / `opsfold` /
`bedrock` / `bedrock-fix` precisely because those four consumers
each wanted the split-conformal admission guard + tier switchyard
without pulling in 900+ files of `modelfold`. This crate is the
deduplicated, dependency-clean extraction (the four consumers now
re-export `guardfold` instead of drifting apart).

License: [Apache-2.0](./LICENSE). The same license is in use across the Ptyktos
ecosystem: `sangsec`, `webfold`, `bedrock-fix`, `ptyktos-qa`,
`glossa`, `apeiron`.

## Crates

| Crate | Purpose | Public surface |
|---|---|---|
| `guardfold` (lib) | The library | `guard::Guard`, `guard::Sketch`, `switchyard::Switchyard` |
| `jev-as-judge-bench` (bin, in `benches/`) | Comparability harness against TypeSafe/Jev and Laya | `benches/jev-as-judge/` |

## Run the library

```rust
use guardfold::guard::{Guard, Sketch};

let witnesses: Vec<Sketch> = text_inputs
    .iter()
    .map(|t| Sketch::of(t))
    .collect();
let guard = Guard::calibrate(witnesses, 100); // alpha = 100 milli

let candidate = Sketch::of("your input text");
if guard.admits(&candidate) {
    // proceed
} else {
    // deopt / escalate
}
```

The `switchyard::Switchyard` is a small LRU-cached model-tier router
built on top of `guard::Guard`. See `src/switchyard.rs` for the
worked example and tier ordering rules.

## Run the bench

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

`guardfold` is one project in the broader Ptyktos portfolio:

- [`Ptyktos/modelfold`](https://github.com/Ptyktos/modelfold) — the
  consumer that wraps `guardfold::Guard` in a multiclass GBM
  distillation (AutoUnit). Path-dep on `guardfold` for the
  `benches/jev-as-judge/` substrate.
- [`Ptyktos/wimse`](https://github.com/Ptyktos/wimse) — Workload
  Identity for Mesh Services; uses `guardfold` for the auth-guard
  primitive in its session-bearer flow.
- [`Ptyktos/hermes-agent`](https://github.com/Ptyktos/hermes-agent) —
  Ptyktos' agent runtime; uses `guardfold::Switchyard` for
  frontier/local model routing decisions.
- [`Ptyktos/sondera-coding-agent-hooks`](https://github.com/Ptyktos/sondera-coding-agent-hooks) —
  Ptyktos' agent-hooks library; uses `guardfold` for the
  per-hook pre/post admission check.
- [`Ptyktos/caretaker`](https://github.com/Ptyktos/caretaker) —
  the Ptyktos maintenance control plane (Renovate/Dependabot
  equivalent). Audits this crate's dependencies on every CI run.
- [`Tasmanian-Cloud/loro`](https://github.com/Tasmanian-Cloud/loro) —
  the Ptyktos-local event log; pairs with `guardfold`'s admission
  decisions for the audit trail (Tasmanian Cloud is the
  infrastructure side of the Ptyktos org).

See [`docs/PORTFOLIO.md`](./docs/PORTFOLIO.md) for the full
cross-reference.

## Development

```bash
git clone https://github.com/Ptyktos/guardfold.git
cd guardfold
cargo build --release
cargo test --release
```

CI is at `.github/workflows/jev-as-judge-bench.yml` and pins a
`report.json` baseline on every green run. Drift tolerance is
`5pp` per-class F1 by default; `--drift-tolerance F` overrides.

`cargo-deny` runs against the bench member's `deny.toml` on every CI
run. The library crate is zero-deps in `default` and is not
auditable.

## License

[Apache-2.0](./LICENSE). The standard Ptyktos license. See
[`SECURITY.md`](./SECURITY.md) for the security policy and
[`CONTRIBUTING.md`](./CONTRIBUTING.md) for contribution rules.

<!-- webfold-release:start -->
## What this is

**Guardfold** is the safety plane: conformal admission control over folded representations, so out-of-distribution and adversarial inputs are rejected with a calibrated bound instead of a cosine threshold.

## Quick start

```bash
cargo run --release --example admission_eval  # conformal admission benchmark
```

## Status

Merged on `main`: the AIMS conformal gating benchmark and its audit trail.

## Reproducing the published numbers

The MLCommons atlas, the fleet benchmark, and the pre-print's tables are reproduced by the
`webfold-ai/peregrine` package (private during the release window): one setup script, one test runner,
and a setup guide that names the dataset, the hardware tiers, and the expected values per tier.
Numbers quoted here are measured outputs of merged `main` commits, not projections.

## Upstream and attribution

Extracted from `modelfold::auto` / `opsfold` of the **fold monorepo** (Ptyktos, Apache-2.0)
— the upstream authors are credited in `LICENSE`/`NOTICE`. The split-conformal
calibration, the AIMS gating and the tier switch are Ptyktos work.

## Authors and attribution

- **Lucas 'Paperboy' Rose-Winters** — creator of `apeiron` and the machine-proof framework whose Gram identities the conformal gate is built on; his work inspired and underpins this crate.
- **Clay Townsend** — co-author of the pre-print and of the conformal-gating analysis.
- **Clay Townsend** and **Liam Lloyd** — core of the pre-print and of the benchmark narrative.
- **Webfold AI** (Launceston, Tasmania, Australia) — platform integration, production services,
  release engineering, and the business framing.

## License

See `LICENSE` in this repository. Third-party datasets and models keep their own terms; the
reproduction guide names each one and where its licence applies.

## Part of

**Webfold AI** — an Australian AI lab based in Tasmania, Australia. <https://webfold.ai>
<!-- webfold-release:end -->

## Where the rest of the stack lives

This repository is one part of the Webfold stack. The parts you need are **not** here:

| what | where |
|---|---|
| **the evals** — one binary, 101 benchmarks, closed-form scoring, zero model calls in the judging path | [`webfold-ai/agent-evals`](https://github.com/webfold-ai/agent-evals) |
| **the gates** — the caretakers that refuse work (policy, provenance, scope) | [`Ptyktos/caretaker`](https://github.com/Ptyktos/caretaker) |
| **the store** — the substrate; new storage code belongs here | [`Ptyktos/sangdb`](https://github.com/Ptyktos/sangdb), [`webfold-ai/iotadb`](https://github.com/webfold-ai/iotadb) |
| **the training** — the distributed fleet and the Gram/RidgeFold shards | [`webfold-ai/webtrainer`](https://github.com/webfold-ai/webtrainer) |
| **the models** — the model crates and the checkpoint format | [`webfold-ai/modelfold`](https://github.com/webfold-ai/modelfold), [`Ptyktos/seed-format`](https://github.com/Ptyktos/seed-format) |
| **the serving** — the engine, the gateway and the admission guard | [`webfold-ai/peregrine-ng`](https://github.com/webfold-ai/peregrine-ng), [`webfold-ai/ai-gateway`](https://github.com/webfold-ai/ai-gateway), [`webfold-ai/guardfold`](https://github.com/webfold-ai/guardfold) |
| **the statistics** — the monoid, the Gram, the significance tests | [`Ptyktos/statfold`](https://github.com/Ptyktos/statfold) |
| **the product** — the engine, the API and the console | [`webfold-ai/webfold`](https://github.com/webfold-ai/webfold), [`webfold-ai/webfold-saas-api`](https://github.com/webfold-ai/webfold-saas-api), [`Ptyktos/ptyktos-webgui`](https://github.com/Ptyktos/ptyktos-webgui) |
| **the agent** — the coding agent the harness adapters are written for | [`Ptyktos/ptyktos-coding-agent`](https://github.com/Ptyktos/ptyktos-coding-agent) |

**The evals are the gate.** A change is measured by `agent-evals` (or by the benchmark
harness in this repository), never by a private script:

```sh
git clone https://github.com/webfold-ai/agent-evals && cd agent-evals
cargo build --release
./target/release/agent_evals list                    # every benchmark it knows
./target/release/agent_evals run <bench> --dataset=<file>.jsonl
```

If a benchmark you need does not exist there, add it there — not in a scratch
directory next to the code.
