# Security policy — `jev-as-judge-bench`

The bench is a read-only harness: it ingests captured decisions
from `splits/<name>/{laya,jev,...}_outputs.jsonl`, runs them
through the same comparability scoring, and emits reports. The
bench itself does not call out to any network.

This document covers only the bench member. The library crate's
policy is at [`/SECURITY.md`](../../SECURITY.md). Bench-side
threats are narrower because the bench surface is narrower.

## Threat model

1. **Captured JSONL tampering.** If a malicious operator edits
   `splits/<name>/laya_outputs.jsonl` to claim higher accuracy,
   the drift detector against `report.json` baseline won't fire
   (drift is per-split on AutoUnit, not on Laya). Mitigations:
   bench artefacts are committed to git, so any tampering is in
   the audit log; CI pins them via the `Pin new baseline` step.
2. **Hashtrinity parse crash.** `parse_surface(Surface::Json,…)`
   errors on malformed input rather than panicking. The bench
   surfaces those as a per-row error in the report (the report
   counts 0 admitted for that case). No DoS possible from a
   malformed input.
3. **File-system write races.** The bench opens files in
   `splits/<name>/` for reading only. Writes go to the bench
   dir (`report.md`, `cases.ndjson`, etc.). Concurrent runs
   could overwrite each other; the README and CI config call
   this out and recommend `--target-dir` separate benches per
   worker. (Not yet a CLI flag; tracked under `// TODO`.)
4. **`--baseline PATH` is a read.** The bench never writes to the
   baseline path. A path the bench doesn't have read access to
   will fail with a clear "no such file" error before any data is
   loaded.

## Out of scope

- The `scripts/capture_jev.py` and `scripts/capture_laya.py`
  scripts DO call out to a network when their respective
  environment variables (`TYPESAFE_API_KEY`, `HF_TOKEN`) are set.
  They are operator-side tooling, not the bench binary. Their
  security profile is whatever their network call surface
  provides; the bench does not inherit their risk.
- The Docker image is built without `latest` tag pinning. Operators
  who consume the image should pin to a specific SHA-256.

## Reporting a vulnerability

Same as the parent `guardfold/` repo: **`security@ptyktos.com`**.
Use the PGP key in `/docs/PGP-KEY.asc` (or request via the same
alias if it's not yet public).

## License

[FSL-1.1-ALv2](../../LICENSE). Same as the parent project.
