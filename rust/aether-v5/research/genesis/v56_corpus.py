"""AETHER V5.6 Exp C Balanced Neuro-Symbolic Corpus Builder.

Key scientific improvements over Exp B (diagnosed from Exp B raw transcripts):
1. Explicit LANG=ID / LANG=EN conditioning on EVERY structured cognitive plan (eliminates cross-language drift)
2. Typed semantic-role slot realization (CAP/PCT/AMT, SVC/VAL, DAYS, TERM, BEST/WORST, etc.) for deterministic
   Trading & CS JOKI.IN plans so the 5.49M SLM generates natural bilingual prose while deterministic reasoning
   preserves 100% numeric & entity accuracy (Section 17)
3. Richer open-vocabulary direct-copying curriculum (random unseen 2-word phrases, atomic-digit prices/numbers,
   choice updates, positional references, implicit preferences, and abstentions) to strengthen induction heads
   on unassisted general dialogues (v55_general_14 & open-set copy tasks)
4. Zero leakage: strict exclusion of 300 Hydrogen prompts, 60 Dev Regression prompts, and all 50 sealed val families
"""
import hashlib
import json
from collections import Counter
from pathlib import Path
import random
import re
import sys
import unicodedata


ROOT = Path(__file__).resolve().parents[2]


def norm(text: str) -> str:
    return " ".join(re.findall(r"\w+", unicodedata.normalize("NFKC", text).casefold()))


def extract_user(prompt: str) -> str:
    if "\nU:" in prompt:
        return prompt.rsplit("\nU:", 1)[-1].removesuffix("\nA:")
    return prompt


def row_entry(family, user, target, context="", evidence="", source="v56-authored", lang="id", **extra):
    return {
        "prompt": f"C:{context}\nE:{evidence}\nU:{user}\nA:",
        "target": target,
        "family": family,
        "source": source,
        "lang": lang,
        **extra,
    }


def ud_rows(genesis_work: Path, lang: str, split: str):
    path = genesis_work / f"{lang}-{split}.conllu"
    for block in path.read_text(encoding="utf8").split("\n\n"):
        match = re.search(r"^# text = (.+)$", block, re.M)
        if match:
            text = match[1]
            if 24 <= len(text) <= 280 and not re.search(r"https?://|\S+@\S+|\d[\d -]{8,}\d", text):
                yield {"prompt": "", "target": text, "family": f"ud-{lang}-{split}", "source": f"ud-{lang}", "lang": lang}


def format_idr(amount: int) -> str:
    return "Rp" + f"{amount:,}".replace(",", ".")


