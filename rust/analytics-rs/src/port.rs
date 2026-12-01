//! The Rust port of `src/analytics/`.
//!
//! Deterministic trading analytics computation matching `src/analytics/engine.ts`.

#![forbid(unsafe_code)]

mod pinned;

use crate::js;
use indexmap::IndexMap;
use serde_json::{Map, Value, json};

pub const DEFAULT_INITIAL_CAPITAL: f64 = 10000.0;

#[derive(Clone, Default)]
struct Bucket {
    count: usize,
    wins: usize,
    pnl: f64,
}

#[derive(Clone)]
enum JsVal {
    Raw(Value),
    Num(f64),
    Str(String),
}

enum JsPrim {
    Num(f64),
    Str(String),
}

fn round2(x: f64) -> f64 {
    js::math_round(x * 100.0) / 100.0
}

fn is_js_falsy(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Bool(b) => !b,
        Value::String(s) => s.is_empty(),
        Value::Number(_) => js::as_number(v).is_some_and(|n| n == 0.0 || n.is_nan()),
        Value::Object(_) => {
            if js::is_undefined(v) {
                true
            } else if let Some(n) = js::as_number(v) {
                n == 0.0 || n.is_nan()
            } else {
                false
            }
        }
        Value::Array(_) => false,
    }
}

fn value_to_js_string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => if *b { "true" } else { "false" }.into(),
        Value::String(s) => s.clone(),
        Value::Number(_) => js::number_to_string(js::as_number(v).unwrap_or(f64::NAN)),
        Value::Array(items) => items
            .iter()
            .map(|item| {
                if item.is_null() || js::is_undefined(item) {
                    String::new()
                } else {
                    value_to_js_string(item)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => {
            if js::is_undefined(v) {
                "undefined".into()
            } else if let Some(n) = js::as_number(v) {
                js::number_to_string(n)
            } else if let Some(units) = js::string_units(v) {
                String::from_utf16_lossy(&units)
            } else {
                "[object Object]".into()
            }
        }
    }
}

fn str_to_number(s: &str) -> f64 {
    let t = s.trim();
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        _ => t.parse::<f64>().unwrap_or(f64::NAN),
    }
}

fn value_to_number(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Number(_) => js::as_number(v).unwrap_or(f64::NAN),
        Value::String(s) => str_to_number(s),
        Value::Array(_) => str_to_number(&value_to_js_string(v)),
        Value::Object(_) => {
            if js::is_undefined(v) {
                f64::NAN
            } else {
                js::as_number(v).unwrap_or(f64::NAN)
            }
        }
    }
}

impl JsVal {
    fn to_prim(&self) -> JsPrim {
        match self {
            Self::Num(n) => JsPrim::Num(*n),
            Self::Str(s) => JsPrim::Str(s.clone()),
            Self::Raw(v) => match v {
                Value::Null => JsPrim::Num(0.0),
                Value::Bool(b) => JsPrim::Num(if *b { 1.0 } else { 0.0 }),
                Value::Number(_) => JsPrim::Num(js::as_number(v).unwrap_or(f64::NAN)),
                Value::String(s) => JsPrim::Str(s.clone()),
                Value::Array(_) => JsPrim::Str(value_to_js_string(v)),
                Value::Object(_) => {
                    if js::is_undefined(v) {
                        JsPrim::Num(f64::NAN)
                    } else if let Some(n) = js::as_number(v) {
                        JsPrim::Num(n)
                    } else {
                        JsPrim::Str(value_to_js_string(v))
                    }
                }
            },
        }
    }

    fn to_number(&self) -> f64 {
        match self {
            Self::Num(n) => *n,
            Self::Str(s) => str_to_number(s),
            Self::Raw(v) => value_to_number(v),
        }
    }

    fn add_num(&self, rhs: f64) -> Self {
        match self.to_prim() {
            JsPrim::Num(n) => Self::Num(n + rhs),
            JsPrim::Str(s) => Self::Str(format!("{s}{}", js::number_to_string(rhs))),
        }
    }

