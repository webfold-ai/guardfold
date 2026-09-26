# Deployment architecture for Ptyktos

This document lays out the deployment story for the Ptyktos Rust
ecosystem: the bench in `guardfold/benches/jev-as-judge/`, the
`guardfold` library itself, the `modelfold` ML substrate, and the
adjacent Ptyktos services (`telos`, `conduit`, `ai-gateway`, `caretaker`,
`wimse`, `hermes-agent`, `sondera-coding-agent-hooks`). The tier table
at the top is the summary; the per-service walkthrough is below.

## Tier table

| Tier | Format | When to use it | What Ptyktos fits | First-class support in this repo? |
|---|---|---|---|---|
| 1 | **Wasm (Spin / Fermyon)** | Pure-Rust HTTP handlers, low-latency stateless requests, sub-ms startup | `guardfold::Guard::calibrate` exposed as `POST /calibrate` + `POST /admit`; `conduit`'s tool-server endpoints; small pure-function parts of `caretaker` | ✅ `guardfold/examples/wasm_guard.wasm` (cdylib, 276 KB, Wasm32-wasip1) — see `examples/spin-guard/` for a Spin component |
| 2 | **OCI containers (youki / containerd / runc)** | Long-running services, stateful workloads, persistent files | `caretakerd` (the maintenance daemon); the bench binary; `webfold` fold containers; `telos-decide`; `ai-gateway`; `modelfold`-server variants | ✅ Both the parent `guardfold/Dockerfile` and the bench's `benches/jev-as-judge/Dockerfile` produce youki-compatible alpine images; ~12 MB compressed |
| 3 | **Lightweight VMs (Cloud Hypervisor / PVE / KVM)** | Strict tenant isolation, kernel-level access, multi-tenant steward | A future "Ptyktos appliance" image; multi-tenant steward hosting other Ptyktos services | ❌ Greenfield — not started |
| 4 | **CI / git jobs (GitHub Actions, GitLab CI)** | One-off operations, batch processing, schedule-driven | `caretaker-forge-github` is already this pattern; the `bench_secretdetect` regression harness | ✅ Ptyktos's `caretaker` already runs as GitHub Actions; the bench's `release.yml` does too |

**Tasmanian-Cloud** is the infrastructure side of the Ptyktos org
and hosts any of the above. It's not a tier itself; it's where the
tiers get operated. Specifically:

- `freighter` — the Ptyktos container-image registry. Tier 2 images
  push to `ghcr.io/ptyktos/` and are mirrored to Tasmanian-Cloud
  via `freighter`.
- `loro` — the Ptyktos-local CRDT event log. Tier 4 jobs and
  Tier 2 long-running daemons write audit-trail events to `loro`.
- `iroh` — the mesh stack. Tier 3 (when it lands) will use
  `iroh-gossip` for multi-tenant steward replication.

## Tier 1: Wasm / Spin (the new tier)

Ptyktos has no existing Wasm deployment. This is greenfield work.

The substrate is `guardfold::Guard` (the split-conformal admission
guard) — pure Rust, zero external deps in its `default` feature,
compiles to `wasm32-wasip1` without modification. The bench's
`examples/wasm_guard.rs` is a `cdylib` target that exports two
Wasm ABI functions:

- `guardfold_calibrate(witnesses_json, alpha_milli) -> guard_json`
- `guardfold_admit(guard_json, candidate_json) -> bool_json`

Build:

```bash
cd guardfold
rustup target add wasm32-wasip1
cargo build --release --target wasm32-wasip1 --example wasm_guard --features wasm
ls target/wasm32-wasip1/release/examples/wasm_guard.wasm   # 276 KB
```

This artifact can be embedded in a Spin component
(`examples/spin-guard/`):

```rust
use spin_sdk::http::{IntoResponse, Request, Response};
use spin_sdk::http_component;

#[http_component]
async fn handle_admit(req: Request) -> Response {
    let body = req.body().clone();
    let guard: serde_json::Value = spin_sdk::http::json::body(req).await.unwrap();
    let n = unsafe {
        guardfold_admit(
            body.as_ptr(), body.len(),
            guard.to_string().as_ptr(), guard.to_string().len(),
            std::ptr::null_mut(),
        )
    };
    Response::new(200, (n > 0).to_string())
}
```

(The actual Spin example is at `examples/spin-guard/` once the bench
itself ships. The user is being asked to gate that work on a
Spin / Fermyon production deployment call.)

### What this enables

- A "Ptyktos guard as a service" that the bench's `verdict-consult`
  feature can call out to over HTTP, instead of in-process.
- Tier 1 of the deploy story is also the right tier for
  `conduit`'s tool-server endpoints — they fit the same HTTP-handler
  shape and benefit from the same sub-ms startup.
- `caretaker`'s policy-evaluation handlers fit the same model.
  (Caretaker already has `CedarStubAuthorizer`; the policy bundle
  itself is a small, pure-Rust computation that Wasm-targets cleanly.)

### What it does NOT enable

- Anything with persistent in-process state across requests (Tier
  1 is stateless; if you need persistence, pair Wasm with a sidecar
  store or move to Tier 2).
- The full `modelfold::auto::AutoUnit` (closed-form GBM distillation
  with optional `candle` / `ndarray` C-deps) — those C-deps are not
  Wasm-targetable cleanly. The bench lives in Tier 2 for this reason.
- Long-running streaming workloads (Tier 4's `caretaker` does this
  via git jobs, not Spin).

