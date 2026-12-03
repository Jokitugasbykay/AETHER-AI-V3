"""AETHER V5.8 Phase 3 Three-Bucket Generation Audit.

Strictly separates:
1. Raw SLM generation (from frozen generative eval & native eval_genesis raw outputs)
2. Verifier-accepted SLM generation (response_source == 'slm_accepted' / genesisAccepted == true)
3. Symbolic / fallback / clarification / safety responses (never counted as SLM generation success)

Never modifies any benchmark or scoring rubric.
"""
from collections import Counter
import json
from pathlib import Path
import sys


def audit_system_json(path: Path) -> dict:
    d = json.loads(path.read_text(encoding="utf-8-sig"))
    # Reconstruct full turn list if records exist, otherwise summarize from failures + overall
    records = d.get("records")
    if records is None:
        # v58_intel_system_eval.mjs stores byDimension + slmAcceptedCount + failures
        total = d["overallTotal"]
        passed = d["overallPassed"]
        slm_acc = d.get("slmAcceptedCount", 0)
        fail_src = Counter(f.get("responseSource") for f in d.get("failures", []))
        return {
            "sourceFile": str(path),
            "modelPath": d.get("modelPath"),
            "overallTotal": total,
            "overallSystemPassed": passed,
            "verifierAcceptedSlmCount": slm_acc,
            "verifierAcceptedSlmPct": round(slm_acc / max(1, total) * 100.0, 2),
            "symbolicOrFallbackCount": total - slm_acc,
            "symbolicOrFallbackPct": round((total - slm_acc) / max(1, total) * 100.0, 2),
            "failureBreakdownBySource": dict(fail_src),
            "latencyMs": d.get("latency"),
            "byDimension": d.get("byDimension"),
        }
    src_counts = Counter(r.get("responseSource") for r in records)
    slm_acc_recs = [r for r in records if r.get("responseSource") == "slm_accepted"]
    slm_rej_recs = [r for r in records if r.get("responseSource") == "slm_rejected_fallback"]
    sym_recs = [r for r in records if r.get("responseSource") not in ("slm_accepted", "slm_rejected_fallback")]
    return {
        "sourceFile": str(path),
        "modelPath": d.get("modelPath"),
        "totalTurns": len(records),
        "buckets": {
            "verifierAcceptedSlm": {
                "count": len(slm_acc_recs),
                "pctOfTotal": round(len(slm_acc_recs) / max(1, len(records)) * 100.0, 2),
                "relevantCount": sum(1 for r in slm_acc_recs if r.get("relevanceOk", r.get("passed"))),
            },
            "slmRejectedToFallback": {
                "count": len(slm_rej_recs),
                "pctOfTotal": round(len(slm_rej_recs) / max(1, len(records)) * 100.0, 2),
                "relevantAfterFallback": sum(1 for r in slm_rej_recs if r.get("relevanceOk", r.get("passed"))),
            },
            "pureSymbolicOrClarificationOrSafety": {
                "count": len(sym_recs),
                "pctOfTotal": round(len(sym_recs) / max(1, len(records)) * 100.0, 2),
                "bySource": {k: v for k, v in src_counts.items() if k not in ("slm_accepted", "slm_rejected_fallback")},
            },
        },
    }


def audit_native_genesis(path: Path) -> dict:
    d = json.loads(path.read_text(encoding="utf-8-sig"))
    cases = d["cases"]
    total = len(cases)
    accepted = sum(1 for c in cases if c.get("genesisAccepted"))
    raw_unsup = sum(1 for c in cases if c.get("rawUnsupportedNumeric"))
    rep_tri = sum(int(c.get("repeatedTrigrams", 0)) for c in cases)
    non_empty = sum(1 for c in cases if c.get("raw", "").strip())
    exact_match = sum(
        1 for c in cases
        if " ".join(c.get("raw", "").casefold().split()) == " ".join(c.get("expected", "").casefold().split())
    )
    return {
        "sourceFile": str(path),
        "bytes": d.get("bytes"),
        "peakDeltaBytes": d.get("peakDeltaBytes"),
        "totalCases": total,
        "rawSlmNonEmpty": non_empty,
        "rawSlmExactMatch": exact_match,
        "rawSlmExactMatchPct": round(exact_match / max(1, total) * 100.0, 2),
        "rawUnsupportedNumericHallucinations": raw_unsup,
        "rawRepeatedTrigrams": rep_tri,
        "verifierAcceptedCount": accepted,
        "verifierAcceptedPct": round(accepted / max(1, total) * 100.0, 2),
        "fallbackCount": total - accepted,
        "fallbackPct": round((total - accepted) / max(1, total) * 100.0, 2),
        "bitsPerTargetByte": round(d.get("bitsPerTargetByte", 0.0), 4),
    }


def main():
    out = {"nativeGenesisAudits": [], "systemAudits": [], "rawGenerativeEvals": []}
    for arg in sys.argv[1:]:
        p = Path(arg)
        if not p.exists():
            continue
        d = json.loads(p.read_text(encoding="utf-8-sig"))
        if "cases" in d and "bitsPerTargetByte" in d:
            out["nativeGenesisAudits"].append(audit_native_genesis(p))
        elif "generativeBenchmark" in d:
            out["rawGenerativeEvals"].append({
                "modelName": d["modelName"],
                "parameters": d["parameters"],
                "architecture": d["architecture"],
                "textPpl": d["valEval"]["text"]["perplexity"],
                "udPpl": d["udOfficialTestEval"]["perplexity"],
                "dialoguePpl": d["valEval"]["dialogue_all"]["perplexity"],
                "v55General14Ppl": d["valEval"]["v55_general_14"]["perplexity"],
                "rawGenPassed": d["generativeBenchmark"]["overallPassed"],
                "rawGenTotal": d["generativeBenchmark"]["overallTotal"],
                "rawGenAccuracyPct": d["generativeBenchmark"]["overallAccuracyPct"],
                "rawGenWilson95CiPct": d["generativeBenchmark"]["overallWilson95CiPct"],
                "cpuTokensPerSec": d["generativeBenchmark"]["cpuTokensPerSec"],
                "byDimension": d["generativeBenchmark"]["byDimension"],
            })
        else:
            out["systemAudits"].append(audit_system_json(p))
    print(json.dumps(out, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
