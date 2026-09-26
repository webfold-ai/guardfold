# Security policy

`guardfold` is the split-conformal admission guard + model-tier
switchyard. The library crate (`src/`) is **zero-deps** by design:
the only way `guard::Guard` and `switchyard::Switchyard` can be
unsafe is if you call them with adversarial inputs. The bench
(`benches/jev-as-judge/`) pulls in `hashtrinity` and `modelfold`;
those crates have their own security policies — this document
covers `guardfold` itself.

## Threat model

`guardfold`'s job is to admit-or-reject input. The threats are:

1. **Adversarial input designed to spoof the guard.** A malicious
   caller that constructs a `Sketch` with hand-picked FNV-1a
   collisions could lower the Jaccard distance to a witness. The
   guard's threshold is alpha-quantile-of-leave-one-out distances
   (Angelopoulos & Bates, arXiv:2107.07511), so a single spoof
   doesn't shift the threshold; an attacker would need to control
   enough of the witness set itself.
2. **Threshold-skip via alpha = 0 or alpha = 1000.** The `calibrate`
   constructor clamps `alpha_milli` to `(0, 1000)` and rejects the
   boundary values with `GuardError::BadAlpha`. Do not weaken the
   boundary check.
3. **Empty witness set.** `Guard::calibrate` on zero witnesses yields
   a guard that always trips. `Guard::admit` on an empty witness set
   returns `false`. These are fail-closed, not vulnerabilities, but
   callers should check `Guard::witness_count()` before assuming
   coverage.
4. **Hashing-collision DoS.** `Sketch` is a sorted unique `Vec<u32>`;
   O(N log N) in the input word count. Inputs with > 1M unique
   unigrams will be slow; consider a pre-amble skip in caller code.
5. **`Switchyard` tier escalation via crafted `Need`.** `Switchyard::route`
   filters by `tier_floor` and `tier_ceiling` before computing
   distances. A crafted `Need` cannot escalate above `tier_ceiling`
   or below `tier_floor`. There is no path to skip the floor from
   inside the request.

## Reporting a vulnerability

Email: **`security@ptyktos.com`** (Ptyktos security alias). Use the
Ptyktos PGP key for anything beyond trivially-sensitive material —
the fingerprint is in `docs/PGP-KEY.asc` (or, if not yet public,
request it via the same alias; Ptyktos will send it out-of-band).

For non-sensitive issues, open a public GitHub issue
at https://github.com/Ptyktos/guardfold/issues.

## Response targets

| Severity | First response | Triage target | Fix target |
|---|---|---|---|
| Critical (admit can be skipped, exfiltration, RCE) | 24h | 48h | 7d |
| High (DoS, info leak of witness text) | 48h | 7d | 30d |
| Medium (subtle threshold drift, missing fail-closed) | 5d | 14d | 60d |
| Low (perf regression, docs) | next release window | next release window | next release window |

These are Ptyktos-internal targets, not contractual SLAs. Critical
issues are coordinated with downstream consumers (modelfold, opsfold,
bedrock, bedrock-fix, ptyktos-agent, ai-gateway) on the security
advisor list.

## Dependency audit

The bench member (`benches/jev-as-judge/Cargo.toml`) is audited via
`cargo-deny` (config at the bench root, see `deny.toml`) on every
CI run. The library crate's own `default` feature is zero-deps
and is not auditable. The `verdict-consult` opt-in feature pulls
`hashtrinity` and `reqwest`; both are regularly patched by the
Ptyktos workspace-wide `caretaker` (the Renovate/Dependabot
equivalent, https://github.com/Ptyktos/caretaker).

## SBOM

`guardfold` does not currently publish an SBOM. The crate is
single-binary (the library) plus a single-binary benchmark; a
CycloneDX or SPDX SBOM can be generated on request by
`cargo cyclonedx --format json` from the workspace root.

## Out of scope

- The `reqwest` HTTP consult path (gated by `verdict-consult`) is
  out of `guardfold`'s own security boundary — it calls
  whatever endpoint the operator configures. Treat the consult
  endpoint as untrusted input and rate-limit.
- The bench's captured Laya / Jev outputs are operator-supplied.
  Do not feed untrusted captures into the bench without diffing
  against the committed baseline.

## License

This policy applies to `guardfold` under
[FSL-1.1-ALv2](./LICENSE). It will convert to Apache 2.0 on
2030-01-01 alongside the rest of the project.