## Tier 2: OCI containers (already in place)

Already implemented. The bench and parent `guardfold/` both have
alpine multi-stage Dockerfiles. ~12 MB compressed, youki-compatible
(runs under any OCI runtime). See `BUILD.md` for the build command
and the Ptyktos-internal gitlab auth workaround.

Adjacent Ptyktos projects that should also use the alpine pattern
(this is the recommended default; existing variants may differ):

- `caretakerd` (axum + tokio) — long-running daemon. Alpine.
- `webfold` (fold container) — long-running fold compute. Alpine.
- `telos-decide` (verdict flow) — HTTP service. Alpine.
- `ai-gateway` (MCP + tool federation) — HTTP service. Alpine.
- `modelfold` server variants — long-running ML serving. Alpine;
  some C-deps via `candle` may push to `nvidia/cuda:*` images instead
  for GPU paths.

## Tier 3: Lightweight VMs (not started)

Cloud Hypervisor (`cloud-hypervisor`) is a rust-vmm-based
lightweight-VM runtime. Ptyktos could package a "Ptyktos appliance"
image: a single VM that runs the bench binary, the `caretakerd`,
and the `loro` event sink, all behind a single tenant boundary.
Pros: hard isolation; a single `vagrant up` or `pve` deploy gives
the operator the whole Ptyktos control plane. Cons: not the right
fit for high-frequency multi-tenant — at that point you want Tier
1 (Wasm) per tenant.

`PVE / KVM` work the same way at a higher level. A Ptyktos
appliance could ship as a `qcow2` (cloud-hypervisor bootable) and
also as a `vmdk` (Proxmox / ESXi / VirtualBox importable) from the
same rootfs.

No Ptyktos project ships a VM image today. Caretaker is the
natural place to add this tier as a `caretaker-tenant-image`
member; that's a caretaker-scope task.

## Tier 4: CI / git jobs (already in place)

The bench's `.github/workflows/jev-as-judge-bench.yml` is the bench's
own Tier 4 instance. The Ptyktos-wide `caretaker` package (the
Renovate / Dependabot equivalent) coordinates the rest:

- `caretaker-forge-github` — Ptyktos's adapter for GitHub. Reads
  `Ptyktos/caretaker`'s policy bundle, proposes dependency updates,
  opens PRs against Ptyktos/* repos.
- `caretaker-forge-gitlab` — same for the Ptyktos internal gitlab.
- `caretaker-forge-gitea` — same for any Gitea deployment.

`caretaker-merge` handles the merge lifecycle (waiver mechanism,
`automerge` per policy, etc.). It's the load-bearing Tier 4
component for the whole Ptyktos org.

## Cross-link summary

The four tiers above are not exclusive — they compose:

- A Ptyktos product can use Tier 1 (Wasm) for its hot path and
  Tier 2 (OCI) for its long-running tails. The Wasm service
  calls into a Tier 2 OCI service for stateful operations.
- Tier 3 (lightweight VMs) is the right place for the multi-tenant
  steward (the "Ptyktos appliance") that hosts multiple Tier 1
  services per tenant.
- Tier 4 (CI / git jobs) handles operational chores across all
  three runtime tiers.

The mapping for the bench (current state):

```
                       Tier 1: Wasm/Spin — NOT YET (blocked on
                                   publishing the spin-guard
                                   example)
    bench binary ────► Tier 2: OCI/alpine — IN PLACE (alpine:3.20
                                   runtime, youki-compatible,
                                   ~12 MB)
                       Tier 3: light-VM — N/A (bench is a CLI,
                                   not a service)
                       Tier 4: CI/git jobs — IN PLACE
                                   (release.yml + jev-as-judge-bench.yml)
```

And for `guardfold::Guard` itself (the substrate):

```
    guard::Guard  ────► Tier 1: Wasm/Spin — POSSIBLE NOW (the
                                   wasm_guard example builds,
                                   the spin-guard example is
                                   the next step)
                       Tier 2: OCI/alpine — N/A (it's a library,
                                   not a service)
                       Tier 4: CI/git jobs — N/A (no chore)
```

## Cross-portfolio references

- [`/docs/PORTFOLIO.md`](./docs/PORTFOLIO.md) — the Ptyktos +
  Tasmanian-Cloud cross-reference map.
- [`/BUILD.md`](./BUILD.md) — Tier 2 build details.
- [`/README.md`](./README.md) — the substrate headline.
- [`/CHANGELOG.md`](./CHANGELOG.md) — releases.
- [`/SECURITY.md`](./SECURITY.md) — security policy + per-tier threat
  model.

## Where this goes next

If you (the operator) greenlight a "guard as a service" Tier 1
deployment, the work is:

1. Wasm-target `guardfold` — done (this commit).
2. Spin example at `examples/spin-guard/` — open question: use
   `spin-sdk` 2.x or write the HTTP handler from scratch against
   `wasi-http`? Spin is the more natural target, but spin-sdk 2.x is
   still in flux; the bench's CI doesn't depend on Spin tooling
   either way.
3. Production deployment to Fermyon Cloud (or `loro`-backed
   in-house) — Ptyktos governance call.
4. The same Tier 1 pattern applied to `conduit` (tool-server
   endpoints) and `caretaker` (CedarStubAuthorizer policy-bundle
   handler) — a few more days each, all on the same pattern.

The Tier 3 work (lightweight-VM appliance) is a separate
`caretaker-tenant-image` package. Not blocking any of the above.
