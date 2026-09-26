# `guardfold`

> Split-conformal admission guard + model-tier switchyard. Zero
> dependencies by default. Ptyktos substrate.

`guardfold` was extracted from `modelfold::auto` / `opsfold` /
`bedrock` / `bedrock-fix` precisely because those four consumers
each wanted the split-conformal admission guard + tier switchyard
without pulling in 900+ files of `modelfold`. This crate is the
deduplicated, dependency-clean extraction (the four consumers now
re-export `guardfold` instead of drifting apart).

License: [FSL-1.1-ALv2](./LICENSE) (Functional Source License,
Version 1.1, ALv2 Future License). Converts to Apache 2.0 on
2030-01-01. The same license is in use across the Ptyktos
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

## Build Docker image

Ptyktos convention is **alpine** (rust:1.96-alpine builder,
alpine:3.20 runtime, ~12MB final image). The build context needs
a named `modelfold` for the bench's path-dep:

```bash
docker buildx build \
    --build-context modelfold=/path/to/modelfold \
    -t guardfold-bench:latest .
```

See [`BUILD.md`](./BUILD.md) for the Ptyktos-internal gitlab auth
workaround (the bench's `hashtrinity` dep is at
`https://gitlab.tas.twn.network/twn/ptyktos/hashtrinity.git`; the
public `rust:alpine` image does not carry the credentials).

CI is at `.github/workflows/jev-as-judge-bench.yml` and pins a
`report.json` baseline on every green run. Drift tolerance is
`5pp` per-class F1 by default; `--drift-tolerance F` overrides.

`cargo-deny` runs against the bench member's `deny.toml` on every CI
run. The library crate is zero-deps in `default` and is not
auditable.

## License

[FSL-1.1-ALv2](./LICENSE). The standard Ptyktos license. See
[`SECURITY.md`](./SECURITY.md) for the security policy and
[`CONTRIBUTING.md`](./CONTRIBUTING.md) for contribution rules.
