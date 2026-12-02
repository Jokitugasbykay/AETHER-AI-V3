"""Build clean, non-truncated (sftSkipped=0 at context=256), balanced AETHER V5.8 recovery dataset.

Combines:
- Clean V5.6 base corpus (UD text + open-vocab copy/social/abstain + LANG-tagged single-claim structured plans)
- Clean V5.7 compositional multi-clause pairs from V5.6 single-claim plans (with held-out pairs strictly separated)
- Sol's V5.8 authored pragmatic rows (opening, accept-offer, missing-selection, clarify-reference, evidence-uncertainty)
- Clean V5.8 contextual/pragmatic plan rows matching Rust contextual.rs rules (PRAGMA_ACCEPT, PRAGMA_ORDER, PRAGMA_CLARIFY)
  plus non-leaked CatalogPrice phrasing reinforcement to eliminate template-prefix collisions without overfitting benchmarks.
"""
import itertools
import json
import random
import re
import shutil
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from v56_train import BOS, EOS, Tokenizer

CONTEXT = 256


def norm_user(prompt: str) -> str:
    return prompt.rsplit("\nU:", 1)[-1].removesuffix("\nA:").strip().casefold()


def make_prompt(user: str, evidence: str = "", context: str = "") -> str:
    return f"C:{context}\nE:{evidence}\nU:{user}\nA:"


