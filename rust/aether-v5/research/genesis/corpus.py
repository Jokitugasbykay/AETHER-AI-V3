"""Create local train/validation data without copying licensed corpora into Git."""

import hashlib
import json
import random
import re
import sys
import unicodedata
from collections import Counter
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
WORK = Path(sys.argv[1])
EXCLUDES = Path(sys.argv[2])


def key(text):
    return " ".join(re.findall(r"\w+", unicodedata.normalize("NFKC", text).casefold()))


def dialogue(user, answer, family, context="", evidence="", source="authored"):
    return dict(prompt=f"C:{context}\nE:{evidence}\nU:{user}\nA:", target=answer, family=family, source=source)


def ud_rows(lang, split):
    path = WORK / f"{lang}-{split}.conllu"
    for block in path.read_text(encoding="utf8").split("\n\n"):
        match = re.search(r"^# text = (.+)$", block, re.M)
        if match:
            text = match[1]
            if 24 <= len(text) <= 280 and not re.search(r"https?://|\S+@\S+|\d[\d -]{8,}\d", text):
                yield dict(prompt="", target=text, family=f"ud-{lang}-{split}", source=f"ud-{lang}")


train = []
validation = []
for lang in ("id", "en"):
    sentences = list(ud_rows(lang, "train"))
    random.Random(5501).shuffle(sentences)
    train.extend(sentences[:3800])
    validation.extend(list(ud_rows(lang, "dev"))[:200])

teacher_path = ROOT / "data/qwen_teacher_validated.json"
teacher = json.loads(teacher_path.read_text(encoding="utf8"))
for item in teacher["validated_replies"]:
    train.append(dialogue(item["user"], item["reply"], "historical-qwen", source="historical-qwen"))

for row in (ROOT / "data/v52_decoder_corpus.jsonl").read_text(encoding="utf8").splitlines():
    item = json.loads(row)
    if item["dialogue_act"] in {"greeting", "gratitude", "conversation_closure", "acknowledgement", "small_talk"}:
        if not re.search(r"\d|https?://|\S+@\S+|harga|pembayaran|jurnal|joki", item["reply"], re.I):
            train.append(dict(prompt="", target=item["reply"], family="legacy-social", source="legacy-social"))

for line in Path(__file__).with_name("dialogues.tsv").read_text(encoding="utf8").splitlines():
    split, family, context, evidence, user, target = line.split("\t")
    (train if split == "train" else validation).append(dialogue(user, target, family, context, evidence))

blocked = set()
for n in (100, 200):
    path = EXCLUDES / f"v53_independent_stress{n}_frozen.json"
    blocked.update(key(item["prompt"]) for item in json.loads(path.read_bytes())["questions"])
blocked.update(key(item["prompt"]) for item in json.loads((ROOT / "data/v53_dev_regression_60.json").read_bytes())["items"])


def dedup(records, seen):
    for row in records:
        question = row["prompt"].rpartition("\nU:")[2].removesuffix("\nA:")
        identity = (key(row["prompt"]), key(row["target"]))
        if identity not in seen and key(question) not in blocked and key(row["target"]) not in blocked:
            seen.add(identity)
            yield row


seen = set()
validation = list(dedup(validation, seen))
train = list(dedup(train, seen))
assert not {row["family"] for row in train} & {row["family"] for row in validation}
validation_words = [(row, set(key(row["prompt"] or row["target"]).split())) for row in validation]
overlaps = Counter()
kept = []
for row in train:
    terms = set(key(row["prompt"] or row["target"]).split())
    if any(len(terms & words) >= 5 and len(terms & words) / len(terms | words) >= 0.80
           for _, words in validation_words):
        overlaps[row["source"]] += 1
    else:
        kept.append(row)
train = kept
holdout = list(dedup(
    [row for lang in ("id", "en") for row in list(ud_rows(lang, "test"))[:200]], seen,
))
for name, rows in (("train", train), ("validation", validation)):
    (WORK / f"{name}.jsonl").write_text("".join(json.dumps(row, ensure_ascii=False) + "\n" for row in rows), encoding="utf8")
(WORK / "text-holdout.jsonl").write_text("".join(json.dumps(row, ensure_ascii=False) + "\n" for row in holdout), encoding="utf8")
manifest = dict(
    counts={name: dict(Counter(row["source"] for row in rows)) for name, rows in (("train", train), ("validation", validation))},
    excluded_benchmark_prompts=len(blocked), near_duplicates_removed=dict(overlaps),
    official_ud_test_rows=len(holdout),
    normalization="NFKC, casefold, word tokens; Jaccard >= 0.80, at least five shared tokens; authored family split",
    hashes={p.name: hashlib.sha256(p.read_bytes()).hexdigest()
            for p in [*WORK.glob("*.conllu"), WORK / "train.jsonl", WORK / "validation.jsonl",
                      WORK / "text-holdout.jsonl", teacher_path]},
)
(WORK / "dataset-manifest.json").write_text(json.dumps(manifest, indent=2), encoding="utf8")
print(json.dumps(manifest["counts"]))
