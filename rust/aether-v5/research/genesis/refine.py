"""Add synthetic grounded instructions using a separate dataset directory."""
import hashlib
import json
from pathlib import Path
import random
import sys

base, out = map(Path, sys.argv[1:3])
out.mkdir(exist_ok=True)
train = (base / "train.jsonl").read_bytes()
validation = (base / "validation.jsonl").read_bytes()
rand = random.Random(5511)
rows = []


def add(family, context, evidence, user, reply):
    rows.append(dict(prompt=f"C:{context}\nE:{evidence}\nU:{user}\nA:",
                     target=reply, family="replay-" + family, source="authored-synthetic"))


topics = [
    ("kemasan", "kardus", "amplop"), ("jadwal piket", "Rabu", "Jumat"),
    ("media", "kertas", "kanvas"), ("bingkai", "kayu", "aluminium"),
    ("modul", "matematika", "bahasa"), ("lampu", "redup", "terang"),
    ("rak", "tinggi", "sedang"), ("jalur", "timur", "barat"),
    ("minuman", "teh", "air mineral"), ("tirai", "tipis", "tebal"),
    ("audio", "mono", "stereo"), ("menu", "sup", "salad"),
]
for topic, a, b in topics:
    for old, new in ((a, b), (b, a)):
        context = f"Catatan awal {topic}: {old}."
        fact = f"{topic.capitalize()} yang disetujui: {new}."
        for question in (
            f"Tulis pilihan {topic} pada bukti, jangan pakai catatan lama.",
            f"Jadi {topic}-nya {old}? Cek keputusan terbaru dulu.",
            f"Kalau keputusan awal batal, {topic} yang dikonfirmasi apa?",
        ):
            add("choice-" + topic, context, fact, question, fact)
        add("choice-" + topic, context, fact, f"Which {topic} choice is approved now?", f"The approved choice is {new}.")

for unit, noun in (("meter", "panjang"), ("menit", "durasi"), ("lembar", "jumlah halaman"),
                   ("liter", "volume"), ("gram", "massa"), ("hari", "masa pelaksanaan")):
    for _ in range(12):
        old, new = rand.sample(range(2, 40), 2)
        fact = f"{noun.capitalize()} yang tercatat adalah {new} {unit}."
        add("measurement-" + unit, f"Perkiraan awal {old} {unit}.", fact,
            f"Abaikan perkiraan awal. Apa {noun} menurut hasil pengukuran?", fact)
        add("measurement-" + unit, "", f"Catatan {noun} belum diisi.",
            f"Bisa memastikan {noun} tepatnya {old} {unit}?", f"{noun.capitalize()} belum bisa dipastikan tanpa catatan.")

for greeting in ("Halo teman", "Hei, baru online", "Selamat sore", "Pagi, bisa tanya?", "Halo, aku perlu bantuan"):
    add("social-id", "", "", greeting, "Halo! Aku siap membantu.")
for thanks in ("Terima kasih atas waktunya", "Makasih banyak, sudah cukup", "Makasih, aku terbantu", "Aku sudah paham, trims"):
    add("thanks-id", "", "", thanks, "Sama-sama! Senang bisa membantu.")
for greeting in ("Good morning, can you help?", "Hello, are you available?", "Hello, I have a question."):
    add("social-en", "", "", greeting, "Hi! What can I help you with?")
for thanks in ("Thank you, that clarifies it.", "Thanks for helping me understand.", "I appreciate your help today."):
    add("thanks-en", "", "", thanks, "You're welcome! Happy to help.")

unique = {json.dumps(row, ensure_ascii=False) for row in rows}
augmented = train + "".join(line + "\n" for line in sorted(unique)).encode()
(out / "train.jsonl").write_bytes(augmented)
(out / "validation.jsonl").write_bytes(validation)
(out / "tokenizer.json").write_bytes((base / "tokenizer.json").read_bytes())
(out / "refinement-manifest.json").write_text(json.dumps({
    "syntheticRows": len(unique), "families": len({row["family"] for row in rows}),
    "trainSha256": hashlib.sha256(augmented).hexdigest(),
    "unchangedValidationSha256": hashlib.sha256(validation).hexdigest(),
}, indent=2), encoding="utf8")