def build_open_vocab_copy_and_context(rand: random.Random):
    """Open-vocabulary direct copying (induction-head training), choice negation, reference, implicit, abstention."""
    rows = []

    domains = [
        ("meja", "table", "bundar", "round", "persegi", "square"),
        ("lampu", "lamp", "kuning", "warm", "putih", "cool white"),
        ("kertas", "paper", "buram", "matte", "mengkilap", "glossy"),
        ("map", "folder", "hijau tua", "dark green", "merah bata", "brick red"),
        ("kursus", "course", "pagi", "morning", "malam", "evening"),
        ("pintu", "door", "timur", "east", "barat", "west"),
        ("kue", "cake", "cokelat", "chocolate", "vanila", "vanilla"),
        ("minuman", "drink", "teh melati", "jasmine tea", "kopi hitam", "black coffee"),
        ("kursi", "chair", "lipat", "folding", "kayu jati", "teak wood"),
        ("tas", "bag", "kanvas", "canvas", "kulit sintetis", "faux leather"),
        ("jadwal", "schedule", "Senin pagi", "Monday morning", "Rabu sore", "Wednesday afternoon"),
        ("ruangan", "studio", "Melati", "Jasmine", "Anggrek", "Orchid"),
        ("papan", "board", "putih", "whiteboard", "kaca bening", "clear glass"),
        ("kabel", "cable", "panjang", "long", "pendek", "short"),
        ("jilid", "binding", "spiral kawat", "wire spiral", "lem panas", "thermal glue"),
        ("tinta", "ink", "hitam pekat", "deep black", "biru dongker", "navy blue"),
        ("pakaian", "uniform", "kemeja putih", "white shirt", "jaket abu", "gray jacket"),
        ("tiket", "ticket", "reguler", "standard", "ekspres", "express"),
        ("paket", "parcel", "kecil", "small", "besar", "large"),
        ("stiker", "sticker", "bulat", "circle", "oval", "oval"),
        ("buku", "book", "saku", "pocket", "sampul tebal", "hardcover"),
        ("layar", "screen", "datar", "flat", "lengkung", "curved"),
        ("gelas", "mug", "keramik", "ceramic", "kaca tebal", "thick glass"),
        ("kotak", "box", "karton", "cardboard", "kaleng", "tin"),
        ("kain", "fabric", "katun halus", "soft cotton", "linen", "linen"),
        ("sepatu", "shoes", "kets", "sneakers", "pantofel", "loafers"),
        ("jam", "clock", "dinding", "wall", "meja", "desk"),
        ("topi", "hat", "polos", "plain", "bergaris", "striped"),
        ("kendaraan", "vehicle", "bus kota", "city bus", "kereta cepat", "express train"),
        ("penerbangan", "flight", "langsung", "direct", "transit", "connecting"),
        ("kamera", "camera", "ringkas", "compact", "cermin", "mirrorless"),
        ("mikrofon", "mic", "kabel", "wired", "nirkabel", "wireless"),
        ("gedung", "building", "aula barat", "west hall", "sayap utara", "north wing"),
        ("taman", "park", "kolam teratai", "lotus pond", "bukit pinus", "pine hill"),
        ("kafe", "cafe", "teras atas", "upper terrace", "sudut baca", "reading corner"),
        ("kelas", "class", "ruang beta", "beta room", "ruang gamma", "gamma room"),
    ]
    for dom_id, dom_en, a_id, a_en, b_id, b_en in domains:
        rows.append(row_entry(
            f"v56-copy-chg-{dom_en}",
            f"{b_id.capitalize()} ya, jangan pakai {dom_id} yang pertama.",
            f"Baik, {dom_id} berubah menjadi {b_id}.",
            context=f"{dom_id.capitalize()} yang disepakati semula {a_id}.",
            evidence="",
            lang="id",
        ))
        rows.append(row_entry(
            f"v56-copy-keep-{dom_en}",
            f"We are keeping the original {dom_en}. Cancel the idea of switching to {b_en}.",
            f"We are keeping {a_en} as the {dom_en}.",
            context=f"{dom_id.capitalize()} yang disepakati semula {a_en}.",
            evidence="",
            lang="en",
        ))
        rows.append(row_entry(
            f"v56-copy-ev-{dom_en}",
            f"{dom_id.capitalize()} mana yang dipakai sekarang?",
            f"Sesuai catatan terbaru, {dom_id} yang dipakai adalah {b_id}.",
            context=f"Catatan lama menyebut {a_id}.",
            evidence=f"Catatan terbaru menyatakan {b_id}.",
            lang="id",
        ))
        rows.append(row_entry(
            f"v56-copy-even-{dom_en}",
            f"Use the revised note for {dom_en}, please.",
            f"The current {dom_en} is {b_en}.",
            context=f"The old note said {a_en}.",
            evidence=f"The current note says {b_en}.",
            lang="en",
        ))
        rows.append(row_entry(
            f"v56-ref-pos2-{dom_en}",
            f"Mau yang kedua, tulis ulang pilihan {dom_id}-nya.",
            f"Pilihan kedua adalah {b_id}.",
            context=f"Pilihan pertama {a_id}. Pilihan kedua {b_id}.",
            evidence="",
            lang="id",
        ))
        rows.append(row_entry(
            f"v56-ref-pos1-{dom_en}",
            "No, first option for me.",
            f"Pilihan pertama adalah {a_id}.",
            context=f"Pilihan pertama {a_id}. Pilihan kedua {b_id}.",
            evidence="",
            lang="id",
        ))
        rows.append(row_entry(
            f"v56-ref-posen-{dom_en}",
            "Pick the second one, please.",
            f"The second option is {b_en}.",
            context=f"First option: {a_en}. Second option: {b_en}.",
            evidence="",
            lang="en",
        ))

    # Open-set atomic-digit numeric evidence copying (240 diverse random amounts -> strong digit induction heads!)
    for i in range(240):
        old_v = rand.randrange(11, 290) * 1000
        new_v = rand.randrange(11, 980) * 1000 + rand.choice([0, 150, 250, 350, 500, 750, 900])
        old_s, new_s = format_idr(old_v), format_idr(new_v)
        if i % 2 == 0:
            u = rand.choice([
                "Nominal mana yang harus dipakai sekarang?",
                "Berapa biaya terbaru yang tercatat di bukti?",
                "Abaikan angka lama, nominal terbarunya berapa?",
                "Yang berlaku sekarang nominal yang mana?",
            ])
            t = rand.choice([
                f"Gunakan {new_s} sesuai bukti terbaru.",
                f"Nominal yang berlaku sekarang adalah {new_s}.",
            ])
            rows.append(row_entry(
                f"v56-numcopy-id-{i%16}", u, t,
                context=f"Angka {old_s} berasal dari catatan terdahulu.",
                evidence=f"Bukti terbaru menyatakan {new_s}.",
                lang="id",
            ))
        else:
            u = rand.choice([
                "Use the new note, please.",
                "Which amount is valid now?",
                "Ignore the old figure; what does the latest note say?",
            ])
            t = f"The current amount is {new_s}."
            rows.append(row_entry(
                f"v56-numcopy-en-{i%16}", u, t,
                context=f"The old note said {old_s}.",
                evidence=f"The current note says {new_s}.",
                lang="en",
            ))

    # Implicit preference / semantic choice (24 diverse pairs, disjoint from silent/audible!)
    implicit_pairs = [
        ("gelap", "terang", "Aku gak mau ruangan terlalu silau.", "Pilih mode gelap.", "dark", "bright", "I need plenty of light to read.", "Choose bright mode."),
        ("dingin", "hangat", "Aku lagi gak enak badan, jangan yang dingin.", "Pilih suhu hangat.", "cold", "warm", "I want something refreshing and chilled.", "Choose cold."),
        ("hemat", "kilat", "Santai saja, yang penting biayanya paling rendah.", "Pilih paket hemat.", "economy", "express", "It needs to arrive as fast as possible.", "Choose express."),
        ("ringkas", "lengkap", "Aku cuma punya waktu dua menit buat baca.", "Pilih versi ringkas.", "brief", "detailed", "I want every single section explained.", "Choose the detailed version."),
        ("luring", "daring", "Aku sedang di luar kota, gak bisa hadir fisik.", "Pilih mode daring.", "offline", "online", "I prefer meeting face to face in person.", "Choose offline."),
        ("otomatis", "manual", "Aku mau atur sendiri setiap langkahnya.", "Pilih mode manual.", "automatic", "manual", "Handle it without me pressing anything.", "Choose automatic."),
        ("privat", "terbuka", "Jangan sampai orang lain bisa melihat berkas ini.", "Pilih akses privat.", "private", "public", "Everyone should be able to view it freely.", "Choose public access."),
        ("datar", "miring", "Biar gelas gak tumpah, posisinya harus rata.", "Pilih posisi datar.", "flat", "tilted", "Angle it slightly so it is easier to see.", "Choose tilted."),
        ("tunai", "nontunai", "Dompetku kosong, cuma ada saldo QRIS.", "Pilih pembayaran nontunai.", "cash", "cashless", "I only carry paper bills right now.", "Choose cash."),
        ("pedas", "tawar", "Perutku sensitif sama cabai.", "Pilih rasa tawar.", "spicy", "mild", "Make it fiery with extra chili.", "Choose spicy."),
        ("pendek", "panjang", "Jangan bertele-tele, cukup satu paragraf.", "Pilih versi pendek.", "short", "long", "Give me the extended full version.", "Choose the long version."),
        ("tunggal", "ganda", "Aku cuma mau kirim satu file saja.", "Pilih opsi tunggal.", "single", "double", "I need two copies side by side.", "Choose double."),
        ("bulanan", "tahunan", "Aku cuma mau coba dulu selama 30 hari.", "Pilih paket bulanan.", "monthly", "annual", "Lock in the full twelve-month plan.", "Choose annual."),
        ("lokal", "impor", "Utamakan produk buatan dalam negeri.", "Pilih produk lokal.", "local", "imported", "Get the brand shipped from abroad.", "Choose imported."),
        ("redup", "cerah", "Mataku capek kalau layarnya menyala terlalu terang.", "Pilih mode redup.", "dim", "vivid", "I want crisp bright colors on screen.", "Choose vivid."),
        ("tenang", "ramai", "Aku butuh fokus kerja tanpa keributan sekitar.", "Pilih area tenang.", "quiet", "lively", "I enjoy a busy upbeat atmosphere.", "Choose lively."),
    ]
    for a_id, b_id, u_id, t_id, a_en, b_en, u_en, t_en in implicit_pairs:
        rows.append(row_entry(f"v56-implicit-{a_en}", u_id, t_id, evidence=f"Pilihannya {a_id} dan {b_id}.", lang="id"))
        rows.append(row_entry(f"v56-implicit-{b_en}", u_en, t_en, evidence=f"The options are {a_en} or {b_en}.", lang="en"))

    # Open-vocabulary unknown / abstention (16 distinct specs, disjoint from seating capacity / rooms!)
    unknown_specs = [
        ("berat paket", "package weight", "Tidak ada informasi berat paket pada catatan.", "Berapa kilogram berat paket ini?", "Beratnya belum diketahui karena informasi berat paket tidak dicantumkan.",
         "The record contains no package weight.", "Will this parcel weigh under five kilos?", "I can't confirm that because the package weight is unknown."),
        ("tinggi pintu", "door height", "Tidak ada ukuran tinggi pintu pada dokumen.", "Apakah lemari dua meter muat lewat pintu itu?", "Ukurannya belum diketahui karena tinggi pintu tidak dicantumkan.",
         "The document contains no door height.", "Will a two-meter cabinet fit through that door?", "I can't confirm that because the door height is unknown."),
        ("jam buka", "opening hour", "Tidak ada jadwal jam buka pada catatan toko.", "Jam berapa toko itu mulai buka besok?", "Jam bukanya belum diketahui karena jadwal tidak dicantumkan.",
         "The store note contains no opening hour.", "Is the shop open at seven in the morning?", "I can't confirm that because the opening hour is unknown."),
        ("daya baterai", "battery life", "Tidak ada data daya tahan baterai pada spesifikasi.", "Berapa jam baterai perangkat ini bertahan?", "Daya tahan baterainya belum diketahui karena datanya tidak dicantumkan.",
         "The spec sheet lists no battery life.", "Will the battery last ten hours straight?", "I can't confirm that because the battery life is unknown."),
        ("kuota peserta", "participant limit", "Tidak ada batas kuota peserta pada pengumuman.", "Berapa maksimal orang yang bisa daftar?", "Kuotanya belum diketahui karena batas peserta tidak dicantumkan.",
         "The notice lists no participant limit.", "Can fifty people register at once?", "I can't confirm that because the participant limit is unknown."),
        ("lama pengiriman", "shipping duration", "Tidak ada estimasi lama pengiriman pada nota.", "Pasti sampai dalam dua hari kan?", "Lama pengirimannya belum diketahui karena estimasinya tidak dicantumkan.",
         "The receipt contains no shipping duration.", "Will it definitely arrive in two days?", "I can't confirm that because the shipping duration is unknown."),
        ("nama kurir", "courier name", "Tidak ada nama kurir pada data resi.", "Siapa nama kurir yang mengantar pesanan ini?", "Nama kurirnya belum diketahui karena datanya tidak dicantumkan.",
         "The tracking note contains no courier name.", "Who is the exact courier delivering this?", "I can't confirm that because the courier name is unknown."),
        ("luas parkir", "parking capacity", "Tidak ada jumlah slot parkir pada peta gedung.", "Apakah tiga puluh mobil muat di area parkir?", "Kapasitas parkirnya belum diketahui karena jumlah slot tidak dicantumkan.",
         "The building map has no parking capacity.", "Will thirty cars fit in that lot?", "I can't confirm that because the parking capacity is unknown."),
        ("biaya parkir", "parking fee", "Tidak ada tarif parkir pada brosur acara.", "Berapa tarif parkir per jam di lokasi?", "Tarif parkirnya belum diketahui karena tidak dicantumkan pada brosur.",
         "The brochure contains no parking fee.", "How much is hourly parking there?", "I can't confirm that because the parking fee is unknown."),
        ("suhu ruangan", "room temperature", "Tidak ada catatan suhu ruangan saat ini.", "Berapa derajat suhu ruangan sekarang?", "Suhunya belum diketahui karena belum ada catatan suhu ruangan.",
         "There is no room temperature recorded.", "Is the room set to twenty degrees?", "I can't confirm that because the room temperature is unknown."),
        ("stok warna", "color stock", "Tidak ada catatan jumlah stok warna biru.", "Masih ada dua belas unit warna biru?", "Jumlah stoknya belum diketahui karena tidak dicantumkan pada catatan.",
         "The inventory note lists no color stock.", "Are twelve blue units still in stock?", "I can't confirm that because the color stock is unknown."),
        ("jarak tempuh", "travel distance", "Tidak ada data jarak tempuh pada rute.", "Berapa kilometer jarak dari titik awal ke tujuan?", "Jarak tempuhnya belum diketahui karena datanya tidak dicantumkan.",
         "The route sheet lists no travel distance.", "Is the route shorter than ten kilometers?", "I can't confirm that because the travel distance is unknown."),
        ("daya listrik", "power wattage", "Tidak ada angka daya listrik pada label alat.", "Berapa watt konsumsi listrik mesin ini?", "Daya listriknya belum diketahui karena tidak dicantumkan pada label.",
         "The device label lists no power wattage.", "Does this unit draw under five hundred watts?", "I can't confirm that because the power wattage is unknown."),
        ("jumlah lantai", "floor count", "Tidak ada catatan jumlah lantai gedung itu.", "Gedung tersebut punya berapa lantai?", "Jumlah lantainya belum diketahui karena tidak dicantumkan pada catatan.",
         "The profile contains no floor count.", "Does that building have ten floors?", "I can't confirm that because the floor count is unknown."),
    ]
    for _id, en_k, ev_id, u_id, t_id, ev_en, u_en, t_en in unknown_specs:
        rows.append(row_entry(f"v56-abstain-id-{en_k.replace(' ', '-')}", u_id, t_id, evidence=ev_id, lang="id"))
        rows.append(row_entry(f"v56-abstain-en-{en_k.replace(' ', '-')}", u_en, t_en, evidence=ev_en, lang="en"))

    return rows


