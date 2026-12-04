#![forbid(unsafe_code)]

use aether_core::{
    CognitiveIntent, DialogueAct, DomainId, InterpretationConfidence, TypoAnalysis, TypoCandidate,
    TypoKind,
};

#[derive(Debug, Clone, Default)]
pub struct TypoContextHint {
    pub domain: Option<DomainId>,
    pub active_service: Option<String>,
    pub active_product: Option<String>,
    pub active_pair: Option<String>,
    pub active_session: Option<String>,
    pub last_intent: Option<CognitiveIntent>,
    pub last_act: Option<DialogueAct>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LexCategory {
    Social,
    General,
    Jokiin,
    Trading,
    English,
}

#[derive(Clone, Copy)]
struct LexEntry {
    word: &'static str,
    cat: LexCategory,
    weight: f32,
}

macro_rules! lex {
    ($cat:expr, $w:expr, [$($word:literal),* $(,)?]) => {
        &[$(LexEntry { word: $word, cat: $cat, weight: $w }),*]
    };
}

const LEX_SOCIAL: &[LexEntry] = lex!(
    LexCategory::Social,
    0.08,
    [
        "halo", "hai", "pagi", "siang", "sore", "malam", "selamat", "permisi", "shalom",
        "assalamualaikum", "makasih", "terima", "kasih", "sama", "sampai", "jumpa", "ketemu",
        "bye", "dadah", "kabar", "lapar", "makan", "minum", "capek", "lelah", "bosan", "mager",
        "santai", "maaf", "oke", "okey", "baik", "siap", "paham", "mengerti", "setuju", "lanjut",
        "terimakasih", "hello", "good", "morning", "thanks", "welcome", "hungry", "tired",
    ]
);

const LEX_GENERAL: &[LexEntry] = lex!(
    LexCategory::General,
    0.07,
    [
        "aku", "saya", "kamu", "anda", "kita", "apa", "apakah", "siapa", "kapan", "dimana",
        "gimana", "bagaimana", "kenapa", "mengapa", "berapa", "mana", "cara", "caranya", "bisa",
        "dapat", "boleh", "tidak", "bukan", "jangan", "tanpa", "wajib", "harus", "perlu",
        "mau", "ingin", "butuh", "tanya", "nanya", "bantu", "bantuan", "tolong", "kasih",
        "cek", "lihat", "kirim", "buat", "bikin", "ubah", "ganti", "gabung", "bandingkan",
        "perbandingan", "hitung", "hitungkan", "pakai", "jelaskan", "sebutkan", "mulai",
        "selesai", "tadi", "dulu", "sekarang", "nanti", "besok", "kemarin", "minggu", "bulan",
        "hari", "jam", "menit", "lalu", "depan", "yang", "dan", "atau", "tapi", "tetapi",
        "kalau", "jika", "misal", "untuk", "dari", "dengan", "pada", "tentang", "soal",
        "ada", "belum", "sudah", "masih", "lagi", "sangat", "banget", "cuma", "hanya",
        "lebih", "kurang", "paling", "semua", "semuanya", "pertama", "kedua", "lain",
        "murah", "termurah", "terbaik", "terburuk", "bagus", "cepat", "lama", "baru", "real",
        "resmi", "aman", "jelas", "tepat", "maksud", "maksudnya", "topik", "hal",
        "sesuai", "konfirmasi", "benar", "salah",
    ]
);

const LEX_JOKIIN: &[LexEntry] = lex!(
    LexCategory::Jokiin,
    0.09,
    [
        "jokiin", "joki", "layanan", "jasa", "katalog", "daftar", "paket", "harga", "harganya",
        "tarif", "tarifnya", "biaya", "biayanya", "ongkos", "total", "totalnya", "diskon",
        "promo", "kupon", "voucher", "potongan", "gratis", "bayar", "pembayaran", "transfer",
        "mayar", "qris", "ewallet", "cicilan", "paylater", "setengah", "separuh", "lunas",
        "pending", "menunggu", "gagal", "terpotong", "bukti", "kode", "nomor", "pesanan",
        "pesan", "order", "status", "lacak", "progres", "checkout", "tamu", "akun", "login",
        "registrasi", "detail", "tugas", "judul", "deadline", "tenggat", "catatan", "lampiran",
        "file", "ukuran", "upload", "google", "drive", "privasi", "privat", "publik", "disebar",
        "portofolio", "rahasia", "hapus", "simpan", "cloudflare", "supabase", "gmail",
        "skripsi", "tesis", "makalah", "artikel", "jurnal", "laporan", "proposal", "poster",
        "presentasi", "powerpoint", "resume", "editing", "parafrase", "proofreading",
        "turnitin", "similarity", "plagiasi", "plagiarisme", "kemiripan", "olah", "data",
        "kuantitatif", "kualitatif", "statistik", "konversi", "riset", "review", "metode",
        "pendekatan", "praktikum", "magang", "wawancara", "transkrip", "lembar", "halaman",
        "slide", "minimal", "minimum", "maksimal", "estimasi", "durasi", "waktu", "revisi",
        "perbaikan", "refund", "batal", "garansi", "klaim", "gemini", "admin", "whatsapp",
        "instagram", "tiktok", "buka", "tutup", "aktif", "benefit", "kelebihan", "keunggulan",
    ]
);

const LEX_TRADING: &[LexEntry] = lex!(
    LexCategory::Trading,
    0.09,
    [
        "trading", "trade", "forex", "market", "pair", "pasangan", "sesi", "session",
        "london", "york", "asia", "modal", "capital", "saldo", "ekuitas", "balance",
        "risiko", "risk", "persen", "percent", "dolar", "dollar", "rupiah", "drawdown",
        "winrate", "profit", "factor", "expectancy", "rugi", "loss", "limit", "batas",
        "transaksi", "posisi", "leverage", "margin", "stoploss", "terlemah", "menguntungkan",
        "tertinggi", "terendah", "ringkasan", "summary", "analisis", "performa", "simulasi",
    ]
);

const LEX_ENGLISH: &[LexEntry] = lex!(
    LexCategory::English,
    0.06,
    [
        "how", "what", "why", "when", "where", "which", "who", "can", "could", "would", "do",
        "does", "did", "is", "are", "was", "have", "has", "will", "this", "that", "these",
        "my", "your", "our", "the", "with", "without", "for", "from", "about", "please",
        "want", "need", "ask", "help", "tell", "give", "show", "use", "using", "cost",
        "price", "pricing", "discount", "warranty", "revision", "revisions", "refund",
        "cancel", "payment", "pay", "checkout", "guest", "account", "register", "signup",
        "privacy", "private", "public", "upload", "track", "progress", "calculate", "compute",
        "compare", "summarize", "strongest", "weakest", "best", "worst", "paper", "thesis",
        "essay", "journal", "article", "report", "assignment", "much", "many",
    ]
);

fn all_lexicons() -> impl Iterator<Item = &'static LexEntry> {
    LEX_SOCIAL
        .iter()
        .chain(LEX_GENERAL)
        .chain(LEX_JOKIIN)
        .chain(LEX_TRADING)
        .chain(LEX_ENGLISH)
}

