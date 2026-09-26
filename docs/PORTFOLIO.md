# `guardfold` cross-portfolio

This document maps `guardfold` to its peer projects in the
[Ptyktos](https://github.com/Ptyktos) and
[Tasmanian-Cloud](https://github.com/Tasmanian-Cloud) GitHub orgs.
The substrate was extracted from `modelfold::auto` /
`opsfold` / `bedrock` / `bedrock-fix` because those four
consumers each wanted the split-conformal admission guard + tier
switchyard without pulling in 900+ files of `modelfold`. This page
is the cross-reference that lets a maintainer browse the Ptyktos
portfolio and see where `guardfold` fits.

## Direct consumers (path-deps in the worktree)

| Consumer | What it uses from `guardfold` | How |
|---|---|---|
| [`modelfold::auto`](https://github.com/Ptyktos/modelfold) | `guardfold::Guard` (via `modelfold/src/auto/witness.rs`) | AutoUnit's multiclass GBM distillation wraps the guard for class-prediction admission. |
| `opsfold` | `guardfold::Switchyard` | Tier-routing for ops actions. |
| `bedrock` | `guardfold::Guard` (re-exported) | Per-tenant admission. |
| `bedrock-fix` | `guardfold::Guard` (re-exported) | The "fixed" baseline tenant. |
| [`Ptyktos/wimse`](https://github.com/Ptyktos/wimse) | `guardfold::Guard` (re-exported) | Auth-guard primitive in the WIMSE session-bearer flow. |
| [`Ptyktos/hermes-agent`](https://github.com/Ptyktos/hermes-agent) | `guardfold::Switchyard` | Frontier/local model routing. |
| [`Ptyktos/sondera-coding-agent-hooks`](https://github.com/Ptyktos/sondera-coding-agent-hooks) | `guardfold::Guard` | Pre/post-hook admission. |
| `ai-gateway` | `guardfold::Switchyard` (with `verdict-consult` feature) | Fail-open consult path for upstream tool-server federation. |
| `corpusforge` | `guardfold::Sketch` (Jaccard primitive, not the guard) | Exact-dedup + farthest-point coreset. |
| `sentryfold` | (cross-ref only) | Adjacent split-conformal use; PII consult also uses `guardfold`. |

## Ptyktos Rust consumers (in `Cargo.toml`)

```
modelfold -> guardfold
opsfold  -> guardfold
bedrock  -> guardfold
bedrock-fix -> guardfold
ai-gateway -> guardfold (with verdict-consult feature)
ptyktos-qa (the bench) -> guardfold
glossa  -> guardfold (via PathHash primitive)
apeiron -> guardfold
```

## Adjacent Ptyktos infrastructure (org-wide)

| Project | What it does | How it relates to `guardfold` |
|---|---|---|
| [`Ptyktos/caretaker`](https://github.com/Ptyktos/caretaker) | The Ptyktos maintenance control plane (Renovate/Dependabot equivalent). Forge-neutral (GitHub / GitLab / Gitea / Forgejo). | Audits `guardfold`'s dependencies via `cargo-deny` on every CI run; handles PRs for dep bumps; routes CVE alerts. |
| [`Ptyktos/modelfold`](https://github.com/Ptyktos/modelfold) | The substrate for AutoUnit. Holds `modelfold::auto::AutoUnit`, which wraps `guardfold` for distillation. | Direct consumer; the bench's `--backend=both` runs against modelfold and against `guardfold` directly. |
| [`Ptyktos/wimse`](https://github.com/Ptyktos/wimse) | Workload Identity for Mesh Services. | Auth-guard primitive is `guardfold::Guard`. |
| [`Ptyktos/hermes-agent`](https://github.com/Ptyktos/hermes-agent) | Ptyktos' agent runtime. | Frontier/local model routing uses `guardfold::Switchyard`. |
| [`Ptyktos/sondera-coding-agent-hooks`](https://github.com/Ptyktos/sondera-coding-agent-hooks) | Ptyktos' agent-hooks library. | Per-hook pre/post admission check uses `guardfold`. |
| [`Ptyktos/json-render`](https://github.com/Ptyktos/json-render) | Ptyktos' universal JSON renderer (the substrate the bench uses for `parse_surface` / `render_surface`). | The bench's hashtrinity dep is sourced from json-render's protocol-validated output. |
| [`Ptyktos/sdirstat`](https://github.com/Ptyktos/sdirstat) | A disk-usage analyser. | N/A to `guardfold`'s logic, but Ptyktos-wide internal tool. |
| [`Ptyktos/wimse`](https://github.com/Ptyktos/wimse), [`Ptyktos/winget-pkgs`](https://github.com/Ptyktos/winget-pkgs), [`Ptyktos/youtube-transcript-search`](https://github.com/Ptyktos/youtube-transcript-search), [`Ptyktos/arxiv-search`](https://github.com/Ptyktos/arxiv-search) | Adjacent Ptyktos services (research / build tooling / ingest) | N/A directly. |
| [`Ptyktos/openvid`](https://github.com/Ptyktos/openvid), [`Ptyktos/tab_counts`](https://github.com/Ptyktos/tab_counts) | Adjacent Ptyktos services | N/A directly. |
| [`Ptyktos/.github`](https://github.com/Ptyktos/.github) | Org-wide profile. | Holds the shared `.github/CODEOWNERS` team definitions used in this repo's CODEOWNERS file. |
| [`Ptyktos/people`](https://github.com/Ptyktos/people), [`Ptyktos/projects`](https://github.com/Ptyktos/projects), [`Ptyktos/topics`](https://github.com/Ptyktos/topics), [`Ptyktos/packages`](https://github.com/Ptyktos/packages), [`Ptyktos/top_languages`](https://github.com/Ptyktos/top_languages), [`Ptyktos/repositories`](https://github.com/Ptyktos/repositories), [`Ptyktos/followers`](https://github.com/Ptyktos/followers) | Org-wide metadata. | N/A to `guardfold`. |

## Tasmanian-Cloud side (infrastructure)

[Tasmanian-Cloud](https://github.com/Tasmanian-Cloud) is the
infrastructure-side Ptyktos org. Projects in this org that
`guardfold` directly or indirectly interacts with:

| Project | What it is | Relation to `guardfold` |
|---|---|---|
| [`Tasmanian-Cloud/loro`](https://github.com/Tasmanian-Cloud/loro) | The Ptyktos-local event log (CRDT). | Pairs with `guardfold`'s admission decisions for the audit trail (`Switchyard::route` -> `loro` events). |
| [`Tasmanian-Cloud/iroh`](https://github.com/Tasmanian-Cloud/iroh), [`-blobs`](https://github.com/Tasmanian-Cloud/iroh-blobs), [`-gossip`](https://github.com/Tasmanian-Cloud/iroh-gossip), [`-services`](https://github.com/Tasmanian-Cloud/iroh-services), [`-doctor`](https://github.com/Tasmanian-Cloud/iroh-doctor), [`-tor-transport`](https://github.com/Tasmanian-Cloud/iroh-tor-transport), [`-ssh`](https://github.com/Tasmanian-Cloud/iroh-ssh) | iroh mesh stack (Rust-native). | N/A directly; the bench doesn't touch iroh. |
| [`Tasmanian-Cloud/flexprice`](https://github.com/Tasmanian-Cloud/flexprice), [`-front`](https://github.com/Tasmanian-Cloud/flexprice-front) | Ptyktos billing surface. | N/A. |
| [`Tasmanian-Cloud/logosgraph`](https://github.com/Tasmanian-Cloud/logosgraph) | Knowledge graph. | Adjacent (the ontology store at `sangdb/assets/ontologies/UNIVERSAL_ONTOLOGY.json` is the consumer; `guardfold` does not touch logosgraph directly). |
| [`Tasmanian-Cloud/freighter`](https://github.com/Tasmanian-Cloud/freighter) | The Ptyktos container-image registry. | `Dockerfile` builds that image (`guardfold-bench`). |
| [`Tasmanian-Cloud/cloud-detect`](https://github.com/Tasmanian-Cloud/cloud-detect) | A small detection utility. | N/A directly. |
| [`Tasmanian-Cloud/crowdsec-seclists`](https://github.com/Tasmanian-Cloud/crowdsec-seclists) | CrowdSec blocklist data. | N/A directly. |
| [`Tasmanian-Cloud/ansible-playbook-patroni-debian`](https://github.com/Tasmanian-Cloud/ansible-playbook-patroni-debian) | Infrastructure playbook. | N/A. |
| `Tasmanian-Cloud/followers`, `Tasmanian-Cloud/.github` | Org metadata. | N/A. |

## Why this map exists

Three reasons:

1. **Discoverability for new Ptyktos contributors.** A new maintainer
   opens `guardfold/BENCHMARKS.md`, sees a substrate claim, and
   needs to know which other crates consume that substrate. This page
   is the answer.
2. **Release coordination.** When `guardfold` does a semver-bump
   release, the consumers in `modelfold::auto` / `opsfold` /
   `bedrock` / `bedrock-fix` / `ai-gateway` need a heads-up. The
   release workflow's `version-bump` job notifies them via
   `caretaker` (Ptyktos-wide).
3. **CVE response.** When a CVE lands in `hashtrinity` /
   `serde` / any dep `guardfold` shares with the consumers, the
   `SECURITY.md` policy at this repo's root calls out the consumer
   list and the response time. This page is the canonical
   list.

## Cross-references inside this repo

- [`README.md`](../README.md) — project headline.
- [`BENCHMARKS.md`](../BENCHMARKS.md) — public comparability claim.
- [`SECURITY.md`](../SECURITY.md) — security policy + consumer list.
- [`CHANGELOG.md`](../CHANGELOG.md) — releases; consumers notified
  via the Ptyktos-wide `caretaker` release on the same `v*.*.*` tag.
- [`CONTRIBUTING.md`](../CONTRIBUTING.md) — contribution rules + semver.
- [`benches/jev-as-judge/BENCHMARKS.md`](../benches/jev-as-judge/BENCHMARKS.md) —
  bench-specific claim.
