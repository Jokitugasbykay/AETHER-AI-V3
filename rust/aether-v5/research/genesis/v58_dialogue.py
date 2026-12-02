"""Small authored dialogue extension for the compatible Neon continuation."""
import json
import shutil
import sys
from pathlib import Path

original, output = map(Path, sys.argv[1:])
output.mkdir(parents=True, exist_ok=True)
families = {
    "opening": [
        ("", "Selamat sore, boleh ngobrol?", "Halo! Apa yang bisa kubantu?"),
        ("", "Pagi, aku baru sampai.", "Selamat pagi! Ada yang bisa kubantu?"),
        ("", "Hey, good evening to you.", "Hi! What can I help you with?"),
    ],
    "accept-offer": [
        ("Halo. Ada yang bisa kubantu?", "Iya nih, aku perlu bantuan.", "Boleh, kamu butuh bantuan apa?"),
        ("Selamat pagi! Apa yang bisa kubantu?", "Boleh, aku punya pertanyaan.", "Silakan, apa yang ingin kamu tanyakan?"),
        ("Hi! What can I help with?", "Yes, I've got a quick question.", "Of course. What would you like to ask?"),
    ],
    "missing-selection": [
        ("", "Aku kepikiran buat order satu layanan.", "Layanan apa yang ingin kamu pesan?"),
        ("", "I would like to place an order.", "What service would you like to order?"),
        ("", "Pingin daftar salah satu jasanya nih.", "Mau dibantu pilih layanan yang mana?"),
    ],
    "clarify-reference": [
        ("Ada dua opsi yang sedang dibahas.", "Ambil yang itu aja, deh.", "Kamu maksud opsi yang pertama atau yang kedua?"),
        ("We discussed two drafts.", "Can we go with the earlier one?", "Which draft do you mean?"),
        ("Tadi kita bahas dua metode berbeda.", "Yang satunya berlaku juga?", "Yang kamu maksud metode yang mana?"),
    ],
    "evidence-uncertainty": [
        ("Reno menyebut waktu mulai belum ditetapkan.", "Jadi mulai hari Senin?", "Belum ada kepastian kapan mulainya."),
        ("The fixture says approval is pending.", "Is it already approved?", "Approval is still pending."),
        ("Ada opsi A dan B. Skor opsi B belum ada.", "Mana yang lebih cocok?", "Skor opsi B belum ada, jadi belum cukup untuk membandingkan."),
    ],
}
added = []
for family, examples in families.items():
    for context, user, reply in examples:
        added.append({"prompt": f"C:{context}\nE:\nU:{user}\nA:", "target": reply,
                      "family": f"v58-authored-{family}", "source": "v58-authored"})


def user_text(prompt):
    return prompt.rsplit("\nU:", 1)[-1].removesuffix("\nA:").strip().casefold()


train = (original / "train.jsonl").read_text(encoding="utf8")
seen = {user_text(json.loads(line)["prompt"]) for line in train.splitlines()}
for line in (original / "validation.jsonl").read_text(encoding="utf8").splitlines():
    seen.add(user_text(json.loads(line)["prompt"]))
users = [user_text(row["prompt"]) for row in added]
assert len(set(users)) == len(users) and not set(users) & seen
(output / "train.jsonl").write_text(train + "".join(json.dumps(row, ensure_ascii=False) + "\n"
                                                    for row in added), encoding="utf8")
for name in ("validation.jsonl", "text-holdout.jsonl"):
    shutil.copyfile(original / name, output / name)
(output / "provenance.json").write_text(json.dumps({
    "source": "New synthetic authoring for V5.8 plus V5.7 inherited corpus",
    "addedRows": len(added), "families": sorted(families), "exactNormalizedUserOverlap": 0,
    "userExamplesAndHydrogen": "Excluded from training. Paraphrase overlap not exhaustively audited."
}, indent=2), encoding="utf8")