/// Casual Indonesian/English slang and shorthand normalized semantically WITHOUT being flagged as typos.
pub fn normalize_casual_slang(tok: &str) -> &'static str {
    match tok {
        "ak" | "aq" | "gw" | "gue" => "aku",
        "sy" | "sya" | "aye" => "saya",
        "km" | "kmu" | "lu" | "lo" => "kamu",
        "gk" | "ga" | "gak" | "ngga" | "nggak" | "tdk" | "enggak" | "ndak" | "kagak" | "nda" => "tidak",
        "yg" | "yng" => "yang",
        "bgt" | "bngt" => "banget",
        "lg" | "lgi" => "lagi",
        "udh" | "udah" | "sdh" | "dh" => "sudah",
        "blm" | "blom" => "belum",
        "gmn" | "gmna" | "bgmn" | "gmana" | "gimn" => "gimana",
        "knp" | "knpa" => "kenapa",
        "brp" | "brpa" | "brapa" | "brpaan" | "brpan" => "berapa",
        "berapaan" => "berapa harga",
        "hrg" | "hrga" | "hrganya" => "harga",
        "trf" | "trnsfr" => "transfer",
        "byr" | "bayarnya" => "bayar",
        "pake" | "pke" => "pakai",
        "bs" | "bsa" => "bisa",
        "gabisa" | "gbs" | "gkbs" => "tidak bisa",
        "bkn" => "bukan",
        "jgn" => "jangan",
        "tnp" | "tnpa" => "tanpa",
        "utk" | "bt" => "untuk",
        "dgn" | "dg" | "sm" | "sma" => "sama",
        "skrg" | "skg" => "sekarang",
        "jg" | "jga" => "juga",
        "bnyk" | "byk" => "banyak",
        "dl" | "dlu" => "dulu",
        "dedlen" | "dedline" => "deadline",
        "tgs" => "tugas",
        "klo" | "kl" | "klw" | "klu" | "kalo" => "kalau",
        "jd" | "jdi" => "jadi",
        "aj" | "aja" => "saja",
        "pgn" | "pengen" | "mw" => "mau",
        "mksh" | "makasi" | "trims" | "thx" | "tx" | "tq" => "makasih",
        "bsk" | "bsok" => "besok",
        "malem" | "mlm" => "malam",
        "pgi" => "pagi",
        "kmrn" | "kmaren" | "kemaren" => "kemarin",
        "bntr" | "bntar" | "bentar" => "sebentar",
        "apaya" | "apaan" => "apa ya",
        "psn" | "pesen" => "pesan",
        "psenan" | "pesenannya" => "pesanan",
        "cekot" | "cekout" | "ceckout" | "chekot" | "cekaut" => "checkout",
        "bntu" => "bantu",
        "bntuan" => "bantuan",
        "tlg" | "tlng" => "tolong",
        "bka" => "buka",
        "jsa" => "jasa",
        "ttg" => "tentang",
        "wjb" => "wajib",
        "mna" => "mana",
        "lma" => "lama",
        "apkh" => "apakah",
        "ccln" => "cicilan",
        "klm" => "klaim",
        "kndla" => "kendala",
        "jlsin" | "jelasin" => "jelaskan",
        "slesainya" => "selesai",
        "hw" => "how",
        "mch" => "much",
        "uploded" => "upload",
        "skripssi" => "skripsi",
        "turntin" | "turnitn" | "trnitin" | "trntin" | "trnitn" | "turnitinnya" => "turnitin",
        "proofriding" | "proofrding" | "proofread" => "proofreading",
        "maklah" | "mklh" | "mkalah" => "makalah",
        "artkel" => "artikel",
        "jurnl" | "jrnl" => "jurnal",
        "pster" => "poster",
        "revisian" | "revsian" | "rvisiny" | "rev" => "revisi",
        "gransi" | "garnsi" | "grnsi" => "garansi",
        "gmni" | "gemni" => "gemini",
        "admn" | "mimin" => "admin",
        "drwdwn" | "drawdwn" => "drawdown",
        "mksimal" | "mksmal" => "maksimal",
        "prfit" => "profit",
        "orng" => "orang",
        "mnsia" => "manusia",
        "uplod" => "upload",
        "lmpiran" => "lampiran",
        "ptongan" => "potongan",
        "kdpotong" | "kepotong" | "ketarik" => "potong",
        "keambil" => "ambil",
        "krjain" | "kerjain" => "kerja",
        "dikerjain" => "dikerjakan",
        "batalin" | "dibatalin" => "batal",
        "ngebenerin" => "benerin",
        "ngerapiin" | "rapihin" | "ngerapi" => "rapikan",
        "gajadi" | "gakjadi" | "gjadi" => "tidak jadi",
        "ngecek" => "cek",
        "mksdku" | "maksudku" => "maksud aku",
        "mksdnya" | "mksd" => "maksudnya",
        "ngobrol" | "ngomong" => "bicara",
        "gdrive" => "google drive",
        "dpt" | "dapet" => "dapat",
        "liat" => "lihat",
        "simpen" | "nyimpen" | "simpan" | "tersimpan" => "simpan",
        "trs" | "trus" => "terus",
        "lwt" | "lewat" => "lewat",
        "d" => "di",
        "lgsg" | "lngsg" => "langsung",
        "nnyak" | "nanya" | "nyanya" | "tny" => "tanya",
        "sreg" | "cocok" => "sesuai",
        "duit" | "duid" => "uang",
        "balikin" | "kembaliin" => "kembali",
        "ngapus" | "hapusin" | "terhapus" | "dihapus" => "hapus",
        "ngerti" => "mengerti",
        "diubah" | "ubah" | "mengubah" => "ubah",
        "dikonversi" | "mengkonversi" => "konversi",
        "digabung" | "gabung" => "gabung",
        "dibanding" | "banding" => "bandingkan",
        "register" | "signup" => "daftar",
        "account" => "akun",
        "placing" | "place" => "buat",
        "stored" | "saved" | "store" => "simpan",
        "publicly" => "publik",
        "privately" => "privat",
        "uploaded" | "unggah" | "mengunggah" => "upload",
        "quantitative" | "kuanti" => "kuantitatif",
        "qualitative" | "kuali" => "kualitatif",
        "analysis" => "analisis",
        "convert" | "converted" | "converting" => "konversi",
        "thesis" => "tesis",
        "journal" => "jurnal",
        "article" => "artikel",
        "interview" => "wawancara",
        "transcript" => "transkrip",
        "assignment" => "tugas",
        "rb" => "ribu",
        "jt" => "juta",
        "hr" => "hari",
        "jm" => "jam",
        "lmbr" => "lembar",
        "sld" => "slide",
        "sttus" | "statuz" => "status",
        "bcor" => "bocor",
        "fktor" => "faktor",
        "atw" | "ato" => "atau",
        "cmn" | "cuman" => "cuma",
        "tpi" | "tp" => "tapi",
        "dri" => "dari",
        "pdhl" => "padahal",
        "msh" => "masih",
        "cape" | "cpk" => "capek",
        "joki.in" | "joki-in" => "jokiin",
        "hrs" => "harus",
        "blh" => "boleh",
        "krn" => "karena",
        "emg" => "memang",
        "bnr" | "bener" => "benar",
        "pls" | "plz" => "please",
        "wkwk" | "wkwkw" | "wkwkwk" | "wk" | "heheh" | "hehehe" | "haha" | "hahaha" | "hihi" => "hehe",
        "pricing" | "price" | "cost" => "harga",
        "cheapest" => "murah",
        "warranty" => "garansi",
        "revision" | "revisions" => "revisi",
        "compare" | "compared" => "bandingkan",
        "summarize" | "summary" | "rangkum" | "rangkumkan" | "merangkum" => "ringkasan",
        "weakest" | "worst" | "weak" => "terburuk",
        "strongest" | "best" | "profitable" => "terbaik",
        "private" => "privasi",
        "published" => "disebar",
        "guest" => "tamu",
        "installment" => "cicilan",
        "days" | "day" => "hari",
        "weeks" | "week" => "minggu",
        "months" | "month" => "bulan",
        "ago" => "lalu",
        "service" | "services" => "layanan",
        "session" | "sessions" => "sesi",
        "pairs" => "pair",
        "track" => "lacak",
        "progress" => "progres",
        "half" => "setengah",
        "upfront" => "dp",
        "statistics" | "stats" => "statistik",
        _ => "",
    }
}

