//! `guardfold` — the split-conformal admission guard and the model-tier switchyard built on it,
//! extracted as their own primitive.
//!
//! This pair was hand-copied, byte-for-byte, into several consumers of `modelfold`
//! (`modelfold::auto`, `opsfold` and the ops crates) because none of them wanted to pull in all
//! of `modelfold` (900+ files) just for a ~1,250-line, zero-dependency pair of modules.
//! `guard.rs`'s own module doc already named the target ("guardfold ... as its own primitive") —
//! this crate is that extraction, finally done: one real dependency, and the consumers re-export
//! it instead of drifting apart.
//!
//! Zero external dependencies, by design — the whole point is a crate light enough that pulling
//! it in is never the reason someone reaches for a hand-copy instead.

pub mod guard;
#[cfg(feature = "pii-consult")]
pub mod pii_consult;
pub mod switchyard;
#[cfg(feature = "verdict-consult")]
pub mod verdict_consult;
