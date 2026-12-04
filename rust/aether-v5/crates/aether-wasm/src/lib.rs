use std::cell::RefCell;
use aether_cognition::AetherCognitiveEngine;
use aether_core::{DomainId, NlgStrategy, ThinkingBudget};
use aether_domains::{TradeEntry, evaluate_trades_deterministic};
use aether_neural::genesis::{MAX_ARTIFACT_BYTES, Stream};
use serde::Deserialize;

thread_local! {
    static ENGINE: RefCell<Option<AetherCognitiveEngine>> = const { RefCell::new(None) };
    static LAST_RESPONSE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static GENESIS_INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static GENESIS_STREAM: RefCell<Option<Stream>> = const { RefCell::new(None) };
}

/// Single staging buffer. Write exactly `len` bytes before the next Genesis call.
#[unsafe(no_mangle)]
pub extern "C" fn genesis_input(len: usize) -> *mut u8 {
    if len == 0 || len > MAX_ARTIFACT_BYTES {
        return std::ptr::null_mut();
    }
    GENESIS_INPUT.with(|buffer| {
        let mut buffer = buffer.borrow_mut();
        buffer.clear();
        buffer.resize(len, 0);
        buffer.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn genesis_load() -> i32 {
    let bytes = GENESIS_INPUT.with(|buffer| std::mem::take(&mut *buffer.borrow_mut()));
    let ok = ENGINE.with(|engine| {
        engine.borrow_mut().as_mut().is_some_and(|engine| engine.load_genesis(&bytes).is_ok())
    });
    if ok {
        GENESIS_STREAM.with(|stream| *stream.borrow_mut() = None);
        0
    } else {
        -1
    }
}

/// Unverified token stream for offline evaluation. Use v5_process_json for verified replies.
#[unsafe(no_mangle)]
pub extern "C" fn genesis_start_raw(limit: usize) -> i32 {
    let bytes = GENESIS_INPUT.with(|buffer| std::mem::take(&mut *buffer.borrow_mut()));
    let mut next = None;
    if bytes.len() <= 4096 && (1..=64).contains(&limit) && let Ok(prompt) = std::str::from_utf8(&bytes) {
        next = ENGINE.with(|engine| {
            engine.borrow().as_ref()?.genesis.as_ref().map(|model| model.start(prompt, limit))
        });
    }
    let status = if next.is_some() { 0 } else { -1 };
    GENESIS_STREAM.with(|stream| *stream.borrow_mut() = next);
    status
}

/// Pack ephemeral token bytes as (pointer << 32) | length. Zero ends the stream.
#[unsafe(no_mangle)]
pub extern "C" fn genesis_next_raw() -> u64 {
    GENESIS_STREAM.with(|stream| {
        let mut stream = stream.borrow_mut();
        ENGINE.with(|engine| {
            let engine = engine.borrow();
            let Some(model) = engine.as_ref().and_then(|core| core.genesis.as_ref()) else { return 0; };
            let Some(token) = stream.as_mut().and_then(|state| model.next_token(state)) else {
                *stream = None;
                return 0;
            };
            LAST_RESPONSE.with(|response| {
                let mut response = response.borrow_mut();
                response.clear();
                response.extend_from_slice(model.piece(token));
                ((response.as_ptr() as u64) << 32) | response.len() as u64
            })
        })
    })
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
    #[serde(default = "default_adaptive")]
    adaptive_budget: bool,
    #[serde(default = "default_nlg")]
    nlg_strategy: NlgStrategy,
    trades: Option<Vec<TradeEntry>>,
    initial_capital: Option<f64>,
}

fn default_budget() -> ThinkingBudget {
    ThinkingBudget::Standard
}

fn default_adaptive() -> bool {
    true
}

fn default_nlg() -> NlgStrategy {
    NlgStrategy::HybridConstrained
}

#[unsafe(no_mangle)]
pub extern "C" fn v5_alloc(len: usize) -> *mut u8 {
    if len == 0 {
        return std::ptr::null_mut();
    }
    let mut buf = Vec::<u8>::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// Frees a buffer previously allocated via `v5_alloc(len)`.
///
/// # Safety
/// Caller must ensure `(ptr, len)` came from a matching `v5_alloc(len)` call and has not yet been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v5_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    unsafe {
        drop(Vec::from_raw_parts(ptr, 0, len));
    }
}

/// Loads & verifies `.aeth` INT8 encoder checkpoint (`0` = ok, `-1` = invalid/tampered checksum).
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
            GENESIS_STREAM.with(|stream| *stream.borrow_mut() = None);
            0
        }
        Err(_) => -1,
    }
}

/// Loads & verifies `.aethd` INT8 Compact GRU Language Decoder (`0` = ok, `-1` = invalid/tampered/no engine).
///
/// # Safety
/// Caller must ensure `ptr` is null or points to `len` readable bytes in WASM linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v5_load_decoder_bytes(ptr: *const u8, len: usize) -> i32 {
    if ptr.is_null() || len == 0 {
        return -1;
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    ENGINE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(engine) = guard.as_mut() else {
            return -1;
        };
        if engine.load_verified_decoder(slice).is_ok() {
            0
        } else {
            -1
        }
    })
}

/// Returns active model provenance manifest JSON as packed `(ptr << 32) | len`.
#[unsafe(no_mangle)]
pub extern "C" fn v5_provenance_json() -> u64 {
    let out_bytes = ENGINE.with(|cell| {
        let guard = cell.borrow();
        let Some(engine) = guard.as_ref() else {
            return br#"{"error":"model not loaded"}"#.to_vec();
        };
        serde_json::to_vec(&engine.neural.provenance_manifest())
            .unwrap_or_else(|_| br#"{"error":"serialize_failed"}"#.to_vec())
    });
    LAST_RESPONSE.with(|buf| {
        let mut b = buf.borrow_mut();
        *b = out_bytes;
        ((b.as_ptr() as u64) << 32) | (b.len() as u64)
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WasmResetRequest {
    domain: DomainId,
    user_id: String,
    session_id: String,
}

/// Resets an isolated `(domain, user_id, session_id)` session inside WASM memory (`0` = ok, `-1` = bad input).
///
/// # Safety
/// Caller must ensure `ptr` is null or points to `len` readable UTF-8 JSON bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v5_reset_session(ptr: *const u8, len: usize) -> i32 {
    if ptr.is_null() || len == 0 {
        return -1;
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    let Ok(req) = serde_json::from_slice::<WasmResetRequest>(slice) else {
        return -1;
    };
    ENGINE.with(|cell| {
        let mut guard = cell.borrow_mut();
        if let Some(engine) = guard.as_mut() {
            engine.reset_session(req.domain, &req.user_id, &req.session_id);
            0
        } else {
            -1
        }
    })
}

/// Runs V5.2 cognitive inference, returning packed `(ptr << 32) | len` into static response buffer.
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
        let resp = engine.think_and_respond_with_options(
            req.domain,
            &req.user_id,
            &req.session_id,
            &req.message,
            req.budget,
            req.adaptive_budget,
            req.nlg_strategy,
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
            assert_eq!(super::v5_load_decoder_bytes(std::ptr::null(), 0), -1);
            let p = super::v5_alloc(64);
            assert!(!p.is_null());
            super::v5_free(p, 64);
        }
    }
}
