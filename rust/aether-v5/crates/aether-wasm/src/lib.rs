use std::cell::RefCell;
use aether_cognition::AetherCognitiveEngine;
use aether_core::{DomainId, ThinkingBudget};
use aether_domains::{TradeEntry, evaluate_trades_deterministic};
use serde::Deserialize;

thread_local! {
    static ENGINE: RefCell<Option<AetherCognitiveEngine>> = const { RefCell::new(None) };
    static LAST_RESPONSE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WasmRequest {
    domain: DomainId,
    user_id: String,
    session_id: String,
    message: String,
    #[serde(default = "default_budget")]
    budget: ThinkingBudget,
    trades: Option<Vec<TradeEntry>>,
    initial_capital: Option<f64>,
}

fn default_budget() -> ThinkingBudget {
    ThinkingBudget::Standard
}

#[unsafe(no_mangle)]
pub extern "C" fn v5_alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// Loads & verifies `.aeth` INT8 model checkpoint (`0` = ok, `-1` = invalid/tampered checksum).
///
/// # Safety
/// Caller must ensure `ptr` is null or points to `len` readable bytes in WASM linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v5_load_model_bytes(ptr: *const u8, len: usize) -> i32 {
    if ptr.is_null() || len == 0 {
        return -1;
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    match AetherCognitiveEngine::from_verified_artifact(slice) {
        Ok(engine) => {
            ENGINE.with(|cell| *cell.borrow_mut() = Some(engine));
            0
        }
        Err(_) => -1,
    }
}

/// Runs V5 cognitive inference, returning packed `(ptr << 32) | len` into static response buffer.
///
/// # Safety
/// Caller must ensure `ptr` is null or points to `len` readable UTF-8 JSON bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v5_process_json(ptr: *const u8, len: usize) -> u64 {
    if ptr.is_null() || len == 0 {
        return 0;
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    let Ok(req) = serde_json::from_slice::<WasmRequest>(slice) else {
        return 0;
    };

    let trade_rep = req
        .trades
        .as_ref()
        .map(|ts| evaluate_trades_deterministic(ts, req.initial_capital.unwrap_or(10_000.0)));

    let out_bytes = ENGINE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(engine) = guard.as_mut() else {
            return br#"{"error":"model not loaded"}"#.to_vec();
        };
        let resp = engine.think_and_respond(
            req.domain,
            &req.user_id,
            &req.session_id,
            &req.message,
            req.budget,
            trade_rep.as_ref(),
        );
        serde_json::to_vec(&resp).unwrap_or_else(|_| br#"{"error":"serialize_failed"}"#.to_vec())
    });

    LAST_RESPONSE.with(|buf| {
        let mut b = buf.borrow_mut();
        *b = out_bytes;
        let out_ptr = b.as_ptr() as u64;
        let out_len = b.len() as u64;
        (out_ptr << 32) | out_len
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn wasm_crate_compiles_cleanly() {
        unsafe {
            assert_eq!(super::v5_load_model_bytes(std::ptr::null(), 0), -1);
        }
    }
}