pub fn is_protected_or_known_term(tok: &str) -> bool {
    if tok.len() <= 2
        && matches!(
            tok,
            "di" | "ke" | "ya" | "ok" | "no" | "hi" | "my" | "is" | "in" | "on" | "to" | "of"
                | "if" | "at" | "by" | "we" | "do" | "ai" | "cs" | "cv" | "dp" | "va" | "r2"
                | "ig" | "wa" | "id" | "en" | "rp" | "ny" | "s1" | "s2" | "p"
        )
    {
        return true;
    }
    if matches!(
        tok,
        "kak" | "min" | "dong" | "nih" | "sih" | "kok" | "lah" | "kah" | "bro" | "gan"
            | "hehe" | "haha" | "wkwk" | "sip" | "oh" | "oo" | "yup" | "yes" | "yep"
            | "disertasi" | "coding" | "ngoding" | "flutter" | "golang" | "kotlin"
            | "android" | "python" | "laravel" | "react" | "aplikasi" | "backend"
            | "xauusd" | "eurusd" | "gbpusd" | "usdjpy" | "btcusd" | "usd" | "idr"
            | "eur" | "gbp" | "spcl" | "nug" | "https" | "pptx" | "docx" | "pdf"
            | "zip" | "jpg" | "jpeg" | "png" | "prisma" | "nvivo" | "spss" | "smartpls"
            | "toefl" | "ielts" | "slr" | "ppt" | "imrad" | "cvv" | "otp" | "pin"
            | "spaylater" | "roi" | "pnl" | "win" | "rate" | "realku" | "budgetku"
            | "uangku" | "pemrograman" | "website" | "web" | "kartu" | "debit"
            | "ketentuan" | "ujian" | "uts" | "uas" | "kuis" | "exam" | "kerjakan"
            | "palsukan" | "manipulasi" | "bypass" | "responden" | "kuesioner"
            | "hipotesis" | "doa" | "flyer" | "infografis" | "esai" | "essay"
            | "aset" | "instrumen" | "streak" | "malam" | "weekend" | "pekan"
            | "tanpa" | "daftar" | "mendaftar" | "mendaftarkan" | "diubah" | "terhapus"
            | "dihapus" | "diproses" | "dibatalin" | "kelar" | "molor" | "istirahat"
            | "wib" | "pukul" | "menit" | "pasti" | "tepatnya" | "selisih" | "net"
            | "budget" | "anggaran" | "dana" | "uang" | "terjangkau"
            | "melacak" | "mengubah" | "mengunggah" | "membantu"
            | "memesan" | "mengkonversi" | "membandingkan" | "melaporkan"
            | "mengecek" | "menghitung" | "mencari" | "mengerti" | "menjelaskan"
            | "tersembunyi" | "pembuatan" | "pengerjaan" | "pembatalan"
            | "pelacakan" | "perbaikan" | "penyusunan" | "pengiriman"
            | "pengembalian" | "penulisan" | "files" | "uploaded" | "prices"
            | "reports" | "orders" | "discounts" | "revisions" | "papers" | "articles" | "journals"
    ) {
        return true;
    }
    tok.starts_with("nug")
        || tok.starts_with("spcl")
        || tok.chars().any(|c| c.is_ascii_digit())
}

