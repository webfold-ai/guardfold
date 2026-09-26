# Bench cross-portfolio

This document is the bench-scoped equivalent of
[`/docs/PORTFOLIO.md`](../../../docs/PORTFOLIO.md). It maps the
bench's consumers and adjacents in the
[Ptyktos](https://github.com/Ptyktos) and
[Tasmanian-Cloud](https://github.com/Tasmanian-Cloud) orgs.

## Direct consumers (path-deps)

The bench's `Cargo.toml` lists these path-deps:

| Path-dep | Why | What changes when the dep bumps |
|---|---|---|
| `../../../modelfold` | Substrate — provides `modelfold::auto::AutoUnit` (closed-form GBM distillation). | Drift detector checks `--baseline report.json`; bumps break the captured numbers. |
| `../..` (= the `guardfold/` parent) | The headline substrate — `guardfold::Guard::calibrate`. | guardfold-direct numbers move with the substrate. |
| `hashtrinity` (git ref) | The I/O codec — `parse_surface` / `render_surface`. | Protocol-level breaking changes invalidate `split JSONL` and `cases.ndjson` captures. |

## What this bench measures against

| Comparator | Where it comes from | Captured by |
|---|---|---|
| `modelfold::auto::AutoUnit` | The modelfold crate's GBM distillation layer. | Runs in-process. |
| `guardfold::Guard::calibrate` direct | The bare split-conformal guard, no GBM. | Runs in-process. |
| `NandhaKishorM/laya` | A publicly-hosted RLCD System 1 decision model. | `scripts/capture_laya.py` (HuggingFace `convaiinnovations/laya` EN checkpoint). |
| `TypeSafe/Jev` | TypeSafe AI's RLCD-Jev (paid API). | `scripts/capture_jev.py` (when `TYPESAFE_API_KEY` is set; publish-only fallback to arXiv:2609.26550 §4 Table 2 otherwise). |
| `HarnessRouter/SystemOneHarness` | The companion open-source harness project. | Static SWOT comparison (`swot.{md,json}`). |

## Ptyktos ecosystem

- [`Ptyktos/guardfold`](https://github.com/Ptyktos/guardfold) — the
  substrate the bench is in.
- [`Ptyktos/modelfold`](https://github.com/Ptyktos/modelfold) — the
  AutoUnit host (consumed via `../../../modelfold`).
- [`Ptyktos/wimse`](https://github.com/Ptyktos/wimse),
  [`Ptyktos/hermes-agent`](https://github.com/Ptyktos/hermes-agent),
  [`Ptyktos/sondera-coding-agent-hooks`](https://github.com/Ptyktos/sondera-coding-agent-hooks) —
  other Ptyktos consumers of `guardfold` (see
  [`/docs/PORTFOLIO.md`](../../../docs/PORTFOLIO.md) for the full list).
- [`Ptyktos/caretaker`](https://github.com/Ptyktos/caretaker) —
  Ptyktos' maintenance control plane. Audits the bench's deps
  on every CI run; routes dep-bump PRs.
- [`Ptyktos/json-render`](https://github.com/Ptyktos/json-render) —
  the I/O protocol the bench uses via `hashtrinity`.

## Tasmanian-Cloud side (infrastructure)

The bench's Docker image is built and published through
[`Tasmanian-Cloud/freighter`](https://github.com/Tasmanian-Cloud/freighter) (the
Ptyktos container-image registry). Audit-trail pairs with
[`Tasmanian-Cloud/loro`](https://github.com/Tasmanian-Cloud/loro) for the
CRDT event log of admission decisions.

## Local references

- [`/docs/PORTFOLIO.md`](../../../docs/PORTFOLIO.md) — the parent
  cross-portfolio map (full consumer + adjacent list).
- [`/BENCHMARKS.md`](../../../BENCHMARKS.md) — the public-claim doc.
- [`/README.md`](../../../README.md) — the substrate's headline.