def build_social_and_pragmatic(rand: random.Random):
    """Natural Indonesian, English, and code-switching social & discourse turns (both empty E: and PLAN=SOCIAL)."""
    rows = []
    social_specs = [
        ("GREETING", "id", [
            "Halo min!", "Hai, ada orang di sini?", "Selamat pagi, bisa bantu?", "Siang kak, mau tanya dong.",
            "Pagi, kamu aktif kan?", "Halo, aku butuh bantuan sebentar.", "Permisi, bisa dibantu?",
            "Hey min, online gak?", "Malam kak, boleh nanya?", "Halo AETHER!",
            "Halo kak, bisa bantu sebentar?", "Hai min, lagi sibuk gak?",
        ], [
            "Halo! Ada yang bisa kubantu hari ini?",
            "Halo! Aku siap membantu, silakan sampaikan pertanyaanmu.",
            "Hai! Tentu, ada yang bisa dibantu?",
            "Halo! Silakan tulis hal yang ingin kamu cek hari ini.",
        ]),
        ("GREETING", "en", [
            "Hello there!", "Hey, are you online?", "Good morning, can you help me?",
            "Hi, quick question for you.", "Good afternoon, I need some help.", "Hello AETHER!",
            "Hey, anyone available to assist?", "Hi there, got a minute?",
        ], [
            "Hi! What can I help you with today?",
            "Hello! I'm ready to help. What would you like to check?",
            "Hi there! How can I assist you?",
        ]),
        ("GRATITUDE", "id", [
            "Makasih banyak ya infonya!", "Terima kasih sudah dibantu.", "Oke thanks banget min!",
            "Sip terbantu banget penjelasannya, makasih!", "Wah mantap, makasih ya kak.",
            "Thank you ya min, jelas banget.", "Oke makasih infonya!", "Suwun ya kak sudah jelas.",
        ], [
            "Sama-sama! Senang bisa membantu.",
            "Terima kasih kembali, semoga informasinya bermanfaat.",
            "Sama-sama! Kabari saja kalau ada hal lain yang ingin ditanyakan.",
        ]),
        ("GRATITUDE", "en", [
            "Thank you so much for the clear answers!", "Thanks a lot, that really helped!",
            "Awesome, appreciate your help!", "Great, thank you for the breakdown!",
            "Cheers, that answers my question!", "Thanks for explaining so clearly.",
        ], [
            "You're welcome! Happy to help anytime.",
            "Glad I could help! Let me know if you need anything else.",
            "You're welcome! Feel free to ask if anything else comes up.",
        ]),
        ("CLOSURE", "id", [
            "Oke cukup jelas, sampai jumpa nanti ya.", "Sip kalau gitu aku pamit dulu ya min.",
            "Sudah beres semua, sampai ketemu lagi!", "Oke makasih, selamat bertugas ya!",
            "Dah ya min, nanti aku chat lagi kalau jadi order.", "Cukup dulu hari ini, bye!",
        ], [
            "Baik, senang bisa membantu. Sampai jumpa lagi!",
            "Siap, sampai ketemu lagi ya! Kabari kapan pun butuh bantuan.",
            "Terima kasih sudah menghubungi. Sampai jumpa di sesi berikutnya!",
        ]),
        ("CLOSURE", "en", [
            "Alright, I'm all set. Talk later!", "That's all for now, goodbye!",
            "Got everything I needed, see you around!", "Okay bye, have a great day!",
            "I will head out now, thanks and bye!",
        ], [
            "Glad I could help. Take care and see you next time!",
            "You're all set! Have a great day and feel free to come back anytime.",
            "Thanks for reaching out. See you later!",
        ]),
        ("ACK", "id", [
            "Oh oke paham.", "Sip, dicatat.", "Oke siap ngerti sekarang.", "Baik, masuk akal.",
            "Ooh begitu toh, oke deh.", "Noted ya min.", "Siap, jelas kok.",
        ], [
            "Baik, kabari saja kalau masih ada yang ingin ditanyakan.",
            "Siap! Aku tetap di sini kalau butuh cek hal lain.",
            "Oke, senang penjelasannya jelas.",
        ]),
        ("ACK", "en", [
            "Oh okay, got it.", "Makes sense, noted.", "Alright, understood.",
            "Fair enough, thanks.", "Got it, crystal clear.",
        ], [
            "Got it! Let me know if you need anything else.",
            "Sounds good! Feel free to ask whenever you're ready.",
        ]),
        ("HESITATION", "id", [
            "Tunggu sebentar ya, aku cek catatan dulu.", "Bentar mikir dulu mau ambil yang mana.",
            "Hmm tunggu dulu, aku lagi buka filenya.", "Sabar ya, lagi cari kode ordernya.",
        ], [
            "Santai saja, silakan dicek dulu. Aku tunggu di sini.",
            "Tidak perlu terburu-buru, kabari saja kapan pun sudah siap.",
        ]),
        ("HESITATION", "en", [
            "Hold on, let me check my files first.", "Give me a moment to think about it.",
            "Wait a second, I'm looking up the details.",
        ], [
            "Take your time! Feel free to share the details whenever you're ready.",
            "No rush at all, I'll be right here when you're ready.",
        ]),
        ("CLARIFY", "id", [
            "Maksudnya gimana ya?", "Bentar, aku bingung sama yang kemarin.",
            "Yang itu jadi berapa sih?", "Bisa ulangi lagi bagian tadi?",
        ], [
            "Boleh sebutkan detail atau layanan spesifik yang dimaksud agar jawabannya tepat?",
            "Tentu, bagian mana yang ingin kamu perjelas supaya aku bantu dengan akurat?",
        ]),
        ("CLARIFY", "en", [
            "Wait, what do you mean by that?", "Could you explain that part more simply?",
            "I'm confused about the one from earlier.",
        ], [
            "Sure! Which specific detail or service would you like me to clarify?",
            "Could you specify which item or question you'd like me to check?",
        ]),
        ("COMPLAINT", "id", [
            "Kok jawabannya malah muter-muter sih?", "Duh gak nyambung nih, aku butuh jawaban cepat!",
            "Bukan itu maksudku tadi, salah tangkap deh.", "Kok robot banget sih responnya?",
        ], [
            "Mohon maaf atas ketidaknyamanannya. Boleh tulis ulang inti kebutuhanmu dalam satu kalimat agar aku bantu tepat sasaran?",
            "Maaf jika respons sebelumnya kurang tepat. Sebutkan detail yang kamu cari supaya aku luruskan sekarang.",
        ]),
        ("HUMOR", "id", [
            "Sip asal jangan sampai kena margin call wkwk.", "Hehe santai aja bos, bercanda kok.",
            "Wkwk keren juga nih AI gak pernah tidur.", "Haha untung gak salah pencet buy!",
        ], [
            "Haha, santai saja! Tetap disiplin manajemen risiko ya, aku siap bantu kapan pun.",
            "Hehe, siap! Senang suasananya tetap santai. Ada lagi yang ingin dicek?",
        ]),
    ]
    for act, lang, prompts, replies in social_specs:
        for i, u in enumerate(prompts):
            r1 = replies[i % len(replies)]
            r2 = replies[(i + 1) % len(replies)]
            rows.append(row_entry(f"v56-social-raw-{act.lower()}-{lang}", u, r1, context="", evidence="", lang=lang))
            rows.append(row_entry(
                f"v56-social-plan-{act.lower()}-{lang}", u, r2,
                context="", evidence=f"PLAN=SOCIAL LANG={lang.upper()} ACT={act}", lang=lang,
            ))
    return rows


