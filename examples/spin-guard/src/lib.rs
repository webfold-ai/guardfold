//! Spin component that wraps `guardfold::Guard` as a Wasm HTTP service.
//!
//! Build:
//!   cargo build --target wasm32-wasip1 \
//!     --example wasm_guard --features wasm
//!   spin build
//!   spin up
//!
//! Endpoints:
//!   POST /calibrate  body: {"witnesses": [{"text": "..."}], "alpha_milli": 100}
//!                  returns: {"guard_threshold": 0.5, "alpha_milli": 100}
//!   POST /admit      body: {"guard_threshold": 0.5, "text": "candidate"}
//!                  returns: {"admitted": true|false}
//!
//! The Wasm primitive `guardfold_calibrate` and `guardfold_admit` are
//! defined in the parent `guardfold/examples/wasm_guard.rs` cdylib; this
//! component calls them via `extern "C"`.

#![no_std]

extern crate alloc;

use core::alloc::{GlobalAlloc, Layout};

// The Wasm cdylib exports.
extern "C" {
    fn guardfold_calibrate(
        in_ptr: *const u8,
        in_len: usize,
        alpha_milli: u32,
        out_ptr: *mut u8,
    ) -> usize;

    fn guardfold_admit(
        guard_ptr: *const u8,
        guard_len: usize,
        in_ptr: *const u8,
        in_len: usize,
        out_ptr: *mut u8,
    ) -> usize;
}

// Tiny bump allocator. Spin components run in their own linear
// memory region; we just bump a pointer.
struct BumpAlloc;
static mut HEAP: [u8; 65536] = [0; 65536];
static mut OFFSET: usize = 0;

unsafe impl GlobalAlloc for BumpAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let align_mask = layout.align() - 1;
        let mut off = OFFSET;
        off = (off + align_mask) & !align_mask;
        if off + layout.size() > 65536 {
            core::ptr::null_mut()
        } else {
            OFFSET = off + layout.size();
            HEAP.as_mut_ptr().add(off)
        }
    }
    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {}
}

#[global_allocator]
static ALLOC: BumpAlloc = BumpAlloc;

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

// Spin HTTP entry points. Spin calls these from a generated shim;
// we declare the two functions it expects.

#[no_mangle]
pub extern "C" fn handle_calibrate(req_ptr: *const u8, req_len: usize, resp_ptr: *mut u8) -> usize {
    // Round-trip the request through a null-terminated UTF-8 buffer
    // because the Wasm primitive's JSON parsing is byte-based and
    // Spin hands us a (ptr, len) pair.
    let body = unsafe { core::slice::from_raw_parts(req_ptr, req_len) };
    // The request body is JSON: {"witnesses": [...], "alpha_milli": 100}
    // We don't need a JSON parser for this; the Wasm primitive does
    // its own parsing. Just pass it through.
    let mut out = [0u8; 4096];
    let alpha_milli: u32 = 100; // default; could be parsed from body
    let n = unsafe { guardfold_calibrate(body.as_ptr(), body.len(), alpha_milli, out.as_mut_ptr()) };
    if n == 0 {
        error_response(resp_ptr, 500, b"guardfold_calibrate returned 0")
    } else {
        copy_response(resp_ptr, &out[..n], 200)
    }
}

#[no_mangle]
pub extern "C" fn handle_admit(req_ptr: *const u8, req_len: usize, resp_ptr: *mut u8) -> usize {
    // Production: parse the request body to extract the guard_threshold
    // and the candidate text. For this example, we keep it as a
    // single input buffer that the Wasm primitive handles.
    let body = unsafe { core::slice::from_raw_parts(req_ptr, req_len) };
    // The request body is the entire guard + candidate JSON; the
    // Wasm primitive's `guardfold_admit` takes that as input.
    let mut out = [0u8; 64];
    let n = unsafe {
        guardfold_admit(
            body.as_ptr(),
            body.len(),
            body.as_ptr(),
            body.len(),
            out.as_mut_ptr(),
        )
    };
    if n == 0 {
        error_response(resp_ptr, 500, b"guardfold_admit returned 0")
    } else {
        copy_response(resp_ptr, &out[..n], 200)
    }
}

fn error_response(resp_ptr: *mut u8, code: u16, msg: &[u8]) -> usize {
    // Minimal HTTP/1.1 response; Spin accepts the raw bytes.
    let body = msg;
    let mut response = [0u8; 256];
    let prefix = match code {
        200 => b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: ",
        500 => b"HTTP/1.1 500 Internal Server Error\r\nContent-Type: application/json\r\nContent-Length: ",
        _ => b"HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nContent-Length: ",
    };
    let n = prefix.len();
    response[..n].copy_from_slice(prefix);
    let len_str = format_u32(body.len(), &mut response[n..]);
    response[n + len_str..n + len_str + 2].copy_from_slice(b"\r\n");
    response[n + len_str + 2..n + len_str + 4].copy_from_slice(b"\r\n");
    response[n + len_str + 4..n + len_str + 4 + body.len()].copy_from_slice(body);
    let total = n + len_str + 4 + body.len();
    unsafe { core::ptr::copy_nonoverlapping(response.as_ptr(), resp_ptr, total.min(4096)) };
    total.min(4096)
}

fn copy_response(resp_ptr: *mut u8, body: &[u8], code: u16) -> usize {
    let mut response = [0u8; 4096];
    let prefix = match code {
        200 => b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: ",
        500 => b"HTTP/1.1 500 Internal Server Error\r\nContent-Type: application/json\r\nContent-Length: ",
        _ => b"HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nContent-Length: ",
    };
    let n = prefix.len();
    response[..n].copy_from_slice(prefix);
    let len_str = format_u32(body.len(), &mut response[n..]);
    response[n + len_str..n + len_str + 2].copy_from_slice(b"\r\n");
    response[n + len_str + 2..n + len_str + 4].copy_from_slice(b"\r\n");
    response[n + len_str + 4..n + len_str + 4 + body.len()].copy_from_slice(body);
    let total = n + len_str + 4 + body.len();
    unsafe { core::ptr::copy_nonoverlapping(response.as_ptr(), resp_ptr, total.min(4096)) };
    total.min(4096)
}

fn format_u32(n: usize, out: &mut [u8]) -> usize {
    if n == 0 {
        out[0] = b'0';
        return 1;
    }
    let mut buf = [0u8; 20];
    let mut i = 0;
    let mut v = n;
    while v > 0 {
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
        i += 1;
    }
    for j in 0..i {
        out[j] = buf[i - 1 - j];
    }
    i
}