    fn gt(&self, other: &Self) -> bool {
        match (self.to_prim(), other.to_prim()) {
            (JsPrim::Str(a), JsPrim::Str(b)) => a.encode_utf16().gt(b.encode_utf16()),
            _ => self.to_number() > other.to_number(),
        }
    }
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = (y - era * 400) as u64;
    let m = u64::from(month);
    let d = u64::from(day);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

fn format_iso_utc(ms_f: f64) -> String {
    let ms_total = ms_f.trunc() as i64;
    let days = ms_total.div_euclid(86_400_000);
    let rem = ms_total.rem_euclid(86_400_000) as u64;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);
    let hour = rem / 3_600_000;
    let min = (rem % 3_600_000) / 60_000;
    let sec = (rem % 60_000) / 1000;
    let ms = rem % 1000;
    format!("{year:04}-{m:02}-{d:02}T{hour:02}:{min:02}:{sec:02}.{ms:03}Z")
}

fn parse_iso_timestamp_ms(s: &str) -> f64 {
    let b = s.as_bytes();
    if b.len() < 10 || b[4] != b'-' || b[7] != b'-' {
        return f64::NAN;
    }
    let (Ok(year), Ok(month), Ok(day)) = (
        s[0..4].parse::<i64>(),
        s[5..7].parse::<u32>(),
        s[8..10].parse::<u32>(),
    ) else {
        return f64::NAN;
    };
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return f64::NAN;
    }
    let day_ms = days_from_civil(year, month, day) * 86_400_000;
    if b.len() == 10 {
        return day_ms as f64;
    }
    if b[10] != b'T' && b[10] != b't' && b[10] != b' ' {
        return f64::NAN;
    }
    let rest = &s[11..];
    if rest.len() < 5 || rest.as_bytes()[2] != b':' {
        return f64::NAN;
    }
    let (Ok(hour), Ok(min)) = (rest[0..2].parse::<i64>(), rest[3..5].parse::<i64>()) else {
        return f64::NAN;
    };
    let mut idx = 5usize;
    let mut sec = 0i64;
    let mut ms = 0i64;
    if rest.as_bytes().get(idx) == Some(&b':') {
        if rest.len() < idx + 3 {
            return f64::NAN;
        }
        let Ok(parsed_sec) = rest[idx + 1..idx + 3].parse::<i64>() else {
            return f64::NAN;
        };
        sec = parsed_sec;
        idx += 3;
        if rest.as_bytes().get(idx) == Some(&b'.') {
            idx += 1;
            let start = idx;
            while idx < rest.len() && rest.as_bytes()[idx].is_ascii_digit() {
                idx += 1;
            }
            if idx == start {
                return f64::NAN;
            }
            let frac = &rest[start..idx];
            let mut scaled = 0i64;
            for i in 0..3 {
                let digit = frac.as_bytes().get(i).map_or(0, |c| i64::from(c - b'0'));
                scaled = scaled * 10 + digit;
            }
            ms = scaled;
        }
    }
    let tz = &rest[idx..];
    let tz_offset_ms = if tz.is_empty() || tz == "Z" || tz == "z" {
        0i64
    } else if (tz.starts_with('+') || tz.starts_with('-'))
        && tz.len() == 6
        && tz.as_bytes()[3] == b':'
    {
        let (Ok(th), Ok(tm)) = (tz[1..3].parse::<i64>(), tz[4..6].parse::<i64>()) else {
            return f64::NAN;
        };
        let sign = if tz.starts_with('-') { -1 } else { 1 };
        sign * (th * 60 + tm) * 60_000
    } else {
        return f64::NAN;
    };
    (day_ms + (hour * 3600 + min * 60 + sec) * 1000 + ms - tz_offset_ms) as f64
}

fn trade_timestamp_ms(trade: &Value) -> f64 {
    let Some(ts) = trade.as_object().and_then(|o| o.get("timestamp")) else {
        return f64::NAN;
    };
    match ts {
        Value::String(s) => parse_iso_timestamp_ms(s),
        _ => js::as_number(ts).unwrap_or(f64::NAN),
    }
}

fn resolve_initial_capital(initial_capital: Value) -> Value {
    if js::is_undefined(&initial_capital) {
        js::number(DEFAULT_INITIAL_CAPITAL)
    } else {
        initial_capital
    }
}