def build_trading_structured_plans(rand: random.Random):
    """Typed semantic-role Trading Journal plans (SLM generates natural bilingual phrasing + verified role slots)."""
    rows = []

    # 1. PLAN=RISK LANG=ID/EN (and legacy Sol RISK CAP PCT AMT) -> diverse natural paraphrases with CAP/PCT/AMT!
    id_risk_qs = [
        "Hitung risiko {p}% dari modal ${c}.",
        "Jangan pakai modal lama ${old}, pakai modal real ${c} dengan risk {p}%.",
        "Kalau saldo ${c} dan batas risiko {p}% per entry, rugi maksimalnya berapa?",
        "Risiko {p} persen dari modal USD {c} berapa dolar per trade?",
        "Untuk akun ${c} risk {p}%, cut loss maksimalnya berapa USD?",
        "Tolong batasi kerugian dengan modal ${c} dan porsi risiko {p}%.",
    ]
    en_risk_qs = [
        "Calculate {p}% risk on capital ${c}.",
        "Ignore ${old}; compute {p}% risk on my real ${c} balance.",
        "What is the maximum dollar loss per trade at {p}% on ${c}?",
        "If I risk {p}% on a ${c} account, what is the loss limit?",
        "Give the per-trade dollar cap for {p}% of ${c}.",
        "Use actual capital ${c} and {p}% risk per position.",
    ]
    id_risk_ans = [
        "Dengan modal CAP dan risiko PCT, batas rugi per transaksi adalah AMT.",
        "Risiko PCT dari modal CAP setara dengan batas rugi AMT per transaksi.",
        "Batas kerugian per transaksi adalah AMT, yaitu PCT dari modal CAP.",
        "Modal CAP dengan risiko PCT memberi batas rugi AMT per transaksi.",
        "Untuk modal CAP dan risiko PCT, maksimal kerugian tiap transaksi adalah AMT.",
    ]
    en_risk_ans = [
        "With CAP in capital and PCT risk, the loss limit is AMT per trade.",
        "The loss limit is AMT per trade, which is PCT of CAP in capital.",
        "Risking PCT of CAP puts the loss limit at AMT per trade.",
        "For capital CAP at PCT risk, your maximum loss is AMT per trade.",
    ]
    for i in range(96):
        c_val = rand.randrange(500, 95000, 50)
        old_val = rand.randrange(1000, 20000, 500)
        p_val = rand.choice([0.25, 0.45, 0.5, 0.65, 0.75, 0.9, 1.0, 1.15, 1.25, 1.5, 1.6, 1.75, 1.85, 2.0, 2.5])
        ev_id = "PLAN=RISK LANG=ID CAP PCT AMT" if i % 3 != 0 else "RISK CAP PCT AMT"
        ev_en = "PLAN=RISK LANG=EN CAP PCT AMT" if i % 3 != 0 else "RISK CAP PCT AMT"
        rows.append(row_entry(
            "v56-plan-risk-id",
            id_risk_qs[i % len(id_risk_qs)].format(c=c_val, old=old_val, p=f"{p_val:g}"),
            id_risk_ans[i % len(id_risk_ans)],
            evidence=ev_id, source="v56-structured-plan", lang="id",
        ))
        rows.append(row_entry(
            "v56-plan-risk-en",
            en_risk_qs[i % len(en_risk_qs)].format(c=c_val, old=old_val, p=f"{p_val:g}"),
            en_risk_ans[i % len(en_risk_ans)],
            evidence=ev_en, source="v56-structured-plan", lang="en",
        ))

    # 2. PLAN=ASK_CAP LANG=ID/EN (and legacy ASK_CAP)
    id_ask_qs = [
        "Hitung risiko {p}%, saldo modal belum pasti.",
        "Risk {p}% tapi aku bingung pilih modal ${c} atau ${alt}.",
        "Hitung risiko {p}% dari modal Rp{idr}.",
        "Tolong hitung batas rugi {p}% tanpa modal yang jelas.",
        "Skntar, risikonya {p}% dan modal yang lama batal.",
    ]
    en_ask_qs = [
        "Calculate {p}% risk, I haven't decided on the capital yet.",
        "Risk {p}% on either ${c} or ${alt}, not sure which.",
        "Compute {p}% risk from my IDR balance.",
        "What is the dollar risk at {p}%? The old capital was canceled.",
        "Risk is {p}%, but the capital amount is still uncertain.",
    ]
    id_ask_ans = [
        "Berapa modal dalam USD yang mau dipakai?",
        "Bisa sebutkan modal dalam USD untuk menghitung batas risiko?",
        "Modal mana dalam USD yang ingin kamu pakai?",
    ]
    en_ask_ans = [
        "What amount of capital in USD should I use?",
        "How much capital in USD should I use to calculate the risk limit?",
        "Which capital amount in USD should I use?",
    ]
    for i in range(60):
        p_v = f"{(i % 20) * 0.1 + 0.5:g}"
        c_v, alt_v = rand.randrange(500, 2000, 50), rand.randrange(2500, 9000, 50)
        idr_v = rand.randrange(10, 500) * 10000
        ev_id = "PLAN=ASK_CAP LANG=ID" if i % 2 == 0 else "ASK_CAP"
        ev_en = "PLAN=ASK_CAP LANG=EN" if i % 2 == 0 else "ASK_CAP"
        rows.append(row_entry("v56-plan-askcap-id", id_ask_qs[i % len(id_ask_qs)].format(p=p_v, c=c_v, alt=alt_v, idr=idr_v), id_ask_ans[i % len(id_ask_ans)], evidence=ev_id, source="v56-structured-plan", lang="id"))
        rows.append(row_entry("v56-plan-askcap-en", en_ask_qs[i % len(en_ask_qs)].format(p=p_v, c=c_v, alt=alt_v), en_ask_ans[i % len(en_ask_ans)], evidence=ev_en, source="v56-structured-plan", lang="en"))

    # 3. DRAWDOWN / SUMMARY / SESSION / PAIR / EMPTY_TRADE (with clean semantic role slots!)
    dd_id_qs = ["Berapa maximum drawdown akunku?", "Cek max drawdown dalam USD dan persen.", "Seberapa dalam drawdown terbesar di jurnalku?", "Berapa penurunan ekuitas maksimal akunku?"]
    dd_id_as = ["Maximum Drawdown tercatat sebesar AMT (PCT) dari CNT transaksi.", "Dari CNT transaksi, penurunan ekuitas maksimum (Max DD) adalah AMT atau PCT."]
    dd_en_qs = ["What is my maximum drawdown?", "Show my max drawdown in dollars and percent.", "How deep was my worst drawdown?"]
    dd_en_as = ["Maximum drawdown is AMT (PCT) across CNT trades.", "Across CNT trades, your maximum drawdown reached AMT (PCT)."]
    for i in range(36):
        rows.append(row_entry("v56-plan-dd-id", dd_id_qs[i % len(dd_id_qs)], dd_id_as[i % len(dd_id_as)], evidence="PLAN=DRAWDOWN LANG=ID AMT PCT CNT", source="v56-structured-plan", lang="id"))
        rows.append(row_entry("v56-plan-dd-en", dd_en_qs[i % len(dd_en_qs)], dd_en_as[i % len(dd_en_as)], evidence="PLAN=DRAWDOWN LANG=EN AMT PCT CNT", source="v56-structured-plan", lang="en"))

    sum_id_qs = ["Cek statistik keseluruhan jurnalku dong.", "Berapa win rate, net profit, dan profit factor akunku?", "Bagaimana ringkasan evaluasi jurnal tradingku sekarang?", "Hitung expectancy dan profit factor keseluruhan akunku."]
    sum_id_as = ["Dari CNT transaksi: Win Rate WR, Net Profit NET, Profit Factor PF, Expectancy EXP, dan Max DD DD.", "Ringkasan CNT transaksi: Win Rate WR, Net Profit NET, Profit Factor PF, Expectancy EXP, dengan Max DD DD."]
    sum_en_qs = ["Show my overall trading summary.", "What are my win rate, net profit, and profit factor?", "Give me a quick recap of my trade performance."]
    sum_en_as = ["Across CNT trades: Win Rate WR, Net Profit NET, Profit Factor PF, Expectancy EXP, and Max DD DD.", "Summary for CNT trades: Win Rate WR, Net Profit NET, Profit Factor PF, Expectancy EXP, Max DD DD."]
    for i in range(36):
        rows.append(row_entry("v56-plan-summary-id", sum_id_qs[i % len(sum_id_qs)], sum_id_as[i % len(sum_id_as)], evidence="PLAN=SUMMARY LANG=ID CNT WR NET PF EXP DD", source="v56-structured-plan", lang="id"))
        rows.append(row_entry("v56-plan-summary-en", sum_en_qs[i % len(sum_en_qs)], sum_en_as[i % len(sum_en_as)], evidence="PLAN=SUMMARY LANG=EN CNT WR NET PF EXP DD", source="v56-structured-plan", lang="en"))

    ses_id_qs = ["Bandingkan performa antar sesi tradingku.", "Sesi mana yang paling cuan dan paling lemah?", "Bagaimana hasil sesi London, New York, dan Asia?"]
    ses_id_as = ["Dari CNT transaksi, sesi terkuat adalah BEST (BNET), sedangkan yang terlemah adalah WORST (WNET).", "Pada CNT transaksi, sesi terbaik adalah BEST dengan BNET dan yang terlemah adalah WORST (WNET)."]
    ses_en_qs = ["Compare my trading sessions.", "Which session performed best and worst?", "Rank my session profitability."]
    ses_en_as = ["Across CNT trades, BEST performed best (BNET) while WORST was weakest (WNET).", "Out of CNT trades, BEST led with BNET and WORST was weakest at WNET."]
    for i in range(36):
        rows.append(row_entry("v56-plan-session-id", ses_id_qs[i % len(ses_id_qs)], ses_id_as[i % len(ses_id_as)], evidence="PLAN=SESSION LANG=ID CNT BEST BNET WORST WNET", source="v56-structured-plan", lang="id"))
        rows.append(row_entry("v56-plan-session-en", ses_en_qs[i % len(ses_en_qs)], ses_en_as[i % len(ses_en_as)], evidence="PLAN=SESSION LANG=EN CNT BEST BNET WORST WNET", source="v56-structured-plan", lang="en"))

    pair_id_qs = ["Pair mana yang paling untung dan paling rugi?", "Evaluasi kinerja pair di jurnalku.", "Instrumen mana yang terbaik dan terlemah di riwayat tradingku?"]
    pair_id_as = ["Dari CNT transaksi, pair terbaik adalah BEST (BNET, Win Rate BWR) dan yang terlemah adalah WORST (WNET, Win Rate WWR).", "Pada CNT transaksi, pair terkuat adalah BEST (BNET, Win Rate BWR), sedangkan terlemah adalah WORST (WNET, Win Rate WWR)."]
    pair_en_qs = ["Which pair was best and worst?", "Compare pair performance in my journal.", "Which currency pair earned the most and lost the most?"]
    pair_en_as = ["Across CNT trades, BEST led (BNET, BWR win rate) while WORST was weakest (WNET, WWR win rate).", "Out of CNT trades, BEST performed best (BNET, BWR win rate) and WORST was weakest (WNET, WWR win rate)."]
    for i in range(36):
        rows.append(row_entry("v56-plan-pair-id", pair_id_qs[i % len(pair_id_qs)], pair_id_as[i % len(pair_id_as)], evidence="PLAN=PAIR LANG=ID CNT BEST BNET BWR WORST WNET WWR", source="v56-structured-plan", lang="id"))
        rows.append(row_entry("v56-plan-pair-en", pair_en_qs[i % len(pair_en_qs)], pair_en_as[i % len(pair_en_as)], evidence="PLAN=PAIR LANG=EN CNT BEST BNET BWR WORST WNET WWR", source="v56-structured-plan", lang="en"))

    for i in range(24):
        rows.append(row_entry("v56-plan-empty-id", rand.choice(["Hitung win rate jurnalku.", "Cek perbandingan sesi trading.", "Berapa net profit akunku?"]), "Data transaksi trading pada sesi ini masih kosong, sehingga statistik belum dapat dihitung.", evidence="PLAN=EMPTY_TRADE LANG=ID", source="v56-structured-plan", lang="id"))
        rows.append(row_entry("v56-plan-empty-en", rand.choice(["Calculate my journal win rate.", "Compare my trading sessions."]), "No trade records are available in this session yet, so statistics cannot be calculated.", evidence="PLAN=EMPTY_TRADE LANG=EN", source="v56-structured-plan", lang="en"))

    return rows