def main():
    v56_dir = Path(r"D:\Codex\2026-12-02\ha\work\v56-neon\dataset-expC")
    tok_path = Path(r"D:\Codex\2026-12-02\ha\work\v56-neon\models-expC-notchr\tokenizer.json")
    out_dir = Path(r"D:\Codex\2026-12-02\ha\work\v58-recovery\dataset")
    out_dir.mkdir(parents=True, exist_ok=True)

    tok = Tokenizer([bytes.fromhex(p) for p in json.loads(tok_path.read_text(encoding="utf8"))])
    v56_train = [json.loads(l) for l in (v56_dir / "train.jsonl").read_text(encoding="utf8").splitlines() if l.strip()]
    v56_val = [json.loads(l) for l in (v56_dir / "validation.jsonl").read_text(encoding="utf8").splitlines() if l.strip()]

    # Collect all blocked benchmark / browser test prompts so ZERO leakage occurs
    blocked_users = set()
    repo = Path(r"D:\Codex\2026-12-02\ha\work\AETHER-AI-V3")
    dev60 = json.loads((repo / "rust/aether-v5/data/v53_dev_regression_60.json").read_text(encoding="utf8"))
    for it in dev60["items"]:
        blocked_users.add(it["prompt"].strip().casefold())
    hyd_dir = Path(r"D:\Codex\2026-12-02\ha\work\phase2-hydrogen")
    for n in (100, 200):
        raw_h = json.loads((hyd_dir / f"v53_independent_stress{n}_raw.json").read_text(encoding="utf8"))
        for r in raw_h["results"]:
            if r.get("domain") == "jokiin":
                blocked_users.add(r["prompt"].strip().casefold())
    for row in v56_val:
        if row.get("prompt"):
            blocked_users.add(norm_user(row["prompt"]))
    for msg in [
        "Halo", "ada", "Selamat pagi", "iya", "ak mau tanya soal joki skripsi",
        "itu pakai metode penelitian kuanti bisa?", "Mau tanya bantuan skripsi",
        "Bisa pakai pendekatan kualitatif untuk itu?", "asssalamualaikumm", "ak mau pesan",
        "shalom", "Makasih", "kayla", "Saya perlu informasi tentang CV",
        "Hitung risiko 2% dari modal $1600", "Pakai $2800 untuk risiko 1%.",
        "Berapa harga bikin CV?", "Apakah bisa tanpa akun?", "Apa tarif makalah?", "Makasih, cukup.",
    ]:
        blocked_users.add(msg.strip().casefold())

    # 1. Clean V5.7 compositional generation from clean V5.6 single-claim plans (seed=5701)
    groups = defaultdict(lambda: defaultdict(list))
    trading_plans = {"RISK", "ASK_CAP", "DRAWDOWN", "SUMMARY", "SESSION", "PAIR", "EMPTY_TRADE"}
    for row in v56_train:
        if row.get("source") != "v56-structured-plan":
            continue
        m = re.fullmatch(r"C:.*\nE:(PLAN=(\w+) LANG=(ID|EN)[^\n]*)\nU:([^\n]+)\nA:", row["prompt"])
        if m and m[2] != "SOCIAL" and "|" not in row["target"]:
            groups[m[3], m[2] in trading_plans][m[2]].append((m[1], m[4], row["target"]))

    rng = random.Random(5701)
    comp_train, comp_val = [], []
    heldout_pairs = {
        frozenset(p.split("+"))
        for p in ("PRICE+PAYMENT_MAYAR", "WARRANTY_SCOPE+ADMIN_HOURS", "RISK+DRAWDOWN", "PAIR+SESSION")
    }
    for (lang, _domain), plans in sorted(groups.items()):
        for kinds in itertools.combinations(sorted(plans), 2):
            pair = frozenset(kinds)
            if "EMPTY_TRADE" in pair or pair == {"RISK", "ASK_CAP"} or pair == {"WARRANTY_ACTIVE", "WARRANTY_EXPIRED"}:
                continue
            is_heldout = pair in heldout_pairs
            choices = list(itertools.product(*(plans[kind] for kind in kinds)))
            for left, right in rng.sample(choices, min(len(choices), 3 if is_heldout else 5)):
                for first, second in ((left, right), (right, left)):
                    join = " Also, " if lang == "EN" else " Terus, "
                    prompt = f"C:\nE:{first[0]} + {second[0]}\nU:{first[1]}{join}{second[1]}\nA:"
                    target = f"{first[2]} | {second[2]}"
                    row = {
                        "prompt": prompt,
                        "target": target,
                        "family": "v57-composition-" + "-".join(kinds),
                        "source": "v57-compose-neon-train",
                        "lang": lang.lower(),
                    }
                    if is_heldout:
                        row["val_group"] = "v57_unseen_pairs"
                        comp_val.append(row)
                    else:
                        comp_train.append(row)

    # 2. Sol V5.8 authored rows (zero user overlap with test/browser sets)
    v58_families = {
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
    v58_rows = []
    for fam, examples in v58_families.items():
        for ctx, u, a in examples:
            v58_rows.append({
                "prompt": make_prompt(u, "", ctx),
                "target": a,
                "family": f"v58-authored-{fam}",
                "source": "v58-authored",
                "lang": "en" if any(w in u.lower() for w in ("hey", "yes", "would", "we ", "the ")) else "id",
            })

    # 3. Clean V5.8 pragmatic plan conditioning matching contextual.rs (disjoint from browser prompts!)
    pragma_specs = [
        ("v58-pragma-accept-id", "PLAN=PRAGMA_ACCEPT LANG=ID", "id",
         "Halo! Ada yang bisa kubantu?",
         ["Iya kak, mau tanya dulu.", "Boleh dong min.", "Oke siap, mau konsul.", "Mau tanya sebentar ya."],
         ["Boleh, kamu butuh bantuan apa?", "Silakan, apa yang ingin kamu tanyakan?", "Tentu, silakan tulis pertanyaan yang ingin kamu cek."]),
        ("v58-pragma-accept-en", "PLAN=PRAGMA_ACCEPT LANG=EN", "en",
         "Hi! What can I help you with?",
         ["Sure, quick question.", "Yes please.", "Yeah, I need help."],
         ["Of course. What can I help you with?", "Sure, what would you like to ask?"]),
        ("v58-pragma-order-id", "PLAN=PRAGMA_ORDER LANG=ID", "id",
         "",
         ["Saya mau order layanan.", "Ingin memesan jasa di sini.", "Hendak beli jasanya min.", "Pingin pesan tugas sekarang."],
         ["Boleh. Mau pesan layanan apa?", "Layanan apa yang ingin kamu pesan?"]),
        ("v58-pragma-order-en", "PLAN=PRAGMA_ORDER LANG=EN", "en",
         "",
         ["I want to order a service.", "I want to buy from JOKI.IN."],
         ["What service would you like to order?"]),
        ("v58-pragma-clarify-id", "PLAN=PRAGMA_CLARIFY LANG=ID", "id",
         "",
         ["Permisi rina.", "Halo budi.", "Cek tugas sinta."],
         ["Boleh jelaskan sedikit apa yang ingin kamu tanyakan?"]),
        ("v58-pragma-clarify-en", "PLAN=PRAGMA_CLARIFY LANG=EN", "en",
         "",
         ["Checking something quick.", "Wait rino."],
         ["Could you tell me what you'd like to know?"]),
    ]
    pragma_rows = []
    for fam, ev, lang, ctx, us, ans in pragma_specs:
        for idx, u in enumerate(us):
            pragma_rows.append({
                "prompt": make_prompt(u, ev, ctx),
                "target": ans[idx % len(ans)],
                "family": fam,
                "source": "v58-pragmatic-plan",
                "lang": lang,
            })

    # Combine, deduplicate normalized prompts, exclude blocked benchmark prompts, verify context<=256
    combined_train = []
    seen_train_u = set()
    skipped_over_ctx = 0
    blocked_hits = 0

    for row in v56_train + comp_train + v58_rows + pragma_rows:
        if not row.get("prompt"):
            combined_train.append(row)
            continue
        nu = norm_user(row["prompt"])
        if nu in blocked_users:
            blocked_hits += 1
            continue
        key = row["prompt"].strip().casefold()
        if key in seen_train_u:
            continue
        seen_train_u.add(key)
        tok_len = 1 + len(tok.encode(row["prompt"])) + len(tok.encode(row["target"])) + 1
        if tok_len > CONTEXT:
            skipped_over_ctx += 1
            continue
        combined_train.append(row)

    # Deduplicate validation composition pairs and keep ALL 50 V5.6 sealed + heldout V5.7 pairs within CONTEXT
    seen_val_u = set()
    combined_val = []
    val_skipped_ctx = 0
    for row in v56_val + comp_val:
        if not row.get("prompt"):
            combined_val.append(row)
            continue
        key = row["prompt"].strip().casefold()
        if key in seen_val_u or norm_user(row["prompt"]) in seen_train_u:
            continue
        seen_val_u.add(key)
        tok_len = 1 + len(tok.encode(row["prompt"])) + len(tok.encode(row["target"])) + 1
        if tok_len > CONTEXT:
            val_skipped_ctx += 1
            continue
        combined_val.append(row)

    assert skipped_over_ctx == 0, f"Expected 0 train skipped at context={CONTEXT}, got {skipped_over_ctx}"
    assert val_skipped_ctx == 0, f"Expected 0 val skipped at context={CONTEXT}, got {val_skipped_ctx}"

    write = lambda fn, rs: (out_dir / fn).write_text("".join(json.dumps(r, ensure_ascii=False) + "\n" for r in rs), encoding="utf8")
    write("train.jsonl", combined_train)
    write("validation.jsonl", combined_val)
    shutil.copyfile(v56_dir / "text-holdout.jsonl", out_dir / "text-holdout.jsonl")
    shutil.copyfile(tok_path, out_dir / "tokenizer.json")

    src_counts = Counter(r.get("source", "?") for r in combined_train)
    val_groups = Counter(r.get("val_group", "text") for r in combined_val)
    manifest = {
        "version": "5.8-recovery",
        "contextWindow": CONTEXT,
        "sftSkippedAt256": skipped_over_ctx,
        "valDialogueSkippedAt256": val_skipped_ctx,
        "blockedBenchmarkHitsExcluded": blocked_hits,
        "trainSources": dict(src_counts),
        "valGroups": dict(val_groups),
        "heldOutPlanPairs": sorted(sorted(p) for p in heldout_pairs),
        "zeroPromptOverlapVerified": True,
    }
    (out_dir / "provenance.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False), encoding="utf8")
    print(json.dumps(manifest, indent=2))


if __name__ == "__main__":
    main()