fn collapse_repeated_to_two(w: &str) -> String {
    let mut out = String::with_capacity(w.len());
    let mut prev: Option<char> = None;
    let mut count = 0u8;
    for ch in w.chars() {
        if !ch.is_ascii_digit() && prev == Some(ch) {
            count += 1;
            if count < 2 {
                out.push(ch);
            }
        } else {
            prev = Some(ch);
            count = 0;
            out.push(ch);
        }
    }
    out
}

fn squeeze_all_repeats(w: &str) -> String {
    let mut out = String::with_capacity(w.len());
    let mut prev: Option<char> = None;
    for ch in w.chars() {
        if prev != Some(ch) {
            prev = Some(ch);
            out.push(ch);
        }
    }
    out
}

fn find_lex(w: &str) -> Option<&'static LexEntry> {
    all_lexicons().find(|e| e.word == w)
}

fn is_known_exact(w: &str) -> bool {
    find_lex(w).is_some() || !normalize_casual_slang(w).is_empty() || is_protected_or_known_term(w)
}

fn strip_indonesian_clitic(w: &str) -> (&str, &'static str) {
    for suf in ["nya", "ny", "ku", "mu"] {
        if w.len() >= suf.len() + 4 && w.ends_with(suf) {
            return (&w[..w.len() - suf.len()], suf);
        }
        if w.len() >= suf.len() + 3 && w.ends_with(suf) {
            let stem = &w[..w.len() - suf.len()];
            if !normalize_casual_slang(stem).is_empty() {
                return (stem, suf);
            }
        }
    }
    (w, "")
}

fn phonetic_normalize(w: &str) -> String {
    let mut s = w.to_string();
    for (from, to) in [
        ("ph", "f"),
        ("dj", "j"),
        ("tj", "c"),
        ("oe", "u"),
        ("oo", "u"),
        ("ch", "c"),
        ("sh", "s"),
        ("qu", "kw"),
    ] {
        if s.contains(from) {
            s = s.replace(from, to);
        }
    }
    s.chars()
        .map(|c| match c {
            'f' => 'p',
            'z' => 's',
            'y' => 'i',
            'q' => 'k',
            _ => c,
        })
        .collect()
}

fn qwerty_neighbors(a: char, b: char) -> bool {
    let rows = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];
    for (ri, row) in rows.iter().enumerate() {
        if let Some(ca) = row.find(a) {
            for (rj, row2) in rows.iter().enumerate() {
                if ri.abs_diff(rj) <= 1
                    && let Some(cb) = row2.find(b)
                {
                    return ca.abs_diff(cb) <= 1;
                }
            }
        }
    }
    false
}

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

fn sub_cost(a: char, b: char) -> f32 {
    if a == b {
        0.0
    } else if matches!((a, b), ('f', 'p') | ('p', 'f') | ('s', 'z') | ('z', 's') | ('c', 'k') | ('k', 'c')) {
        0.45
    } else if qwerty_neighbors(a, b) {
        0.60
    } else if is_vowel(a) && is_vowel(b) {
        0.65
    } else {
        1.05
    }
}

fn ins_del_cost(c: char, prev: Option<char>) -> f32 {
    if prev == Some(c) {
        0.65
    } else if is_vowel(c) {
        0.72
    } else {
        1.0
    }
}

