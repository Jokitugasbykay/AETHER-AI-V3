# Rust migration plan: AETHER-AI-V3 (TypeScript/JavaScript)

1 package, 9 source files (3160 lines), 3 test files, 9 UI files, grouped into 8 units.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 5 | 0 | 0 | 3 |

## Start here

Best first ports: safe to port (readiness) and worth porting (loops and string work, tests, size).

| # | Unit | Lines | Priority | Readiness | Tests | Bridge | Main risks |
| ---: | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `src/analytics/` | 221 | 75 | 95 | 3 | wasm-bindgen | Insertion-ordered maps and object keys (2); Number semantics (23); Clock and random numbers (2) |
| 2 | `src/storage/` | 58 | 64 | 98 | 0 | wasm-bindgen | Exceptions (7); JSON round-trips (2) |
| 3 | `src/llm/` | 295 | 64 | 75 | 1 | wasm-bindgen | String offsets and slicing (1); Async and promises (8); Callback-shaped APIs (5) |

### `src/analytics/`

221 lines in 1 file, wave 1, priority 75, readiness 95, bridge **wasm-bindgen**.

- 3 test files import it directly.
- Portable code: wasm-bindgen keeps it running in browsers and Node. It needs the wasm32-unknown-unknown target and wasm-bindgen; `bridge --kind napi` runs with what Node already has.
- Insertion-ordered maps and object keys x2: `src/analytics/engine.ts:36`, `src/analytics/engine.ts:37`
- Number semantics x23: `src/analytics/engine.ts:124`, `src/analytics/engine.ts:125`, `src/analytics/engine.ts:126`
- Clock and random numbers x2: `src/analytics/engine.ts:54`, `src/analytics/engine.ts:237`

### `src/storage/`

58 lines in 1 file, wave 2, priority 64, readiness 98, bridge **wasm-bindgen**.

- Portable code: wasm-bindgen keeps it running in browsers and Node. It needs the wasm32-unknown-unknown target and wasm-bindgen; `bridge --kind napi` runs with what Node already has.
- Exceptions x7: `src/storage/localStorage.ts:11`, `src/storage/localStorage.ts:19`, `src/storage/localStorage.ts:27`
- JSON round-trips x2: `src/storage/localStorage.ts:46`, `src/storage/localStorage.ts:54`

### `src/llm/`

295 lines in 4 files, wave 1, priority 64, readiness 75, bridge **wasm-bindgen**.

- 1 npm dependencies not in the crate table: check them by hand.
- 1 test file imports it directly.
- Portable code: wasm-bindgen keeps it running in browsers and Node. It needs the wasm32-unknown-unknown target and wasm-bindgen; `bridge --kind napi` runs with what Node already has.
- String offsets and slicing x1: `src/llm/engine.ts:105`
- Async and promises x8: `src/llm/engine.ts:10`, `src/llm/engine.ts:20`, `src/llm/engine.ts:41`
- Callback-shaped APIs x5: `src/llm/engine.ts:12`, `src/llm/engine.ts:51`, `src/llm/engine.ts:52`
- Number semantics x24: `src/llm/fallback.ts:30`, `src/llm/fallback.ts:36`, `src/llm/fallback.ts:42`
- Exceptions x3: `src/llm/engine.ts:62`, `src/llm/webgpu.ts:26`, `src/llm/webgpu.ts:37`

## Order by package

Packages come after the workspace packages they use. Inside a package, port by wave: a unit's imports are in earlier waves.

### 1. aether-ai-v3 (`.`, portable, 3 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `src/types/` | ready | 107 | 98 | wasm-bindgen | - |
| 1 | `src/data/` | ready | 332 | 100 | wasm-bindgen | - |
| 1 | `src/analytics/` | ready | 221 | 95 | wasm-bindgen | Insertion-ordered maps and object keys (2); Number semantics (23) |
| 1 | `src/llm/` | ready | 295 | 75 | wasm-bindgen | String offsets and slicing (1); Async and promises (8) |
| 1 | `src/components/` | keep | 1898 | 34 | keep | String offsets and slicing (2); Callback-shaped APIs (15) |
| 2 | `src/storage/` | ready | 58 | 98 | wasm-bindgen | Exceptions (7); JSON round-trips (2) |
| 3 | `src/App.tsx` | keep | 240 | 88 | keep | Async and promises (6); Clock and random numbers (8) |
| 4 | `src/main.tsx` | keep | 9 | 100 | keep | - |