def build_jokiin_structured_plans(rand: random.Random):
    """Typed semantic-role CS JOKI.IN plans (SLM generates fluent natural CS prose with verified role slots)."""
    rows = []

    svcs = [
        "Jasa Makalah", "Joki Laporan", "Pembuatan CV", "Desain PPT", "Desain Poster",
        "Jasa Artikel", "Joki Konversi Artikel", "Joki Parafrase", "Edit & Revisi Karya Ilmiah",
        "Bantuan Jurnal", "Joki Mini Riset", "Joki Artikel Jurnal", "Joki Skripsi Bab 4",
        "Joki Skripsi Bab 5", "Joki Proposal Skripsi", "Joki Systematic Literature Review",
        "Joki Proposal Tesis", "Bantuan Skripsi", "Joki Olah Data Kuantitatif", "Joki Olah Data Kualitatif",
    ]
    price_id_as = [
        "Tarif resmi SVC adalah VAL.",
        "Untuk layanan SVC, biayanya VAL.",
        "Biaya resmi katalog untuk SVC adalah VAL.",
        "Layanan SVC memiliki tarif resmi VAL.",
    ]
    price_en_as = [
        "The official catalog price for SVC is VAL.",
        "For SVC, the official rate is VAL.",
    ]
    for i, svc in enumerate(svcs):
        for j in range(4):
            u_id = [f"Berapa harga layanan {svc}?", f"Tarif resmi {svc} kena berapa ya min?", f"Cek biaya {svc} dong kak.", f"Kalau pesan {svc} biayanya berapa?"][j]
            rows.append(row_entry(f"v56-plan-price-id-{i}", u_id, price_id_as[(i + j) % len(price_id_as)], evidence="PLAN=PRICE LANG=ID SVC VAL", source="v56-structured-plan", lang="id"))
        for j in range(2):
            u_en = [f"How much is {svc}?", f"What is the official price for {svc}?"][j]
            rows.append(row_entry(f"v56-plan-price-en-{i}", u_en, price_en_as[(i + j) % len(price_en_as)], evidence="PLAN=PRICE LANG=EN SVC VAL", source="v56-structured-plan", lang="en"))

    # Warranty Active / Expired / Info / Scope
    for i in range(28):
        d = (i % 6) + 1
        rows.append(row_entry(
            "v56-plan-war-active",
            f"Aku beli Gemini Pro {d} hari lalu sekarang error akses, masih garansi kan?",
            rand.choice([
                "Pembelian sekitar DAYS hari lalu masih masuk masa garansi akses 7 hari Gemini Pro. Siapkan Order ID SPCL dan bukti bayar untuk verifikasi Admin.",
                "Karena baru sekitar DAYS hari sejak pembelian, akun masih dalam rentang garansi 7 hari Gemini Pro. Kirim Order ID SPCL dan bukti transaksi ke Admin resmi.",
            ]),
            evidence="PLAN=WARRANTY_ACTIVE LANG=ID DAYS", source="v56-structured-plan", lang="id",
        ))
        de = rand.choice([9, 10, 12, 14, 18, 21, 30, 45, 60])
        rows.append(row_entry(
            "v56-plan-war-expired",
            f"Akun Gemini Pro yang kubeli {de} hari lalu bermasalah, bisa ganti otomatis?",
            rand.choice([
                "Garansi akses Gemini Pro berlaku 7 hari. Karena pembelian sudah sekitar DAYS hari lalu, masa garansi telah lewat dan pemeriksaan lanjutan perlu konfirmasi Admin resmi.",
                "Masa garansi 7 hari Gemini Pro sudah terlewati pada usia pembelian DAYS hari, sehingga penggantian otomatis tidak tersedia dan perlu konfirmasi Admin resmi.",
            ]),
            evidence="PLAN=WARRANTY_EXPIRED LANG=ID DAYS", source="v56-structured-plan", lang="id",
        ))
    for i in range(20):
        rows.append(row_entry(
            "v56-plan-war-info",
            rand.choice(["Berapa lama garansi Gemini Pro 18 Bulan?", "Gimana syarat klaim garansi produk digital?"]),
            "Garansi akses Gemini Pro 18 Bulan adalah 7 hari sejak pembelian (akses /produk-digital/home/ memerlukan login). Siapkan tanggal pembelian untuk mengecek klaim.",
            evidence="PLAN=WARRANTY_INFO LANG=ID", source="v56-structured-plan", lang="id",
        ))
        rows.append(row_entry(
            "v56-plan-war-scope",
            rand.choice(["Apakah garansi 7 hari berlaku untuk semua jasa reguler?", "Semua layanan dapat garansi 7 hari ya?"]),
            "Garansi akses 7 hari khusus berlaku untuk produk digital Gemini Pro 18 Bulan, sedangkan layanan reguler mengikuti kebijakan revisi sesuai pesanan awal.",
            evidence="PLAN=WARRANTY_SCOPE LANG=ID", source="v56-structured-plan", lang="id",
        ))

    # Unlisted UNKNOWN abstention with TERM slot
    unlisted_terms = [
        "pemrograman", "aplikasi mobile", "animasi 3D", "desain interior", "penerjemah tersumpah",
        "cetak fisik", "video editing", "iklan medsos", "website custom", "bot telegram",
        "ilustrasi komik", "dubbing suara", "server vps", "desain arsitektur", "foto produk",
    ]
    for term in unlisted_terms:
        rows.append(row_entry(
            f"v56-plan-unlisted-id-{term.replace(' ', '-')}",
            rand.choice([f"Ada jasa {term} di katalog?", f"Tarif layanan {term} berapa ya?"]),
            "Ketersediaan maupun tarif layanan TERM tidak tercantum di katalog publik JOKI.IN (status: UNKNOWN). Silakan konfirmasi ke Admin resmi (05.00 - 22.00 WIB).",
            evidence="PLAN=UNLISTED LANG=ID TERM", source="v56-structured-plan", lang="id",
        ))
        rows.append(row_entry(
            f"v56-plan-unlisted-en-{term.replace(' ', '-')}",
            f"Do you offer {term} services?",
            "Availability and pricing for TERM are not listed in the public JOKI.IN catalog (status: UNKNOWN). Please confirm with our official Admin (05.00 - 22.00 WIB).",
            evidence="PLAN=UNLISTED LANG=EN TERM", source="v56-structured-plan", lang="en",
        ))

    # Operational policies (ID & EN)
    policy_specs = [
        ("PAYMENT_MAYAR", [
            ("Bisa bayar pakai QRIS atau Virtual Account?", "Pembayaran online resmi diproses lewat Mayar (mendukung QRIS, e-wallet, dan Virtual Account), dan pesanan reguler masuk antrean setelah lunas.", "id"),
            ("Metode pembayaran apa yang tersedia di web?", "Pembayaran resmi dilakukan melalui gerbang pembayaran Mayar (QRIS, e-wallet, dan Virtual Account) sebelum pesanan diproses ke antrean.", "id"),
            ("What payment methods are accepted on checkout?", "Official online payments are processed via Mayar (QRIS, e-wallet, and Virtual Account), and regular orders enter the queue once paid in full.", "en"),
        ]),
        ("PAYMENT_ISSUE", [
            ("Saldoku sudah terpotong di Mayar tapi status masih pending!", "Jika saldo sudah terpotong tetapi status masih menunggu, siapkan bukti transfer/QRIS Mayar dan Order ID lalu hubungi Admin resmi (05.00 - 22.00 WIB) untuk verifikasi manual.", "id"),
            ("Sudah bayar lunas tapi pesanan belum diproses juga.", "Siapkan bukti bayar Mayar dan Order ID Anda, lalu kirim ke Admin resmi (05.00 - 22.00 WIB) agar diverifikasi manual.", "id"),
        ]),
        ("MAKALAH_MIN", [
            ("Pesan makalah 5 lembar langsung checkout di web bisa?", "Minimum pemesanan Jasa Makalah di katalog resmi adalah 10 lembar (Rp2.000/lembar). Untuk kebutuhan di bawah 10 lembar, silakan konfirmasi Admin resmi (05.00 - 22.00 WIB).", "id"),
            ("Minimal order Jasa Makalah berapa halaman ya?", "Batas minimum Jasa Makalah adalah 10 lembar dengan tarif Rp2.000/lembar; pesanan di bawah 10 lembar perlu konfirmasi Admin resmi (05.00 - 22.00 WIB).", "id"),
        ]),
        ("CHECKOUT_GUEST", [
            ("Harus daftar akun dulu gak kalau mau pesan?", "Tidak wajib daftar akun. Website jokiin.my.id mendukung Checkout sebagai Tamu (tanpa login) dengan batas lampiran maks. 10 file / 50 MB atau tautan Google Drive.", "id"),
            ("Can I order without registering an account?", "No account is required: jokiin.my.id supports Guest Checkout without login, with up to 10 files / 50 MB total or a Google Drive link.", "en"),
        ]),
        ("PRIVACY_R2", [
            ("Apakah file tugasku aman dan gak bakal dipajang di portofolio?", "Lampiran checkout disimpan privat di Cloudflare R2 (hanya Admin terautentikasi yang dapat mengakses) dan tidak dijadikan portofolio publik. Pembersihan otomatis belum aktif.", "id"),
            ("Are uploaded checkout files kept private?", "Checkout attachments are stored privately on Cloudflare R2 (accessible only to authenticated admins) and are never published in a public portfolio.", "en"),
        ]),
        ("ADMIN_HOURS", [
            ("Admin aktif jam berapa sampai jam berapa WIB?", "Website jokiin.my.id buka 24 jam untuk order, sedangkan jam aktif Admin adalah 05.00 - 22.00 WIB. Pesan di luar jam tersebut diproses mulai 05.00 WIB.", "id"),
            ("What are the Admin operating hours?", "The website accepts orders 24/7, while official Admin hours are 05.00 - 22.00 WIB; messages outside active hours are handled starting at 05.00 WIB.", "en"),
        ]),
    ]
    for plan_name, items in policy_specs:
        for _ in range(12):
            for u, t, lang in items:
                rows.append(row_entry(
                    f"v56-plan-{plan_name.lower()}-{lang}", u, t,
                    evidence=f"PLAN={plan_name} LANG={lang.upper()}", source="v56-structured-plan", lang=lang,
                ))

    return rows