/// Weighted Damerau-Levenshtein over ASCII words (keyboard proximity + vowel drop awareness).
fn damerau_weighted(a: &str, b: &str) -> f32 {
    let aa: Vec<char> = a.chars().collect();
    let bb: Vec<char> = b.chars().collect();
    let n = aa.len();
    let m = bb.len();
    if n == 0 {
        return m as f32;
    }
    if m == 0 {
        return n as f32;
    }
    let mut dp = vec![vec![0.0f32; m + 1]; n + 1];
    for i in 1..=n {
        dp[i][0] = dp[i - 1][0] + ins_del_cost(aa[i - 1], i.checked_sub(2).map(|k| aa[k]));
    }
    for j in 1..=m {
        dp[0][j] = dp[0][j - 1] + ins_del_cost(bb[j - 1], j.checked_sub(2).map(|k| bb[k]));
    }
    for i in 1..=n {
        for j in 1..=m {
            let del = dp[i - 1][j] + ins_del_cost(aa[i - 1], i.checked_sub(2).map(|k| aa[k]));
            let ins = dp[i][j - 1] + ins_del_cost(bb[j - 1], j.checked_sub(2).map(|k| bb[k]));
            let sub = dp[i - 1][j - 1] + sub_cost(aa[i - 1], bb[j - 1]);
            let mut best = del.min(ins).min(sub);
            if i > 1 && j > 1 && aa[i - 1] == bb[j - 2] && aa[i - 2] == bb[j - 1] {
                best = best.min(dp[i - 2][j - 2] + 0.85);
            }
            dp[i][j] = best;
        }
    }
    dp[n][m]
}

fn looks_unrecoverable_gibberish(tok: &str) -> bool {
    if tok.len() < 4 || !tok.is_ascii() || !tok.bytes().all(|b| b.is_ascii_alphabetic()) {
        return false;
    }
    let bytes = tok.as_bytes();
    let vowels = bytes.iter().filter(|b| is_vowel(**b as char)).count();
    let mut consec_cons = 0usize;
    let mut max_cons = 0usize;
    for &b in bytes {
        if !is_vowel(b as char) {
            consec_cons += 1;
            max_cons = max_cons.max(consec_cons);
        } else {
            consec_cons = 0;
        }
    }
    // Common keyboard-mash fragments or impossible terminal consonant clusters like "jaisdj", "xzqptrm"
    let bad_mash = [
        "asdf", "qwer", "zxcv", "hjkl", "sdj", "lkj", "kjh", "dfg", "fgh", "qwe", "zxc", "xzq",
        "jkl", "cxz", "mnb",
    ]
    .iter()
    .any(|pat| tok.contains(pat));
    bad_mash || max_cons >= 5 || (tok.len() >= 5 && vowels == 0)
}

fn context_category_boost(entry: &LexEntry, prev_tok: &str, next_tok: &str, ctx: &TypoContextHint) -> f32 {
    let mut boost = 0.0f32;
    if prev_tok == "aku" && entry.word == "lapar" {
        boost += 0.25;
    }
    if next_tok == "kabar" && entry.word == "apa" {
        boost += 0.30;
    }
    if matches!(prev_tok, "jasa" | "layanan" | "harga" | "pesan" | "tugas")
        && matches!(entry.word, "laporan" | "makalah" | "skripsi" | "artikel" | "poster")
    {
        boost += 0.20;
    }
    if matches!(prev_tok, "apa" | "bagaimana" | "gimana" | "berapa") && entry.cat == LexCategory::General {
        boost += 0.06;
    }
    if let Some(dom) = ctx.domain {
        match dom {
            DomainId::Trading if entry.cat == LexCategory::Trading => boost += 0.18,
            DomainId::Jokiin if entry.cat == LexCategory::Jokiin => boost += 0.16,
            _ => {}
        }
    }
    if let Some(svc) = ctx.active_service.as_deref()
        && svc.contains(entry.word)
    {
        boost += 0.22;
    }
    if let Some(pair) = ctx.active_pair.as_deref()
        && pair.eq_ignore_ascii_case(entry.word)
    {
        boost += 0.20;
    }
    if matches!(ctx.last_intent, Some(CognitiveIntent::JokiPaymentPolicy | CognitiveIntent::JokiPaymentIssue))
        && matches!(entry.word, "bayar" | "pembayaran" | "transfer" | "mayar" | "qris" | "paylater")
    {
        boost += 0.16;
    }
    if matches!(ctx.last_intent, Some(CognitiveIntent::JokiWarrantyClaim))
        && matches!(entry.word, "garansi" | "klaim" | "gemini" | "hari")
    {
        boost += 0.16;
    }
    boost
}

fn is_subsequence(short: &str, long: &str) -> bool {
    let mut it = long.bytes();
    for b in short.bytes() {
        if !it.any(|c| c == b) {
            return false;
        }
    }
    true
}

fn is_single_adj_swap(a: &str, b: &str) -> bool {
    let aa = a.as_bytes();
    let bb = b.as_bytes();
    if aa.len() != bb.len() || aa.len() < 4 {
        return false;
    }
    let diffs: Vec<usize> = (0..aa.len()).filter(|&i| aa[i] != bb[i]).collect();
    diffs.len() == 2 && diffs[1] == diffs[0] + 1 && aa[diffs[0]] == bb[diffs[1]] && aa[diffs[1]] == bb[diffs[0]]
}

fn has_single_qwerty_interior_slip(a: &str, b: &str) -> bool {
    let aa = a.as_bytes();
    let bb = b.as_bytes();
    if aa.len() != bb.len() || aa.len() < 5 {
        return false;
    }
    let diffs: Vec<usize> = (0..aa.len()).filter(|&i| aa[i] != bb[i]).collect();
    if diffs.len() != 1 {
        return false;
    }
    let idx = diffs[0];
    let ca = aa[idx] as char;
    let cb = bb[idx] as char;
    // Protect first character unless QWERTY-adjacent AND length >= 6
    (idx > 0 || aa.len() >= 6) && (qwerty_neighbors(ca, cb) || matches!((ca, cb), ('f', 'p') | ('p', 'f') | ('c', 'k') | ('k', 'c') | ('s', 'z') | ('z', 's')))
}

