# Clean-room status (maintainers' statement, not independently verified)

Public wording: **implemented from the public design documents and paper, without copying upstream source
(maintainers' statement)** — **OWNER-STATED and UNVERIFIED**. Unlike a cross-language reimplementation, this one is
**the same language (Rust) as the upstream**, so a language change gives no separation argument.

*Not legal advice.*

## Prior work reimplemented

| prior work | language | licence | URL | what |
|---|---|---|---|---|
| RightNow-AI/auto, runtime guard (ADR-0007 to ADR-0014; paper "Auto: The AGI Compiler", arXiv:2607.04542) | Rust | Apache-2.0 (LICENSE file observed, no NOTICE file) | https://github.com/RightNow-AI/auto (`crates/auto-runtime/src/guard.rs`) | the split-conformal admission rule: leave-one-out Jaccard nonconformity over a hashed sketch, `k = ceil((n+1)(1-alpha))` threshold |

`src/guard.rs` says it is "restood from" that design and that the Jaccard sketch "matches Auto's v0/v1 guard
exactly". The sketch implemented here is a word-shingle FNV-1a set, documented as a deliberate deviation from
upstream's char-trigram sketch.

## What the implementers read (owner-stated, UNVERIFIED)

The ADRs and paper cited in the header; whether the upstream Rust source was read is not recorded.

## Verification performed for this audit

A line-level comparison of `src/guard.rs` (408 lines) against upstream `crates/auto-runtime/src/guard.rs` at its
default branch (shallow clone, 2003 lines): of 210 distinct lines longer than 25 characters in this repository's
file, **4** also occur in the upstream file, all generic Rust idioms (`if self.witnesses.is_empty() {`,
`let (mut i, mut j) = (0usize, 0usize);`, `pub fn alpha_milli(&self) -> u32 {`,
`std::cmp::Ordering::Equal => {`). No comment text, error string or data table was shared. Upstream tests
(`tests/guard_conformal.rs`, `tests/guard_embedding.rs`) were not compared. Result: **no evidence of copied
source in `guard.rs`**; this is not proof of independence.

`src/pii_consult.rs` and `src/verdict_consult.rs` are ports from in-house repositories (see ATTRIBUTION.md), not
from third parties. Apache-2.0 attribution to RightNow-AI/auto is carried in `NOTICE` and `ATTRIBUTION.md` as a
precaution.
