"""Compose same-domain evidence plans and reserve unseen plan pairs."""

import itertools
import json
import random
import re
import shutil
import sys
from collections import defaultdict
from pathlib import Path


source, output = map(Path, sys.argv[1:])
output.mkdir(parents=True, exist_ok=True)


def read(name):
    return [json.loads(line) for line in (source / name).read_text(encoding="utf8").splitlines()]


def write(name, rows):
    (output / name).write_text(
        "".join(json.dumps(row, ensure_ascii=False) + "\n" for row in rows), encoding="utf8"
    )


train, validation = read("train.jsonl"), read("validation.jsonl")
groups = defaultdict(lambda: defaultdict(list))
trading = {"RISK", "ASK_CAP", "DRAWDOWN", "SUMMARY", "SESSION", "PAIR", "EMPTY_TRADE"}
for row in train:
    if row.get("source") != "v56-structured-plan":
        continue
    match = re.fullmatch(r"C:.*\nE:(PLAN=(\w+) LANG=(ID|EN)[^\n]*)\nU:([^\n]+)\nA:", row["prompt"])
    if match and match[2] != "SOCIAL" and "|" not in row["target"]:
        groups[match[3], match[2] in trading][match[2]].append((match[1], match[4], row["target"]))

rng = random.Random(5701)
added, heldout = [], []
heldout_pairs = set()
configured = {
    frozenset(pair.split("+"))
    for pair in ("PRICE+PAYMENT_MAYAR", "WARRANTY_SCOPE+ADMIN_HOURS", "RISK+DRAWDOWN", "PAIR+SESSION")
}
for (lang, domain), plans in sorted(groups.items()):
    for kinds in itertools.combinations(sorted(plans), 2):
        pair = frozenset(kinds)
        # Empty data conflicts with statistics, and missing capital conflicts with calculated risk.
        if "EMPTY_TRADE" in pair or pair == {"RISK", "ASK_CAP"} or pair == {"WARRANTY_ACTIVE", "WARRANTY_EXPIRED"}:
            continue
        is_heldout = pair in configured
        if is_heldout:
            heldout_pairs.add(kinds)
        choices = list(itertools.product(*(plans[kind] for kind in kinds)))
        for left, right in rng.sample(choices, min(len(choices), 3 if is_heldout else 7)):
            for first, second in ((left, right), (right, left)):
                join = " Also, " if lang == "EN" else " Terus, "
                prompt = f"C:\nE:{first[0]} + {second[0]}\nU:{first[1]}{join}{second[1]}\nA:"
                target = f"{first[2]} | {second[2]}"
                row = dict(prompt=prompt, target=target, family="v57-composition-" + "-".join(kinds),
                           source="v57-compose-neon-train", lang=lang.lower(),
                           val_group="v57_unseen_pairs" if is_heldout else None)
                (heldout if is_heldout else added).append(row)


def unique(rows):
    return list({row["prompt"].casefold().strip(): row for row in rows}.values())


added, heldout = unique(added), unique(heldout)
assert added and heldout
assert not {r["family"] for r in added} & {r["family"] for r in heldout}
assert not {r["prompt"].casefold().strip() for r in [*train, *added]} & {
    r["prompt"].casefold().strip() for r in heldout
}
write("train.jsonl", train + added)
write("validation.jsonl", validation + heldout)
write("composition-holdout.jsonl", heldout)
shutil.copyfile(source / "text-holdout.jsonl", output / "text-holdout.jsonl")
(output / "provenance.json").write_text(json.dumps({
    "seed": 5701, "source": "Neon dataset-expC train only, inherited provenance and licenses",
    "trainingRowsAdded": len(added), "heldOutRowsAdded": len(heldout),
    "heldOutPlanPairs": sorted(heldout_pairs), "heldOutPairOverlap": 0,
    "normalizedPromptOverlapWithNewHoldout": 0,
    "limitation": "Individual clauses can appear in training; only their task pairing is held out.",
}, indent=2), encoding="utf8")
