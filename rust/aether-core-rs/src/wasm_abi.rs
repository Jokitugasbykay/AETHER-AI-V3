use crate::memory::IsolatedMemoryStore;
use crate::process_message_core;
use crate::types::ProcessRequest;
use std::alloc::{Layout, alloc as sys_alloc, dealloc as sys_dealloc};
use std::cell::RefCell;

thread_local! {
    static GLOBAL_STORE: RefCell<IsolatedMemoryStore> = RefCell::new(IsolatedMemoryStore::default());
}

fn pack_ptr_len(ptr: u32, len: u32) -> u64 {
    ((ptr as u64) << 32) | (len as u64)
}

fn alloc_output_bytes(bytes: &[u8]) -> u64 {
    let len = bytes.len();
    if len == 0 {
        return 0;
    }
    let ptr = wasm_alloc(len as u32);
    if ptr == 0 {
        return 0;
    }
    // SAFETY: `ptr` was just allocated with capacity `len` in WASM linear memory and is valid for writes.
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr as *mut u8, len);
    }
    pack_ptr_len(ptr, len as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn wasm_alloc(size: u32) -> u32 {
    if size == 0 {
        return 0;
    }
    let Ok(layout) = Layout::from_size_align(size as usize, 8) else {
        return 0;
    };
    // SAFETY: `layout` has non-zero size and power-of-two alignment.
    let ptr = unsafe { sys_alloc(layout) };
    ptr as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn wasm_dealloc(ptr: u32, size: u32) {
    if ptr == 0 || size == 0 {
        return;
    }
    if let Ok(layout) = Layout::from_size_align(size as usize, 8) {
        // SAFETY: `ptr` and `size` match an earlier `wasm_alloc` allocation with 8-byte alignment.
        unsafe {
            sys_dealloc(ptr as *mut u8, layout);
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn aether_process_json(ptr: u32, len: u32) -> u64 {
    if ptr == 0 || len == 0 {
        return 0;
    }
    // SAFETY: Host JS wrote `len` UTF-8 bytes into the buffer allocated via `wasm_alloc`.
    let slice = unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) };
    let Ok(input_str) = std::str::from_utf8(slice) else {
        return alloc_output_bytes(br#"{"error":"invalid_utf8"}"#);
    };
    let Ok(req) = serde_json::from_str::<ProcessRequest>(input_str) else {
        return alloc_output_bytes(br#"{"error":"invalid_request_json"}"#);
    };
    let resp = GLOBAL_STORE.with(|cell| {
        let mut store = cell.borrow_mut();
        process_message_core(&req, &mut store)
    });
    match serde_json::to_vec(&resp) {
        Ok(bytes) => alloc_output_bytes(&bytes),
        Err(_) => alloc_output_bytes(br#"{"error":"serialize_failed"}"#),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn aether_reset_session(ptr: u32, len: u32) {
    if ptr == 0 || len == 0 {
        return;
    }
    // SAFETY: Host JS wrote `len` UTF-8 bytes of `sessionId` into buffer from `wasm_alloc`.
    let slice = unsafe { std::str::from_utf8(std::slice::from_raw_parts(ptr as *const u8, len as usize)) };
    if let Ok(sid) = slice {
        GLOBAL_STORE.with(|cell| {
            cell.borrow_mut().delete(sid);
        });
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn aether_session_count() -> u32 {
    GLOBAL_STORE.with(|cell| cell.borrow().session_count() as u32)
}
