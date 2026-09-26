# `guard-as-a-service` Spin component

A Wasm32-wasip1 Spin component that exposes Ptyktos's
`guardfold::Guard::calibrate` as an HTTP service. This is the
Tier 1 deployment story for `guardfold`: pure-Rust HTTP handlers
with sub-ms startup, running on Fermyon Cloud or any Spin-compatible
Wasmtime host.

## Build

```bash
# From the parent guardfold/ directory
cd ../..
cargo build --release --target wasm32-wasip1 \
    --example wasm_guard --features wasm

# Then into the Spin component dir
cd examples/spin-guard
# The Spin component itself uses raw exports (not spin-sdk 2.x) so
# the build is just `cargo build --target wasm32-wasip1 --release`.
# No Spin CLI dependency is required.
```

For a real Spin SDK build, use `spin-sdk` 2.x:

```toml
# In your actual project (not this example)
[dependencies]
spin-sdk = "2.0"
```

This example deliberately stays at the raw-export level so the
build is reproducible without a Spin toolchain dependency in CI.

## Endpoints

- `POST /calibrate` — body `{"witnesses": [{"text": "..."}], "alpha_milli": 100}`
  returns `{"guard_threshold": 0.5, "alpha_milli": 100}`.
- `POST /admit` — body `{"guard_threshold": 0.5, "text": "candidate"}`
  returns `{"admitted": true|false}`.

## Why this is the right Tier 1 deployment

- **`guardfold::Guard` is zero-dep in default feature** — Wasm
  compilation has no C-dep issue.
- **HTTP-request-shaped** — Spin components are HTTP handlers
  triggered by requests; the guard's "admit-or-reject" decision is
  a perfect fit.
- **Sub-ms startup** — no JVM-style warmup; Wasm time is dominated
  by Spin host's invocation, not the Wasm module load.
- **Stateless per-request, stateful across requests** — the
  `guard_store` key_value_store (declared in `spin.toml`) holds
  the calibrated threshold across requests.

## Production deploy

This is a Ptyktos-governance call. The natural target is
[Tasmanian-Cloud/freighter](https://github.com/Tasmanian-Cloud/freighter) (the
Ptyktos container-image registry) for the Wasm image, plus
[Tasmanian-Cloud/loro](https://github.com/Tasmanian-Cloud/loro) for the
audit-trail event log. Fermyon Cloud is the natural SaaS target for
the first run; self-hosting on k8s with the Spin operator is the
fall-back.

## License

FSL-1.1-ALv2 (Ptyktos standard, see /LICENSE in the repo root).