fn trade_field_or_undefined(trade: &Value, key: &str) -> Value {
    trade
        .as_object()
        .and_then(|o| o.get(key))
        .cloned()
        .unwrap_or_else(js::undefined)
}

fn map_key_string(v: &Value) -> String {
    serde_json::to_string(v).unwrap_or_default()
}

/// Port of `calculateTradeMetrics` (`src/analytics/engine.ts:9`).
pub fn calculate_trade_metrics(trades: Value, initial_capital: Value) -> Result<Value, String> {
    if is_js_falsy(&trades) {
        return create_empty_metrics(initial_capital);
    }

    let items = match trades {
        Value::Array(arr) => {
            if arr.is_empty() {
                return create_empty_metrics(initial_capital);
            }
            arr
        }
        Value::String(s) => s.chars().map(|c| Value::String(c.to_string())).collect(),
        other => {
            if let Some(units) = js::string_units(&other) {
                if units.is_empty() {
                    return create_empty_metrics(initial_capital);
                }
                units.into_iter().map(|u| js::utf16_string(&[u])).collect()
            } else {
                return Err("TypeError: trades is not iterable".into());
            }
        }
    };

    let mut indexed: Vec<(f64, Value)> = items
        .into_iter()
        .map(|t| (trade_timestamp_ms(&t), t))
        .collect();
    js::sort(&mut indexed, |a, b| a.0 - b.0);
    let sorted_trades: Vec<Value> = indexed.into_iter().map(|(_, t)| t).collect();

    let init_cap = resolve_initial_capital(initial_capital);

    let mut winning_trades: usize = 0;
    let mut losing_trades: usize = 0;
    let mut breakeven_trades: usize = 0;
    let mut gross_profit: f64 = 0.0;
    let mut gross_loss: f64 = 0.0;
    let mut total_r: f64 = 0.0;

    let mut current_win_streak: usize = 0;
    let mut max_consecutive_wins: usize = 0;
    let mut current_loss_streak: usize = 0;
    let mut max_consecutive_losses: usize = 0;

    let mut session_map: IndexMap<String, (Value, Bucket)> = IndexMap::new();
    for s in ["ASIA", "LONDON", "NEW_YORK"] {
        let key_val = Value::String(s.into());
        session_map.insert(map_key_string(&key_val), (key_val, Bucket::default()));
    }
    let mut pair_map: IndexMap<String, (Value, Bucket)> = IndexMap::new();

    let mut current_equity = JsVal::Raw(init_cap.clone());
    let mut current_peak = JsVal::Raw(init_cap.clone());
    let mut max_drawdown: f64 = 0.0;
    let mut max_drawdown_percent: f64 = 0.0;

    let first_ts = sorted_trades
        .first()
        .map(|t| trade_field_or_undefined(t, "timestamp"))
        .unwrap_or_else(js::undefined);
    let initial_date = if is_js_falsy(&first_ts) {
        Value::String(format_iso_utc(pinned::now_ms()))
    } else {
        first_ts
    };

    let mut equity_curve: Vec<Value> = Vec::with_capacity(sorted_trades.len() + 1);
    equity_curve.push(json!({
        "tradeIndex": 0,
        "date": initial_date,
        "pnl": 0,
        "equity": init_cap,
        "peak": init_cap,
        "drawdown": 0,
        "drawdownPercent": 0,
    }));

    for (i, trade) in sorted_trades.iter().enumerate() {
        let pnl_raw = value_to_number(&trade_field_or_undefined(trade, "pnl"));
        let pnl = if pnl_raw == 0.0 || pnl_raw.is_nan() {
            0.0
        } else {
            pnl_raw
        };
        let r_raw = value_to_number(&trade_field_or_undefined(trade, "returnR"));
        let r = if r_raw == 0.0 || r_raw.is_nan() {
            0.0
        } else {
            r_raw
        };
        total_r += r;

        let outcome = trade
            .as_object()
            .and_then(|o| o.get("outcome"))
            .and_then(Value::as_str);

        if pnl > 0.0001 || outcome == Some("WIN") {
            winning_trades += 1;
            gross_profit += pnl;
            current_win_streak += 1;
            current_loss_streak = 0;
            if current_win_streak > max_consecutive_wins {
                max_consecutive_wins = current_win_streak;
            }
        } else if pnl < -0.0001 || outcome == Some("LOSS") {
            losing_trades += 1;
            gross_loss += pnl.abs();
            current_loss_streak += 1;
            current_win_streak = 0;
            if current_loss_streak > max_consecutive_losses {
                max_consecutive_losses = current_loss_streak;
            }
        } else {
            breakeven_trades += 1;
            current_win_streak = 0;
            current_loss_streak = 0;
        }

        let session_val = trade_field_or_undefined(trade, "session");
        let s_entry = session_map
            .entry(map_key_string(&session_val))
            .or_insert_with(|| (session_val, Bucket::default()));
        s_entry.1.count += 1;
        if pnl > 0.0 {
            s_entry.1.wins += 1;
        }
        s_entry.1.pnl += pnl;

        let pair_val = trade_field_or_undefined(trade, "pair");
        let p_entry = pair_map
            .entry(map_key_string(&pair_val))
            .or_insert_with(|| (pair_val, Bucket::default()));
        p_entry.1.count += 1;
        if pnl > 0.0 {
            p_entry.1.wins += 1;
        }
        p_entry.1.pnl += pnl;

        current_equity = current_equity.add_num(pnl);
        if current_equity.gt(&current_peak) {
            current_peak = current_equity.clone();
        }
        let peak_num = current_peak.to_number();
        let equity_num = current_equity.to_number();
        let current_dd = peak_num - equity_num;
        let current_dd_pct = if peak_num > 0.0 {
            (current_dd / peak_num) * 100.0
        } else {
            0.0
        };

        if current_dd > max_drawdown {
            max_drawdown = current_dd;
        }
        if current_dd_pct > max_drawdown_percent {
            max_drawdown_percent = current_dd_pct;
        }

        let mut pt = Map::new();
        pt.insert("tradeIndex".into(), js::number((i + 1) as f64));
        pt.insert("date".into(), trade_field_or_undefined(trade, "timestamp"));
        pt.insert("pnl".into(), js::number(round2(pnl)));
        pt.insert("equity".into(), js::number(round2(equity_num)));
        pt.insert("peak".into(), js::number(round2(peak_num)));
        pt.insert("drawdown".into(), js::number(round2(current_dd)));
        pt.insert("drawdownPercent".into(), js::number(round2(current_dd_pct)));
        equity_curve.push(Value::Object(pt));
    }

    let total_trades = sorted_trades.len();
    let total_f = total_trades as f64;
    let net_profit = gross_profit - gross_loss;
    let win_rate = if total_trades > 0 {
        (winning_trades as f64 / total_f) * 100.0
    } else {
        0.0
    };

    let profit_factor = if gross_loss == 0.0 {
        if gross_profit > 0.0 {
            f64::INFINITY
        } else {
            0.0
        }
    } else {
        gross_profit / gross_loss
    };

    let average_win = if winning_trades > 0 {
        gross_profit / winning_trades as f64
    } else {
        0.0
    };
    let average_loss = if losing_trades > 0 {
        gross_loss / losing_trades as f64
    } else {
        0.0
    };

    let win_loss_ratio = if average_loss > 0.0 {
        average_win / average_loss
    } else if average_win > 0.0 {
        f64::INFINITY
    } else {
        0.0
    };

    let expectancy = if total_trades > 0 {
        net_profit / total_f
    } else {
        0.0
    };
    let expectancy_r = if total_trades > 0 {
        total_r / total_f
    } else {
        0.0
    };
    let average_r = expectancy_r;

    let session_stats: Vec<Value> = session_map
        .into_values()
        .map(|(session_val, data)| {
            let wr = if data.count > 0 {
                js::math_round((data.wins as f64 / data.count as f64) * 10000.0) / 100.0
            } else {
                0.0
            };
            let mut obj = Map::new();
            obj.insert("session".into(), session_val);
            obj.insert("tradeCount".into(), js::number(data.count as f64));
            obj.insert("winningTrades".into(), js::number(data.wins as f64));
            obj.insert("winRate".into(), js::number(wr));
            obj.insert("netProfit".into(), js::number(round2(data.pnl)));
            Value::Object(obj)
        })
        .collect();

    let mut pair_entries: Vec<(Value, Bucket)> = pair_map.into_values().collect();
    js::sort(&mut pair_entries, |a, b| {
        b.1.count as f64 - a.1.count as f64
    });
    let pair_stats: Vec<Value> = pair_entries
        .into_iter()
        .map(|(pair_val, data)| {
            let wr = if data.count > 0 {
                js::math_round((data.wins as f64 / data.count as f64) * 10000.0) / 100.0
            } else {
                0.0
            };
            let mut obj = Map::new();
            obj.insert("pair".into(), pair_val);
            obj.insert("tradeCount".into(), js::number(data.count as f64));
            obj.insert("winningTrades".into(), js::number(data.wins as f64));
            obj.insert("winRate".into(), js::number(wr));
            obj.insert("netProfit".into(), js::number(round2(data.pnl)));
            Value::Object(obj)
        })
        .collect();

    let pf_out = if profit_factor == f64::INFINITY {
        f64::INFINITY
    } else {
        round2(profit_factor)
    };
    let wlr_out = if win_loss_ratio == f64::INFINITY {
        f64::INFINITY
    } else {
        round2(win_loss_ratio)
    };

    let mut out = Map::new();
    out.insert("totalTrades".into(), js::number(total_f));
    out.insert("winningTrades".into(), js::number(winning_trades as f64));
    out.insert("losingTrades".into(), js::number(losing_trades as f64));
    out.insert(
        "breakevenTrades".into(),
        js::number(breakeven_trades as f64),
    );
    out.insert("winRate".into(), js::number(round2(win_rate)));
    out.insert("grossProfit".into(), js::number(round2(gross_profit)));
    out.insert("grossLoss".into(), js::number(round2(gross_loss)));
    out.insert("netProfit".into(), js::number(round2(net_profit)));
    out.insert("profitFactor".into(), js::number(pf_out));
    out.insert("averageWin".into(), js::number(round2(average_win)));
    out.insert("averageLoss".into(), js::number(round2(average_loss)));
    out.insert("winLossRatio".into(), js::number(wlr_out));
    out.insert("averageR".into(), js::number(round2(average_r)));
    out.insert("expectancy".into(), js::number(round2(expectancy)));
    out.insert("expectancyR".into(), js::number(round2(expectancy_r)));
    out.insert("maxDrawdown".into(), js::number(round2(max_drawdown)));
    out.insert(
        "maxDrawdownPercent".into(),
        js::number(round2(max_drawdown_percent)),
    );
    out.insert(
        "maxConsecutiveWins".into(),
        js::number(max_consecutive_wins as f64),
    );
    out.insert(
        "maxConsecutiveLosses".into(),
        js::number(max_consecutive_losses as f64),
    );
    out.insert("initialCapital".into(), init_cap);
    out.insert(
        "finalEquity".into(),
        js::number(round2(current_equity.to_number())),
    );
    out.insert("sessionStats".into(), Value::Array(session_stats));
    out.insert("pairStats".into(), Value::Array(pair_stats));
    out.insert("equityCurve".into(), Value::Array(equity_curve));

    Ok(Value::Object(out))
}

