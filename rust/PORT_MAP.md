# Port map: AETHER-AI-V3

2 of 8 units have a Rust port; no original changed since it was recorded.

## Ports

| Unit | Crate | In Rust | Kept in the original | Cases | Last diff | Original |
| --- | --- | --- | --- | ---: | ---: | --- |
| `src/analytics/` | `rust/analytics-rs` | `calculateTradeMetrics`, `createEmptyMetrics` | - | 218 | 218/218 | unchanged |
| `src/llm/` | `rust/llm-rs` | `generateDeterministicInsight` | `AetherLLMEngine`, `detectWebGPU` | 251 | 251/251 | unchanged |

## Not ported yet

In the order `analyze` suggests.

| Unit | Lines | Exports | Readiness |
| --- | ---: | ---: | ---: |
| `src/storage/` | 74 | 9 | 97 |
| `src/data/` | 332 | 0 | 100 |
| `src/types/` | 108 | 0 | 98 |
| `src/App.tsx` | 323 | 0 | 83 |
| `src/main.tsx` | 9 | 0 | 100 |
| `src/components/` | 2563 | 0 | 5 |

Regenerate with `rust-anything map --write`. Commit this file: when the original changes upstream, the next map marks every port whose recording it outdated.
