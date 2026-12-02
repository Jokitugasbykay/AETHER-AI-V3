import hashlib
import json
from pathlib import Path
import random
import re
import sys
import unicodedata

base, out = map(Path, sys.argv[1:3])
out.mkdir(exist_ok=True, parents=True)
rand = random.Random(5606)
train = [json.loads(line) for line in (base / "train.jsonl").read_text(encoding="utf8").splitlines()]
validation = [json.loads(line) for line in (base / "validation.jsonl").read_text(encoding="utf8").splitlines()]
new = []


def entry(family, user, answer, context="", evidence="", lang="id", **labels):
    return dict(prompt=f"C:{context}\nE:{evidence}\nU:{user}\nA:",
                target=answer, family="v56-" + family, source="v56-authored", lang=lang, **labels)


id_risk = (
    "Dengan modal CAP dan risiko PCT, batas rugi per transaksi adalah AMT.",
    "Batas kerugian per transaksi adalah AMT, yaitu PCT dari modal CAP.",
    "Risiko PCT dari modal CAP setara dengan AMT per transaksi.",
    "Modal CAP dengan risiko PCT memberi batas rugi AMT per transaksi.",
)
en_risk = (
    "With CAP in capital and PCT risk, the loss limit is AMT per trade.",
    "The loss limit is AMT per trade, which is PCT of CAP in capital.",
    "Risking PCT of CAP puts the loss limit at AMT per trade.",
)
id_ask = (
    "Berapa modal dalam USD yang mau dipakai?",
    "Bisa sebutkan modal dalam USD untuk menghitung batas risiko?",
    "Modal mana dalam USD yang ingin kamu pakai?",
)
en_ask = (
    "What amount of capital in USD should I use?",
    "How much capital in USD should I use to calculate the risk limit?",
    "Which capital amount in USD should I use?",
)
for lang, replies, questions, asks, missing in (
    ("id", id_risk, [
        "Risiko {p}% dari modal ${c}, hasilnya berapa?",
        "Tolong batasi kerugian dengan modal ${c} dan porsi risiko {p}%.",
        "Jgn pakai estimasi dulu. Hitung risiko {p}% dari modal ${c}.",
        "Kalau modal aktual ${c}, berapa risiko nominal untuk {p}%?",
        "Risk limit per posisi kalau risiko {p}% dari modal ${c}?",
        "Dengan modal real ${c} dan risk {p}%, berapa rugi maksimal per trade?",
    ], id_ask, [
        "Hitung risiko {p}%, saldo belum pasti.",
        "Risk {p}% tapi aku masih milih modal ${c} atau ${alt}.",
        "Skntar, risikonya {p}% dan modal yang lama batal.",
    ]),
    ("en", en_risk, [
        "Calculate {p}% risk on capital ${c}.",
        "What is the per-trade loss limit for {p}% of my ${c} capital?",
        "Use the actual capital of ${c}, risk {p}% per trade.",
        "How many dollars should I risk at {p}% on capital ${c}?",
        "For capital ${c}, give the loss amount at {p}% risk.",
        "Ignore the estimate. I need {p}% of my ${c} capital.",
    ], en_ask, [
        "Risk is {p}%, but the balance is uncertain.",
        "Use {p}% and either capital ${c} or capital ${alt}; I haven't decided yet.",
        "Can you calculate {p}% risk? The old capital is no longer correct.",
    ]),
):
    for i in range(144):
        c = rand.randrange(680, 9550, 5)
        p = f"{rand.randrange(5, 22) / 10:g}"
        question = questions[i % len(questions)].format(c=c, p=p)
        context = ("Perkiraan modal sebelumnya berbeda." if lang == "id" else "The previous capital estimate is stale.") if i % 3 else ""
        new.append(entry("risk-train-" + lang, question, rand.choice(replies), context, "RISK CAP PCT AMT", lang))
    for i in range(72):
        question = missing[i % len(missing)].format(c=rand.randrange(500, 800), alt=rand.randrange(950, 1800), p=f"{i / 20 + 0.5:g}")
        context = ("Belum ada persetujuan modal." if lang == "id" else "No capital amount was confirmed.") if i % 2 else ""
        # Some short prompts repeat across rows; dedup below retains distinct paired outputs.
        new.append(entry("ask-train-" + lang, question, rand.choice(asks), context, "ASK_CAP", lang))