fn generate_token_candidates(
    tok: &str,
    prev_tok: &str,
    next_tok: &str,
    ctx: &TypoContextHint,
) -> Vec<(LexEntry, f32, f32, TypoKind)> {
    if tok.len() < 2 || !tok.is_ascii() || !tok.bytes().all(|b| b.is_ascii_alphabetic()) {
        return Vec::new();
    }
    // High-confidence Indonesian collocation recovery ("ap kabar" -> "apa kabar")
    if tok == "ap" && next_tok == "kabar" {
        return vec![(
            LexEntry { word: "apa", cat: LexCategory::General, weight: 0.10 },
            0.94,
            0.30,
            TypoKind::SingleEdit,
        )];
    }
    if tok == "ad" && matches!(next_tok, "garansi" | "jasa" | "layanan" | "diskon" | "promo") {
        return vec![(
            LexEntry { word: "ada", cat: LexCategory::General, weight: 0.08 },
            0.92,
            0.25,
            TypoKind::SingleEdit,
        )];
    }
    if tok.len() < 4 {
        return Vec::new();
    }
    let gibberish = looks_unrecoverable_gibberish(tok);

    let (stem_base, clitic) = strip_indonesian_clitic(tok);
    if !clitic.is_empty() {
        let stem_slang = normalize_casual_slang(stem_base);
        if !stem_slang.is_empty() {
            return vec![(
                LexEntry { word: stem_slang, cat: LexCategory::Jokiin, weight: 0.12 },
                0.94,
                0.10,
                TypoKind::PhoneticOrVowelDrop,
            )];
        }
    }
    let probes: Vec<&str> = if clitic.is_empty() {
        vec![stem_base]
    } else {
        vec![tok, stem_base]
    };
    let mut out: Vec<(LexEntry, f32, f32, TypoKind)> = Vec::new();
    for &probe in &probes {
        let is_unstripped_clitic_probe = !clitic.is_empty() && probe == tok;
        let phon_tok = phonetic_normalize(probe);
        let max_cost = match probe.len() {
            4 => if gibberish { 0.85 } else { 1.05 },
            5..=6 => if gibberish { 0.90 } else { 1.65 },
            _ => if gibberish { 1.0 } else { 2.25 },
        };

        for entry in all_lexicons() {
            let cand_word = entry.word;
            if probe.len() >= 5 && cand_word.len() <= 3 {
                continue;
            }
            let len_diff = probe.len().abs_diff(cand_word.len());
            let strong_prefix = probe.len() >= 3
                && cand_word.len() >= 4
                && probe.as_bytes()[..3] == cand_word.as_bytes()[..3];
            if len_diff > 2 && !(len_diff == 3 && strong_prefix) {
                continue;
            }

            let is_drop = probe.len() < cand_word.len() && is_subsequence(probe, cand_word);
            let is_extra = cand_word.len() < probe.len() && is_subsequence(cand_word, probe);
            let is_swap = is_single_adj_swap(probe, cand_word);
            let is_qwerty = has_single_qwerty_interior_slip(probe, cand_word);
            let phon_cand = phonetic_normalize(cand_word);
            let is_phonetic = phon_tok == phon_cand && probe != cand_word;

            // Strict structural gate: never mutate unrelated real words (e.g. "biru"->"baru", "warga"->"harga", "kayla"->"kalau")
            if !(is_drop || is_extra || is_swap || is_qwerty || is_phonetic || (strong_prefix && probe.len() >= 6)) {
                continue;
            }
            // Protect non-domain 4-char subseq unless >=3 chars match prefix cleanly (e.g. "lapr" -> "laporan")
            if is_drop && probe.len() == 4 && cand_word.len() >= 6 && !gibberish && !strong_prefix {
                continue;
            }

            let mut cost = damerau_weighted(probe, cand_word);
            if is_phonetic {
                cost = cost.min(0.45);
            }
            if cost <= 0.0 || cost > max_cost {
                continue;
            }
            if probe.len() == 5 && !is_phonetic && clitic.is_empty() && cost > 1.35 && !gibberish {
                continue;
            }

            let norm_len = probe.len().max(cand_word.len()).max(4) as f32;
            let clitic_bonus = if is_unstripped_clitic_probe && cand_word.ends_with(clitic) {
                0.04
            } else {
                0.0
            };
            let base_score = (1.0 - cost / (norm_len * 0.58)).clamp(0.20, 0.96) + entry.weight + clitic_bonus;
            let ctx_boost = context_category_boost(entry, prev_tok, next_tok, ctx);
            let kind = if is_phonetic || (is_drop && cost <= 1.2) {
                TypoKind::PhoneticOrVowelDrop
            } else if is_qwerty {
                TypoKind::KeyboardAdjacent
            } else if cost <= 1.05 {
                TypoKind::SingleEdit
            } else {
                TypoKind::MultiEdit
            };
            out.push((*entry, (base_score + ctx_boost).min(0.99), ctx_boost, kind));
        }
    }

    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    out.dedup_by(|a, b| a.0.word == b.0.word);
    out.truncate(3);
    out
}

fn try_merge_tokens(left: &str, right: &str) -> Option<&'static str> {
    if !left.bytes().all(|b| b.is_ascii_alphabetic()) || !right.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    if left == "pay" && right == "later" {
        return Some("paylater");
    }
    if is_known_exact(left) && is_known_exact(right) {
        return None;
    }
    let joined = format!("{left}{right}");
    if joined.len() < 3 {
        return None;
    }
    if let Some(e) = find_lex(&joined) {
        return Some(e.word);
    }
    let slang = normalize_casual_slang(&joined);
    if !slang.is_empty() {
        return Some(slang);
    }
    None
}

