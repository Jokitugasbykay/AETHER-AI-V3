# Port map: AETHER-AI-V3

2 of 8 units have a Rust port; no original changed since it was recorded.

## Ports

| Unit | Crate | In Rust | Kept in the original | Cases | Last diff | Original |
| --- | --- | --- | --- | ---: | ---: | --- |
| `src/analytics/` | `rust/analytics-rs` | `calculateTradeMetrics`, `createEmptyMetrics` | - | 218 | 218/218 | unchanged |
| `src/llm/` | `rust/llm-rs` | `generateDeterministicInsight` | `AetherLLMEngine`, `detectWebGPU` | 240 | 240/240 | unchanged |

## Not ported yet

In the order `analyze` suggests.

| Unit | Lines | Exports | Readiness |
| --- | ---: | ---: | ---: |
| `src/storage/` | 58 | 7 | 98 |
| `src/data/` | 332 | 0 | 100 |
| `src/types/` | 107 | 0 | 98 |
| `src/App.tsx` | 248 | 0 | 88 |
| `src/main.tsx` | 9 | 0 | 100 |
| `src/components/` | 1974 | 0 | 31 |

Regenerate with `rust-anything map --write`. Commit this file: when the original changes upstream, the next map marks every port whose recording it outdated.