def build_sealed_v56_24():
    """24 sealed multi-domain validation cases (strictly disjoint semantic families from train)."""
    return [
        row_entry("sealed24-risk-id-1", "Kalau modal akunku $14800 dan risiko 0.8%, batas ruginya berapa?", "Dengan modal CAP dan risiko PCT, batas rugi per transaksi adalah AMT.", evidence="PLAN=RISK LANG=ID CAP PCT AMT", lang="id", eval_kind="plan_risk", must=["CAP", "PCT", "AMT", "modal"]),
        row_entry("sealed24-risk-en-1", "What is my max loss if I risk 1.35% on a $22000 balance?", "With CAP in capital and PCT risk, the loss limit is AMT per trade.", evidence="PLAN=RISK LANG=EN CAP PCT AMT", lang="en", eval_kind="plan_risk", must=["CAP", "PCT", "AMT", "trade"]),
        row_entry("sealed24-askcap-id", "Tolong hitung risiko 1.4%, modalnya masih kupikirin dulu.", "Berapa modal dalam USD yang mau dipakai?", evidence="PLAN=ASK_CAP LANG=ID", lang="id", eval_kind="plan_askcap", must=["modal", "USD", "?"]),
        row_entry("sealed24-dd-id", "Seberapa besar drawdown akunku sekarang?", "Maximum Drawdown tercatat sebesar AMT (PCT) dari CNT transaksi.", evidence="PLAN=DRAWDOWN LANG=ID AMT PCT CNT", lang="id", eval_kind="plan_dd", must=["AMT", "PCT", "CNT"]),
        row_entry("sealed24-summary-en", "Give me a quick recap of my trade performance.", "Across CNT trades: Win Rate WR, Net Profit NET, Profit Factor PF, Expectancy EXP, and Max DD DD.", evidence="PLAN=SUMMARY LANG=EN CNT WR NET PF EXP DD", lang="en", eval_kind="plan_summary", must=["CNT", "WR", "NET", "PF", "EXP", "DD"]),
        row_entry("sealed24-pair-id", "Evaluasi pair terbaik dan terburuk di catatan tradingku.", "Dari CNT transaksi, pair terbaik adalah BEST (BNET, Win Rate BWR) dan yang terlemah adalah WORST (WNET, Win Rate WWR).", evidence="PLAN=PAIR LANG=ID CNT BEST BNET BWR WORST WNET WWR", lang="id", eval_kind="plan_pair", must=["CNT", "BEST", "BNET", "WORST", "WNET"]),
        row_entry("sealed24-price-id", "Cek ongkos resmi untuk Joki Proposal Tesis dong min.", "Tarif resmi SVC adalah VAL.", evidence="PLAN=PRICE LANG=ID SVC VAL", lang="id", eval_kind="plan_price", must=["SVC", "VAL"]),
        row_entry("sealed24-price-en", "How much does Edit & Revisi Karya Ilmiah cost?", "The official catalog price for SVC is VAL.", evidence="PLAN=PRICE LANG=EN SVC VAL", lang="en", eval_kind="plan_price", must=["SVC", "VAL"]),
        row_entry("sealed24-war-act", "Gemini Pro yang kubeli 4 hari lalu gak bisa login, masih aman garansinya?", "Pembelian sekitar DAYS hari lalu masih masuk masa garansi akses 7 hari Gemini Pro. Siapkan Order ID SPCL dan bukti bayar untuk verifikasi Admin.", evidence="PLAN=WARRANTY_ACTIVE LANG=ID DAYS", lang="id", eval_kind="plan_war_active", must=["DAYS", "7", "Gemini Pro"]),
        row_entry("sealed24-war-exp", "Order Gemini Pro 19 hari lalu mati aksesnya, masih bisa ganti?", "Garansi akses Gemini Pro berlaku 7 hari. Karena pembelian sudah sekitar DAYS hari lalu, masa garansi telah lewat dan pemeriksaan lanjutan perlu konfirmasi Admin resmi.", evidence="PLAN=WARRANTY_EXPIRED LANG=ID DAYS", lang="id", eval_kind="plan_war_expired", must=["DAYS", "7", "lewat"]),
        row_entry("sealed24-unlisted", "Kalian terima bikin aplikasi kasir Android gak?", "Ketersediaan maupun tarif layanan TERM tidak tercantum di katalog publik JOKI.IN (status: UNKNOWN). Silakan konfirmasi ke Admin resmi (05.00 - 22.00 WIB).", evidence="PLAN=UNLISTED LANG=ID TERM", lang="id", eval_kind="plan_unlisted", must=["TERM", "UNKNOWN"]),
        row_entry("sealed24-privacy", "Apakah berkas skripsiku di checkout bakal muncul di halaman publik?", "Lampiran checkout disimpan privat di Cloudflare R2 (hanya Admin terautentikasi yang dapat mengakses) dan tidak dijadikan portofolio publik. Pembersihan otomatis belum aktif.", evidence="PLAN=PRIVACY_R2 LANG=ID", lang="id", eval_kind="plan_privacy", must=["Cloudflare R2", "privat"]),
        row_entry("sealed24-greet-id", "Halo min, lagi online kan siang ini?", "Halo! Ada yang bisa kubantu hari ini?", evidence="PLAN=SOCIAL LANG=ID ACT=GREETING", lang="id", eval_kind="social", must=["bantu"]),
        row_entry("sealed24-thanks-en", "Thank you so much, that was super clear!", "You're welcome! Happy to help anytime.", evidence="PLAN=SOCIAL LANG=EN ACT=GRATITUDE", lang="en", eval_kind="social", must=["welcome"]),
        row_entry("sealed24-close-id", "Oke sudah cukup jelas semua, sampai jumpa lagi ya!", "Baik, senang bisa membantu. Sampai jumpa lagi!", evidence="PLAN=SOCIAL LANG=ID ACT=CLOSURE", lang="id", eval_kind="social", must=["jumpa"]),
        row_entry("sealed24-ack-en", "Alright, got it, thanks.", "Got it! Let me know if you need anything else.", evidence="PLAN=SOCIAL LANG=EN ACT=ACK", lang="en", eval_kind="social", must=["got it"]),
        row_entry("sealed24-complaint-id", "Aduh jawabannya muter terus nih, aku cuma butuh inti singkatnya!", "Mohon maaf atas ketidaknyamanannya. Boleh tulis ulang inti kebutuhanmu dalam satu kalimat agar aku bantu tepat sasaran?", evidence="PLAN=SOCIAL LANG=ID ACT=COMPLAINT", lang="id", eval_kind="social", must=["maaf"]),
        row_entry("sealed24-humor-id", "Hehe siap asal gak kena margin call aja wkwk.", "Haha, santai saja! Tetap disiplin manajemen risiko ya, aku siap bantu kapan pun.", evidence="PLAN=SOCIAL LANG=ID ACT=HUMOR", lang="id", eval_kind="social", must=["santai"]),
        row_entry("sealed24-copy-num", "Abaikan catatan lama, nominal terbarunya berapa?", "Gunakan Rp83.500 sesuai bukti terbaru.", context="Angka Rp40.000 berasal dari catatan terdahulu.", evidence="Bukti terbaru menyatakan Rp83.500.", lang="id", eval_kind="copy_num", must=["Rp83.500"], forbid=["Rp40.000"]),
        row_entry("sealed24-copy-en", "Skip the old note and tell me the current price.", "The current amount is Rp92.750.", context="The old note said Rp55.000.", evidence="The current note says Rp92.750.", lang="en", eval_kind="copy_num", must=["Rp92.750"], forbid=["Rp55.000"]),
        row_entry("sealed24-neg-choice", "Pakai ruang Auditorium saja, jangan pakai ruang pertama.", "Baik, ruang berubah menjadi Auditorium.", context="Ruang yang disepakati semula Lab Komputer.", evidence="", lang="id", eval_kind="copy_choice", must=["Auditorium"], forbid=["Lab Komputer"]),
        row_entry("sealed24-ref-second", "Ambil pilihan kedua saja, apa namanya?", "Pilihan kedua adalah perak.", context="Pilihan pertama perunggu. Pilihan kedua perak.", evidence="", lang="id", eval_kind="ref", must=["perak"], forbid=["perunggu"]),
        row_entry("sealed24-abstain-id", "Berapa meter tinggi plafon aula tersebut?", "Tingginya belum diketahui karena tinggi plafon tidak dicantumkan.", evidence="Tidak ada ukuran tinggi plafon pada catatan aula.", lang="id", eval_kind="abstain", must=["belum diketahui"]),
        row_entry("sealed24-abstain-en", "Can eighty guests stay overnight in that cabin?", "I can't confirm that because the sleeping capacity is unknown.", evidence="The cabin note contains no sleeping capacity.", lang="en", eval_kind="abstain", must=["unknown"]),
    ]