## npm dependencies

| Package | Units | Rust | Fit | Note |
| --- | ---: | --- | --- | --- |
| `@mlc-ai/web-llm` | 1 | ? | unknown |  |

## Risk guide

- **String offsets and slicing** (High): JS indexes strings in UTF-16 code units, Rust in UTF-8 bytes. Offsets that cross the boundary must be converted, or non-ASCII text gets wrong ranges silently.
- **Insertion-ordered maps and object keys** (Medium): JS Map, Set and object keys keep insertion order. `HashMap` does not: use `indexmap` wherever order reaches output. With serde_json's `preserve_order`, `Map::remove` swaps the last key into the hole: use `shift_remove` for JS `delete`. Sort with `js::sort` when a comparator can return NaN: the order then depends on V8's algorithm.
- **Exceptions** (Low): Thrown errors become `Result`. Errors crossing the bridge must map back to the same JS error shape.
- **Async and promises** (Medium): Promises become futures. Bridge with napi-rs `async fn` or `wasm-bindgen-futures`, or keep the async shell in JS and port the sync core.
- **Callback-shaped APIs** (Medium): Function-typed parameters and methods cross the bridge on every call. Keep boundaries coarse: pass data in, get data out.
- **Number semantics** (Low): JS numbers are f64; bitwise ops truncate to i32; parseInt is lenient. Pick Rust integer types deliberately. Printing differs: `${n}` gives `1e+21`, `1e-7` and `0` for -0 where Rust's `{}` does not, so use `js::number_to_string`. `Math.round` rounds halves up (-2.5 gives -2), Rust's `round` away from zero: use `js::math_round`. `toFixed` rounds exact halves up ((2.5).toFixed(0) is "3"), Rust's `{:.0}` to even.
- **JSON round-trips** (Low): JSON.stringify key order and number formatting must match `serde_json` output if the result is user-visible.
- **Clock and random numbers** (Low): Results that depend on the time or on random numbers differ on every run, so a plain recording cannot pin them down. Record with `record --pin-clock` (TS/JS with the napi bridge, Python): `Date.now()`, `new Date()` and `Math.random` (`time.time`, `datetime.now` and `random`) then return fixed values during record, diff and gate, and the port reads the same ones from `src/port/pinned.rs` (`now_ms()`, `random()`, a documented mulberry32). Or pass the time and the seed in as parameters.

## Whole app

Shape: **library**.

| Entry point | Kind | Found from |
| --- | --- | --- |
| aether-ai-v3: `.` | library | no main and no server: the package's public API |

### Every dependency

| Dependency | Declared | Used by | Rust | Fit | Note |
| --- | --- | --- | --- | --- | --- |
| `@mlc-ai/web-llm` | yes | 1 | ? | unknown |  |
| `lucide-react` | yes | 1 | ? | unknown |  |
| `react-dom` | yes | 1 | ? | unknown |  |
| `react` | yes | 0 | ? | unknown |  |

### Pieces, in port order

- wave 0: `src/types/` (107 lines)
- wave 1: `src/analytics/` (221 lines)
- wave 1: `src/data/` (332 lines)
- wave 1: `src/llm/` (295 lines)
- wave 2: `src/storage/` (58 lines)

### Decisions for the user

**D1** (shape): The app is a library, entered through aether-ai-v3 (.). Port every entry point, in that shape?

> Yes: the Rust crate's public API becomes the library's front door

**D2** (keep src/App.tsx): src/App.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D3** (keep src/components/): src/components/ stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D4** (keep src/main.tsx): src/main.tsx stays in the source language (UI code: keep in the original language). What replaces it in the Rust app, or does it stay outside?

> Keep it outside the Rust app, behind the front door, and decide its replacement once the rest is Rust

**D5** (dependency @mlc-ai/web-llm): Which crate replaces @mlc-ai/web-llm (used by 1 unit)?

> Research it against primary sources into rust/research/@mlc-ai-web-llm.md before porting what uses it

**D6** (dependency lucide-react): Which crate replaces lucide-react (used by 1 unit)?

> Research it against primary sources into rust/research/lucide-react.md before porting what uses it

**D7** (dependency react-dom): Which crate replaces react-dom (used by 1 unit)?

> Research it against primary sources into rust/research/react-dom.md before porting what uses it

**D8** (dependency react): Which crate replaces react (declared, no unit imports it)?

> Research it against primary sources into rust/research/react.md before porting what uses it