fn try_split_merged(tok: &str) -> Option<(String, String)> {
    if tok.len() < 6 || is_known_exact(tok) || !tok.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    for idx in 2..=tok.len() - 2 {
        let (l, r) = tok.split_at(idx);
        let l_norm = {
            let s = normalize_casual_slang(l);
            if !s.is_empty() { s } else if find_lex(l).is_some() { l } else { "" }
        };
        let r_norm = {
            let s = normalize_casual_slang(r);
            if !s.is_empty() { s } else if find_lex(r).is_some() { r } else { "" }
        };
        if !l_norm.is_empty() && !r_norm.is_empty() {
            return Some((l_norm.to_string(), r_norm.to_string()));
        }
    }
    None
}

fn sanitize_raw_text_words(raw: &str) -> Vec<String> {
    let lower = raw.trim().to_lowercase();
    let mut cleaned = String::with_capacity(lower.len());
    for ch in lower.chars() {
        if ch.is_alphanumeric() || matches!(ch, ' ' | '%' | '.' | ',') {
            cleaned.push(ch);
        } else {
            cleaned.push(' ');
        }
    }
    cleaned
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| matches!(c, '.' | ',')).to_string())
        .filter(|w| !w.is_empty())
        .collect()
}

/// Runs two-stage Typo Detection + Contextual Candidate Interpretation over raw text,
/// preserving exact raw input and separating slang from typographical errors and unclear gibberish.
pub fn analyze_typos_with_context(raw: &str, ctx: &TypoContextHint) -> TypoAnalysis {
    let raw_words = sanitize_raw_text_words(raw);

    let mut slang_preserved: Vec<String> = Vec::new();
    let mut detected_errors: Vec<TypoCandidate> = Vec::new();
    let mut alternatives: Vec<TypoCandidate> = Vec::new();
    let mut unclear_tokens: Vec<String> = Vec::new();
    let mut resolved_tokens: Vec<String> = Vec::with_capacity(raw_words.len());

    let mut i = 0usize;
    let mut min_candidate_conf = 1.0f32;
    let mut ambiguous_gap = false;

    while i < raw_words.len() {
        let tok = raw_words[i].trim_matches(|c: char| c == '.' || c == ',');
        if tok.is_empty() {
            i += 1;
            continue;
        }

        // 0. Check known two-word split compounds before single-word exact exits ("pay later" -> "paylater")
        if let Some(next) = raw_words.get(i + 1) {
            let next_clean = next.trim_matches(|c: char| c == '.' || c == ',');
            if tok == "pay" && next_clean == "later" {
                detected_errors.push(TypoCandidate {
                    original: "pay later".to_string(),
                    interpreted: "paylater".to_string(),
                    kind: TypoKind::SpacingMerge,
                    score: 0.96,
                    context_boost: 0.12,
                });
                resolved_tokens.push("paylater".to_string());
                i += 2;
                continue;
            }
        }

        // 1. Protect numbers, currency tokens, exact lexicon words, and known casual slang first
        let slang_hit = normalize_casual_slang(tok);
        if !slang_hit.is_empty() {
            if (tok != slang_hit || slang_hit == "hehe") && !slang_preserved.iter().any(|s| s == tok) {
                slang_preserved.push(tok.to_string());
            }
            for sub in slang_hit.split_whitespace() {
                resolved_tokens.push(sub.to_string());
            }
            i += 1;
            continue;
        }
        if find_lex(tok).is_some() || is_protected_or_known_term(tok) {
            if matches!(tok, "aku" | "gue" | "gw" | "saya" | "gak" | "nggak" | "enggak" | "gimana" | "hehe" | "haha" | "wkwk")
                && !slang_preserved.iter().any(|s| s == tok)
            {
                slang_preserved.push(tok.to_string());
            }
            resolved_tokens.push(tok.to_string());
            i += 1;
            continue;
        }

        // 2. Try spacing merge across 2 or 3 broken fragments (e.g. "lap ar" -> "lapar", "a k u" -> "aku")
        if let Some(next) = raw_words.get(i + 1) {
            let next_clean = next.trim_matches(|c: char| c == '.' || c == ',');
            if let Some(merged) = try_merge_tokens(tok, next_clean) {
                detected_errors.push(TypoCandidate {
                    original: format!("{tok} {next_clean}"),
                    interpreted: merged.to_string(),
                    kind: TypoKind::SpacingMerge,
                    score: 0.94,
                    context_boost: 0.10,
                });
                for sub in merged.split_whitespace() {
                    resolved_tokens.push(sub.to_string());
                }
                i += 2;
                continue;
            }
            if let Some(third) = raw_words.get(i + 2) {
                let third_clean = third.trim_matches(|c: char| c == '.' || c == ',');
                if tok.len() <= 2 && next_clean.len() <= 2 && third_clean.len() <= 2 {
                    let tri = format!("{tok}{next_clean}{third_clean}");
                    let slang_tri = normalize_casual_slang(&tri);
                    let target = if find_lex(&tri).is_some() {
                        tri.as_str()
                    } else if !slang_tri.is_empty() {
                        slang_tri
                    } else {
                        ""
                    };
                    if !target.is_empty() {
                        detected_errors.push(TypoCandidate {
                            original: format!("{tok} {next_clean} {third_clean}"),
                            interpreted: target.to_string(),
                            kind: TypoKind::SpacingMerge,
                            score: 0.92,
                            context_boost: 0.08,
                        });
                        resolved_tokens.push(target.to_string());
                        i += 3;
                        continue;
                    }
                }
            }
        }

        // 3. Try stretched / repeated characters ("halooo" -> "halo", "brppppp" -> "brp", "skripsiii" -> "skripsi")
        let c2 = collapse_repeated_to_two(tok);
        let c1 = squeeze_all_repeats(tok);
        let repeat_target = if c2 != tok && !normalize_casual_slang(&c2).is_empty() {
            Some(normalize_casual_slang(&c2))
        } else if c2 != tok && find_lex(&c2).is_some() {
            Some(find_lex(&c2).unwrap().word)
        } else if c1 != tok && !normalize_casual_slang(&c1).is_empty() {
            Some(normalize_casual_slang(&c1))
        } else if c1 != tok && find_lex(&c1).is_some() {
            Some(find_lex(&c1).unwrap().word)
        } else {
            None
        };
        if let Some(target) = repeat_target {
            detected_errors.push(TypoCandidate {
                original: tok.to_string(),
                interpreted: target.to_string(),
                kind: TypoKind::RepeatedChars,
                score: 0.95,
                context_boost: 0.05,
            });
            for sub in target.split_whitespace() {
                resolved_tokens.push(sub.to_string());
            }
            i += 1;
            continue;
        }

        // 4. Try splitting fused compounds ("apakabar" -> "apa kabar", "gimanacaranya" -> "gimana caranya")
        if let Some((l_part, r_part)) = try_split_merged(&c2) {
            detected_errors.push(TypoCandidate {
                original: tok.to_string(),
                interpreted: format!("{l_part} {r_part}"),
                kind: TypoKind::SpacingSplit,
                score: 0.93,
                context_boost: 0.05,
            });
            resolved_tokens.push(l_part);
            resolved_tokens.push(r_part);
            i += 1;
            continue;
        }

        // 5. Weighted edit-distance + QWERTY + phonetic candidate search with conversation context
        let prev_norm = resolved_tokens.last().map(String::as_str).unwrap_or("");
        let next_raw = raw_words
            .get(i + 1)
            .map(|w| w.trim_matches(|c: char| c == '.' || c == ','))
            .unwrap_or("");
        let next_norm = {
            let s = normalize_casual_slang(next_raw);
            if !s.is_empty() { s } else { next_raw }
        };
        let cands = generate_token_candidates(&c2, prev_norm, next_norm, ctx);
        if let Some((best_entry, best_score, best_boost, kind)) = cands.first().copied() {
            let runner_score = cands.get(1).map(|c| c.1).unwrap_or(0.0);
            let margin = best_score - runner_score;
            let best_word = best_entry.word.to_string();
            let cand = TypoCandidate {
                original: tok.to_string(),
                interpreted: best_word.clone(),
                kind,
                score: best_score,
                context_boost: best_boost,
            };
            if cands.len() >= 2 && margin < 0.10 && best_score < 0.85 {
                ambiguous_gap = true;
                for alt in cands.iter().take(2) {
                    alternatives.push(TypoCandidate {
                        original: tok.to_string(),
                        interpreted: alt.0.word.to_string(),
                        kind: alt.3,
                        score: alt.1,
                        context_boost: alt.2,
                    });
                }
            }
            min_candidate_conf = min_candidate_conf.min(best_score);
            detected_errors.push(cand);
            resolved_tokens.push(best_word);
            i += 1;
            continue;
        }

        // 6. Preserve unknown token untouched; flag only genuine gibberish/unrecoverable tokens as unclear
        if looks_unrecoverable_gibberish(tok) && !unclear_tokens.iter().any(|u| u == tok) {
            unclear_tokens.push(tok.to_string());
        }
        resolved_tokens.push(c2);
        i += 1;
    }

    let interpreted_text = resolved_tokens.join(" ");
    let non_gibberish_signal = resolved_tokens.iter().any(|t| find_lex(t).is_some() || !normalize_casual_slang(t).is_empty());

    let (confidence, confidence_score, needs_clarification, clarification_prompt) =
        if !unclear_tokens.is_empty() && !non_gibberish_signal {
            (
                InterpretationConfidence::Low,
                0.28,
                true,
                Some(format!(
                    "Maaf, aku belum menangkap maksud '{}'. Boleh ketik ulang dengan kata yang lebih jelas?",
                    unclear_tokens.join(", ")
                )),
            )
        } else if !unclear_tokens.is_empty() {
            (
                InterpretationConfidence::Low,
                0.38,
                true,
                Some(format!(
                    "Ada bagian yang belum terbaca jelas ({}). Boleh perjelas maksudnya agar aku tidak salah jawab?",
                    unclear_tokens.join(", ")
                )),
            )
        } else if ambiguous_gap || (!detected_errors.is_empty() && min_candidate_conf < 0.62) {
            let prompt = if alternatives.len() >= 2 {
                format!(
                    "Apakah maksud '{}' itu '{}' atau '{}'?",
                    alternatives[0].original, alternatives[0].interpreted, alternatives[1].interpreted
                )
            } else if let Some(first) = detected_errors.first() {
                format!("Apakah yang kamu maksud dari '{}' adalah '{}'?", first.original, first.interpreted)
            } else {
                "Boleh perjelas sedikit maksud pertanyaannya?".to_string()
            };
            (
                InterpretationConfidence::Medium,
                min_candidate_conf.clamp(0.45, 0.72),
                true,
                Some(prompt),
            )
        } else {
            let base = if detected_errors.is_empty() { 0.99 } else { min_candidate_conf.max(0.80) };
            (InterpretationConfidence::High, base, false, None)
        };

    TypoAnalysis {
        raw_input: raw.to_string(),
        interpreted_text,
        confidence,
        confidence_score,
        detected_errors,
        alternatives,
        unclear_tokens,
        slang_preserved,
        needs_clarification,
        clarification_prompt,
    }
}