/// Port of `createEmptyMetrics` (`src/analytics/engine.ts:205`).
pub fn create_empty_metrics(initial_capital: Value) -> Result<Value, String> {
    let init_cap = resolve_initial_capital(initial_capital);
    let now_iso = format_iso_utc(pinned::now_ms());

    Ok(json!({
        "totalTrades": 0,
        "winningTrades": 0,
        "losingTrades": 0,
        "breakevenTrades": 0,
        "winRate": 0,
        "grossProfit": 0,
        "grossLoss": 0,
        "netProfit": 0,
        "profitFactor": 0,
        "averageWin": 0,
        "averageLoss": 0,
        "winLossRatio": 0,
        "averageR": 0,
        "expectancy": 0,
        "expectancyR": 0,
        "maxDrawdown": 0,
        "maxDrawdownPercent": 0,
        "maxConsecutiveWins": 0,
        "maxConsecutiveLosses": 0,
        "initialCapital": init_cap,
        "finalEquity": init_cap,
        "sessionStats": [
            { "session": "ASIA", "tradeCount": 0, "winningTrades": 0, "winRate": 0, "netProfit": 0 },
            { "session": "LONDON", "tradeCount": 0, "winningTrades": 0, "winRate": 0, "netProfit": 0 },
            { "session": "NEW_YORK", "tradeCount": 0, "winningTrades": 0, "winRate": 0, "netProfit": 0 },
        ],
        "pairStats": [],
        "equityCurve": [
            {
                "tradeIndex": 0,
                "date": now_iso,
                "pnl": 0,
                "equity": init_cap,
                "peak": init_cap,
                "drawdown": 0,
                "drawdownPercent": 0,
            }
        ],
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_pinned_utc_timestamp() {
        assert_eq!(
            format_iso_utc(1_700_000_000_000.0),
            "2023-11-14T22:13:20.000Z"
        );
        assert_eq!(format_iso_utc(0.0), "1970-01-01T00:00:00.000Z");
    }

    #[test]
    fn parses_iso_timestamps_and_rejects_garbage() {
        let t1 = parse_iso_timestamp_ms("2026-03-01T10:00:00Z");
        let t2 = parse_iso_timestamp_ms("2026-03-10T00:00:00Z");
        assert!(t1 < t2);
        assert!(parse_iso_timestamp_ms("straße").is_nan());
    }

    #[test]
    fn rejects_non_iterable_trades_like_js() {
        let err = calculate_trade_metrics(json!({"a": "b"}), js::undefined()).unwrap_err();
        assert_eq!(err, "TypeError: trades is not iterable");
    }

    #[test]
    fn computes_mixed_series_and_drawdown() {
        let trades = json!([
            {
                "id": "1",
                "timestamp": "2026-03-01T01:00:00Z",
                "pair": "XAUUSD",
                "direction": "BUY",
                "entryPrice": 2000,
                "exitPrice": 2050,
                "stopLoss": 1980,
                "takeProfit": 2050,
                "pnl": 500,
                "returnR": 2.5,
                "session": "LONDON",
                "outcome": "WIN",
                "strategy": "Test",
                "notes": ""
            },
            {
                "id": "2",
                "timestamp": "2026-03-01T02:00:00Z",
                "pair": "XAUUSD",
                "direction": "BUY",
                "entryPrice": 2050,
                "exitPrice": 2020,
                "stopLoss": 2020,
                "takeProfit": 2100,
                "pnl": -300,
                "returnR": -1,
                "session": "NEW_YORK",
                "outcome": "LOSS",
                "strategy": "Test",
                "notes": ""
            },
            {
                "id": "3",
                "timestamp": "2026-03-01T03:00:00Z",
                "pair": "XAUUSD",
                "direction": "BUY",
                "entryPrice": 2020,
                "exitPrice": 1980,
                "stopLoss": 1980,
                "takeProfit": 2060,
                "pnl": -400,
                "returnR": -1,
                "session": "NEW_YORK",
                "outcome": "LOSS",
                "strategy": "Test",
                "notes": ""
            },
            {
                "id": "4",
                "timestamp": "2026-03-01T04:00:00Z",
                "pair": "XAUUSD",
                "direction": "BUY",
                "entryPrice": 1980,
                "exitPrice": 2060,
                "stopLoss": 1950,
                "takeProfit": 2060,
                "pnl": 800,
                "returnR": 2.67,
                "session": "ASIA",
                "outcome": "WIN",
                "strategy": "Test",
                "notes": ""
            }
        ]);

        let metrics = calculate_trade_metrics(trades, json!(10000)).unwrap();
        assert_eq!(metrics["maxDrawdown"], json!(700));
        assert_eq!(metrics["maxDrawdownPercent"], json!(6.67));
        assert_eq!(metrics["finalEquity"], json!(10600));
        assert_eq!(metrics["profitFactor"], json!(1.86));
    }
}
