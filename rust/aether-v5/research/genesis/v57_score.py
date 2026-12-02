"""Score identical Rust quantized runs with the frozen Neon dialogue rubric."""

import json
import math
import statistics
import sys
from collections import defaultdict
from pathlib import Path

from v56_decoding_ablation import score_case


validation, *runs = map(Path, sys.argv[1:])
rows = {
    row["prompt"]: (i, row)
    for i, row in enumerate(
        row for row in map(json.loads, validation.read_text(encoding="utf8").splitlines())
        if row["prompt"]
    )
}
report = {}
for run in runs:
    result = json.loads(run.read_text(encoding="utf-8-sig"))
    groups = defaultdict(list)
    for actual in result["cases"]:
        i, row = rows[actual["input"]]
        score = score_case(i, row, actual["raw"])
        if row["val_group"] == "v57_unseen_pairs":
            normalize = lambda value: " ".join(value.casefold().split())
            raw_parts = list(map(normalize, actual["raw"].split("|")))
            expected = list(map(normalize, actual["expected"].split("|")))
            score["exactClauses"] = sum(a == b for a, b in zip(raw_parts, expected))
            score["hasTwoClauses"] = len(raw_parts) == 2 and all(raw_parts)
            score["passed"] = raw_parts == expected
        groups[row["val_group"]].append({**actual, **score})
    by_group = {}
    for name, cases in groups.items():
        loss = sum(c["targetLoss"] for c in cases)
        tokens = sum(c["targetTokens"] for c in cases)
        by_group[name] = {
            "cases": len(cases),
            "rawPass": sum(c["passed"] for c in cases),
            "ppl": math.exp(loss / tokens),
            "unsupportedNumericProxy": sum(c["unsupportedNum"] for c in cases),
            "repeatedTrigrams": sum(c["repeatedTrigrams"] for c in cases),
            "medianFirstTokenMs": statistics.median(c["ttftMs"] for c in cases if c["ttftMs"] is not None),
            "medianTokensPerSec": statistics.median(c["tokens"] / c["seconds"] for c in cases),
        }
        if name == "v57_unseen_pairs":
            by_group[name]["twoNonemptyClauses"] = sum(c["hasTwoClauses"] for c in cases)
            by_group[name]["exactClauses"] = sum(c["exactClauses"] for c in cases)
    report[run.stem] = {"groups": by_group, "peakDeltaBytes": result["peakDeltaBytes"],
                        "requestedCases": result["requestedCases"], "skippedContextCases": result["skippedContextCases"]}
print(json.dumps(report, indent=2))