topics = [
    ("bahan", "material", "kaca", "glass", "kayu", "wood"),
    ("moda", "transport", "sepeda", "bicycle", "kereta", "train"),
    ("benang", "thread", "wol", "wool", "sutra", "silk"),
    ("buah", "fruit", "mangga", "mango", "jambu", "guava"),
    ("wadah", "container", "toples", "jar", "botol", "bottle"),
    ("penutup", "cover", "kain", "cloth", "plastik", "plastic"),
    ("huruf", "font", "serif", "serif", "monospace", "monospace"),
    ("bingkisan", "gift", "buku", "book", "pensil", "pencils"),
    ("rempah", "spice", "jahe", "ginger", "kunyit", "turmeric"),
    ("saluran", "channel", "email", "email", "telepon", "phone"),
    ("agenda", "agenda", "diskusi", "discussion", "kunjungan", "visit"),
    ("motif", "pattern", "garis", "stripes", "kotak", "checks"),
]
for topic, topic_en, first, first_en, second, second_en in topics:
    for old, new_value, old_en, new_en in ((first, second, first_en, second_en), (second, first, second_en, first_en)):
        for question in (
            f"Tadi {old}, tapi aku minta ganti. {topic.capitalize()} yang dikonfirmasi apa?",
            f"Tulis ulang {topic} yang dipakai sekarang. Yang sebelumnya batal.",
            f"Kalau aku cuma cek keputusan yang paling baru, {topic} apa yang dicatat?",
        ):
            answer = rand.choice((f"{topic.capitalize()} yang dipakai sekarang adalah {new_value}.", f"Pilihan terbaru untuk {topic} adalah {new_value}."))
            new.append(entry("decision-" + topic, question, answer, f"User memilih {old}. Asisten mencatat {old}.",
                             f"Keputusan terbaru: {new_value}."))
        for question in (f"Which {topic_en} are we using now?", f"Skip {old_en}; what does the revised note say?"):
            new.append(entry("decision-" + topic, question, f"The confirmed {topic_en} is {new_en}.",
                             f"User chose {old_en}. Assistant recorded {old_en}.", f"Revision: {new_en}.", "en"))
    new.append(entry("uncertain-" + topic, f"Udah pasti jenis {topic}-nya apa?",
                     f"Jenis {topic} belum diketahui karena catatannya belum diisi.", "Sudah ditanyakan dua kali.",
                     "Belum ada spesifikasi terverifikasi."))
    new.append(entry("uncertain-" + topic, f"Can you confirm the exact {topic_en}?",
                     f"I can't confirm the {topic_en} because it isn't recorded.", "It was requested earlier.",
                     "No verified specification.", "en"))

tests = [
    ("id", "Batas dolar tiap posisi kalau risiko 0,9 persen dari modal $12500 itu berapa?", "risk", ""),
    ("id", "Modal terdahulu $9800 batal, hitungkan risiko 1.6% dari modal $12640.", "risk", "Nominal sebelumnya berasal dari simulasi."),
    ("id", "Kalau risiko 0.45% dari modal $13450, kasih nominal per transaksi ya.", "risk", ""),
    ("id", "Modalnya $11680 dan risiko yang dipakai 1.25%, berapa maksimal rugi sekali transaksi?", "risk", ""),
    ("en", "Give me the dollar loss ceiling when I risk 0.65% on capital $16100.", "risk", ""),
    ("en", "My position should risk 1.85% of capital $14200. What's the dollar cap per trade?", "risk", ""),
    ("en", "From capital $13950, how much is a 0.55% risk allowance per position?", "risk", ""),
    ("en", "Use capital $12340 with risk 1.15%, then state the loss limit in dollars.", "risk", "The initial simulation has been cancelled."),
    ("id", "Kalau mau bahas risiko 1.9%, saldo untuk perhitungan nyusul ya.", "ask", ""),
    ("id", "Hitung risiko 2.1%, tapi modal akun real belum aku catat.", "ask", "Sebelumnya modal simulasi sempat dibahas."),
    ("en", "Find the dollar amount at 0.95% risk; I haven't shared the capital yet.", "ask", ""),
    ("en", "The capital figures disagree. What should I tell you so you can calculate 1.4% risk?", "ask", "The user withdrew the previous figures."),
]
for lang, question, kind, context in tests:
    evidence = "RISK CAP PCT AMT" if kind == "risk" else "ASK_CAP"
    answer = (id_risk if lang == "id" else en_risk)[0] if kind == "risk" else (id_ask if lang == "id" else en_ask)[0]
    validation.append(entry("sealed-" + kind, question, answer, context, evidence, lang, kind=kind))


def norm(text):
    return " ".join(re.findall(r"\w+", unicodedata.normalize("NFKC", text).casefold()))


def question(row):
    return norm(row["prompt"].split("\nU:", 1)[-1].removesuffix("\nA:"))


assert not {row["family"] for row in new} & {row["family"] for row in validation}
reserved = [set(question(row).split()) for row in validation if row["prompt"]]
before = len(new)
unique = {}
for row in new:
    tokens = set(question(row).split())
    if any(tokens == other or (len(tokens & other) >= 5 and len(tokens & other) / len(tokens | other) >= .8)
           for other in reserved):
        continue
    identity = (norm(row["prompt"]), norm(row["target"]))
    unique.setdefault(identity, row)
train.extend(unique.values())

for file, rows in (("train", train), ("validation", validation)):
    (out / (file + ".jsonl")).write_text("".join(json.dumps(row, ensure_ascii=False) + "\n" for row in rows), encoding="utf8")
(out / "tokenizer.json").write_bytes((base / "tokenizer.json").read_bytes())
manifest = {
    "inheritedTrainingRows": len(train) - len(unique), "newRows": len(unique),
    "discardedExactOrNear": before - len(unique), "heldOutTyped": len(tests),
    "teacherHistoricalRows": sum(row["source"] == "historical-qwen" for row in train),
    "hashes": {p.name: hashlib.sha256(p.read_bytes()).hexdigest()
               for p in out.glob("*") if p.name in {"train.jsonl", "validation.jsonl", "tokenizer.json"}},
}
(out / "dataset-manifest.json").write_text(json.dumps(manifest, indent=2), encoding="utf8")
print(json.dumps(manifest))
