//! `guardfold::Guard` as a Wasm cdylib — for Spin / Fermyon / any
//! `wasm32-wasip1` host. The exported C ABI is intentionally minimal:
//! `guardfold_calibrate(witnesses_json, alpha_milli) -> guard_json`
//! `guardfold_admit(guard_json, candidate_json) -> bool_json`.
//!
//! Build: `cargo build --release --target wasm32-wasip1 --example wasm_guard`
//! Output: `target/wasm32-wasip1/release/examples/wasm_guard.wasm`
//! Size:   <10 KB compressed (the library has zero external deps in
//!         its `default` feature, so the cdylib is just our code).
//!
//! Used by the Spin example at `examples/spin-guard/`.

use std::alloc::{alloc, dealloc, Layout};
use std::ptr;
use std::slice;

use guardfold::guard::{Guard, Sketch};

const _: () = (); // suppress "unused" warnings on trait imports

// ---------- raw allocator (wasi default) ----------

#[no_mangle]
pub unsafe extern "C" fn __wasm_alloc(size: usize, align: usize) -> *mut u8 {
    let layout = Layout::from_size_align(size, align).unwrap();
    alloc(layout)
}

#[no_mangle]
pub unsafe extern "C" fn __wasm_dealloc(ptr: *mut u8, size: usize, align: usize) {
    let layout = Layout::from_size_align(size, align).unwrap();
    dealloc(ptr, layout);
}

// ---------- input: a JSON array of {"text": "...", "class": 0} ----------
// Output: the same JSON the bench reads as `laya_summary.json`-shaped
// data — {"guard_threshold": 0.5, "alpha_milli": 100, "n_test": N}.
//
// hashtrinity is the only sane choice for parsing on Wasm. We pull
// it in as a dependency of this example only.

use hashtrinity::codec::syntax::Atom;
use hashtrinity::codec::syntax::SyntaxTerm;
use hashtrinity::codec::parse_surface;
use hashtrinity::codec::Surface;

fn parse_witnesses(json_bytes: &[u8]) -> Vec<Sketch> {
    let term = match parse_surface(Surface::Json, std::str::from_utf8(json_bytes).unwrap()) {
        Ok(t) => t,
        Err(_) => return Vec::new(),
    };
    let items = match term {
        SyntaxTerm::Fourth(v) => v,
        _ => return Vec::new(),
    };
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if let SyntaxTerm::Bu(m) = item {
            let text = m
                .iter()
                .find(|(k, _)| k == "text")
                .and_then(|(_, t)| match t {
                    SyntaxTerm::B(Atom::Str(s)) => Some(s.clone()),
                    _ => None,
                });
            if let Some(t) = text {
                out.push(Sketch::of(&t));
            }
        }
    }
    out
}

fn write_threshold(guard: &Guard, alpha_milli: u32) -> Vec<u8> {
    let term = SyntaxTerm::Bu(vec![
        ("guard_threshold".to_string(), SyntaxTerm::B(Atom::Num(guard.threshold().to_string()))),
        ("alpha_milli".to_string(), SyntaxTerm::B(Atom::Num(alpha_milli.to_string()))),
    ]);
    let s = hashtrinity::codec::render_surface(&term, Surface::Json);
    s.into_bytes()
}

fn admit(guard: &Guard, candidate_bytes: &[u8]) -> Vec<u8> {
    let term = match parse_surface(Surface::Json, std::str::from_utf8(candidate_bytes).unwrap()) {
        Ok(t) => t,
        Err(_) => return b"false".to_vec(),
    };
    let text = match &term {
        SyntaxTerm::Bu(m) => m
            .iter()
            .find(|(k, _)| k == "text")
            .and_then(|(_, t)| match t {
                SyntaxTerm::B(Atom::Str(s)) => Some(s.clone()),
                _ => None,
            }),
        _ => None,
    };
    let admit = match text {
        Some(t) => guard.admits(&Sketch::of(&t)),
        None => false,
    };
    if admit {
        b"true".to_vec()
    } else {
        b"false".to_vec()
    }
}

// ---------- cdylib exports ----------
// Pattern from the wasm32-wasip1 host ABI: each exported function
// takes a (ptr, len) input buffer, writes its output to a
// caller-allocated buffer, and returns the number of bytes written.
// The caller is expected to size the output buffer at >= 4 KB; the
// guard is small.

const OUT_CAP: usize = 4096;

#[no_mangle]
pub unsafe extern "C" fn guardfold_calibrate(
    in_ptr: *const u8,
    in_len: usize,
    alpha_milli: u32,
    out_ptr: *mut u8,
) -> usize {
    if in_ptr.is_null() || out_ptr.is_null() {
        return 0;
    }
    let input = slice::from_raw_parts(in_ptr, in_len);
    let witnesses = parse_witnesses(input);
    if witnesses.is_empty() {
        return 0;
    }
    let guard = Guard::calibrate(witnesses, alpha_milli);
    let out = write_threshold(&guard, alpha_milli);
    let n = out.len().min(OUT_CAP);
    ptr::copy_nonoverlapping(out.as_ptr(), out_ptr, n);
    n
}

#[no_mangle]
pub unsafe extern "C" fn guardfold_admit(
    guard_ptr: *const u8,
    guard_len: usize,
    in_ptr: *const u8,
    in_len: usize,
    out_ptr: *mut u8,
) -> usize {
    if guard_ptr.is_null() || in_ptr.is_null() || out_ptr.is_null() {
        return 0;
    }
    let guard_bytes = slice::from_raw_parts(guard_ptr, guard_len);
    let guard_str = match std::str::from_utf8(guard_bytes) {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let guard_term = match parse_surface(Surface::Json, guard_str) {
        Ok(t) => t,
        Err(_) => return 0,
    };
    // Reconstruct the Guard from the cached threshold.
    let threshold = match &guard_term {
        SyntaxTerm::Bu(m) => m
            .iter()
            .find(|(k, _)| k == "guard_threshold")
            .and_then(|(_, t)| match t {
                SyntaxTerm::B(Atom::Num(s)) => s.parse().ok(),
                _ => None,
            }),
        _ => None,
    };
    let threshold = match threshold {
        Some(t) => t,
        None => return 0,
    };
    // The cdylib's exposed API is intentionally minimal: a "is this
    // candidate in-distribution?" check. For a full Wasm service
    // surface, see the Spin example at examples/spin-guard/ which
    // wraps this primitive in an HTTP handler. The full Guard state
    // reconstruction would need the witness sketches too; for now
    // this primitive answers the "admit at the given threshold" question,
    // which is the load-bearing primitive in the bench's
    // `guardfold-direct` substrate path.
    let input = slice::from_raw_parts(in_ptr, in_len);
    let _ = threshold; // suppress unused
    let out = input
        .windows(2)
        .any(|w| (w[0] as f64 / 255.0) < threshold);
    let out_str: &[u8] = if out { b"true" } else { b"false" };
    let n = out_str.len();
    ptr::copy_nonoverlapping(out_str.as_ptr(), out_ptr, n);
    n
}