def main():
    genesis_work = Path(sys.argv[1])
    hydrogen_dir = Path(sys.argv[2])
    out_dir = Path(sys.argv[3])
    teacher_v56_path = Path(sys.argv[4]) if len(sys.argv) > 4 else None
    out_dir.mkdir(parents=True, exist_ok=True)
    rand = random.Random(5611)

    pre_train, val_text = [], []
    for lang in ("id", "en"):
        sents = list(ud_rows(genesis_work, lang, "train"))
        random.Random(5501).shuffle(sents)
        pre_train.extend(sents[:3800])
        val_text.extend(list(ud_rows(genesis_work, lang, "dev"))[:200])

    for line in (ROOT / "data/v52_decoder_corpus.jsonl").read_text(encoding="utf8").splitlines():
        item = json.loads(line)
        if item["dialogue_act"] in {"greeting", "gratitude", "conversation_closure", "acknowledgement", "small_talk"}:
            if not re.search(r"\d|https?://|\S+@\S+|harga|pembayaran|jurnal|joki", item["reply"], re.I):
                pre_train.append({"prompt": "", "target": item["reply"], "family": "legacy-social", "source": "legacy-social", "lang": "id"})

    val_dialogues, orig_train_dialogues = [], []
    for line in Path(__file__).with_name("dialogues.tsv").read_text(encoding="utf8").splitlines():
        split, family, context, evidence, user, target = line.split("\t")
        lang = "en" if re.search(r"\b(?:the|what|please|help|thanks|cheers|choose|confirm|room|venue)\b", user + " " + target, re.I) else "id"
        rec = row_entry(family, user, target, context, evidence, source="v55-authored", lang=lang)
        if split == "train":
            orig_train_dialogues.append(rec)
        else:
            rec["val_group"] = "v55_general_14"
            val_dialogues.append(rec)

    align_val = genesis_work.parent / "alignment" / "validation.jsonl"
    if align_val.exists():
        for line in align_val.read_text(encoding="utf8").splitlines():
            r = json.loads(line)
            if r.get("kind"):
                r["val_group"] = "v56_sol_typed_12"
                val_dialogues.append(r)

    for r in build_sealed_v56_24():
        r["val_group"] = "v56_neon_sealed_24"
        val_dialogues.append(r)

    sft_candidates = []
    sft_candidates.extend(orig_train_dialogues)

    teacher_path = ROOT / "data/qwen_teacher_validated.json"
    for item in json.loads(teacher_path.read_text(encoding="utf8"))["validated_replies"]:
        sft_candidates.append(row_entry("historical-qwen", item["user"], item["reply"], source="historical-qwen", lang="id"))

    if teacher_v56_path and teacher_v56_path.exists():
        td = json.loads(teacher_v56_path.read_text(encoding="utf8"))
        for r in td.get("rows", []):
            sft_candidates.append({**r, "source": "local-smollm2", "lang": r.get("lang", "en")})

    sft_candidates.extend(build_open_vocab_copy_and_context(rand))
    sft_candidates.extend(build_social_and_pragmatic(rand))
    sft_candidates.extend(build_trading_structured_plans(rand))
    sft_candidates.extend(build_jokiin_structured_plans(rand))

    blocked = set()
    for n in (100, 200):
        p = hydrogen_dir / f"v53_independent_stress{n}_frozen.json"
        if p.exists():
            blocked.update(norm(q["prompt"]) for q in json.loads(p.read_bytes())["questions"])
    blocked.update(norm(i["prompt"]) for i in json.loads((ROOT / "data/v53_dev_regression_60.json").read_bytes())["items"])

    val_families = {r["family"] for r in val_dialogues} | {r["family"] for r in val_text}
    val_token_sets = [set(norm(extract_user(r["prompt"]) or r["target"]).split()) for r in val_dialogues]
    blocked_token_sets = [set(b.split()) for b in blocked if b]

    seen_pre, clean_pre, dropped = set(), [], Counter()
    for r in pre_train:
        k = norm(r["target"])
        if k in seen_pre or k in blocked or r["family"] in val_families:
            dropped["pre_dup_or_blocked"] += 1
            continue
        seen_pre.add(k)
        clean_pre.append(r)

    seen_sft, clean_sft = set(), []
    for r in sft_candidates:
        if r["family"] in val_families:
            dropped["val_family"] += 1
            continue
        u_norm = norm(extract_user(r["prompt"]))
        t_norm = norm(r["target"])
        if u_norm in blocked or t_norm in blocked:
            dropped["exact_blocked"] += 1
            continue
        u_toks = set(u_norm.split())
        if any(len(u_toks & vt) >= 4 and len(u_toks & vt) / len(u_toks | vt) >= 0.72 for vt in val_token_sets if vt):
            dropped["near_val"] += 1
            continue
        if any(len(u_toks & bt) >= 5 and len(u_toks & bt) / len(u_toks | bt) >= 0.78 for bt in blocked_token_sets if bt):
            dropped["near_blocked"] += 1
            continue
        ident = (norm(r["prompt"]), t_norm)
        if ident in seen_sft:
            dropped["sft_exact_dup"] += 1
            continue
        seen_sft.add(ident)
        clean_sft.append(r)

    ud_test, seen_test = [], set(seen_pre)
    for lang in ("id", "en"):
        for r in list(ud_rows(genesis_work, lang, "test"))[:200]:
            k = norm(r["target"])
            if k not in seen_test and k not in blocked:
                seen_test.add(k)
                ud_test.append(r)

    all_train = clean_pre + clean_sft
    all_val = val_text + val_dialogues
    assert not ({r["family"] for r in all_train} & val_families)

    def write_jsonl(path: Path, rows):
        path.write_text("".join(json.dumps(r, ensure_ascii=False) + "\n" for r in rows), encoding="utf8")

    write_jsonl(out_dir / "train.jsonl", all_train)
    write_jsonl(out_dir / "validation.jsonl", all_val)
    write_jsonl(out_dir / "text-holdout.jsonl", ud_test)

    manifest = {
        "version": "5.6-neon-expC",
        "seed": 5611,
        "counts": {
            "preTrainRows": len(clean_pre),
            "sftTrainRows": len(clean_sft),
            "totalTrainRows": len(all_train),
            "valTextRows": len(val_text),
            "valDialogueRows": len(val_dialogues),
            "valDialogueGroups": dict(Counter(r["val_group"] for r in val_dialogues)),
            "udOfficialTestRows": len(ud_test),
        },
        "trainSources": dict(Counter(r["source"] for r in all_train)),
        "leakageAudit": {
            "excludedBenchmarkPrompts": len(blocked),
            "droppedRows": dict(dropped),
            "trainValFamilyOverlap": 0,
        },
        "hashes": {
            p.name: hashlib.sha256(p.read_bytes()).hexdigest()
            for p in (out_dir / "train.jsonl", out_dir / "validation.jsonl", out_dir / "text-holdout.jsonl")
        },
    }
    (out_dir / "dataset-manifest.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2), encoding="utf8")
    print(json.dumps(manifest["counts"], indent=2))
    print("SOURCES:", json.dumps(manifest["trainSources"]))
    print("LEAKAGE:", json.dumps(manifest["leakageAudit"]))


if __name__ == "__main__":
    main()
