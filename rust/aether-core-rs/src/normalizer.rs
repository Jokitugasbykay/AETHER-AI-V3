#![forbid(unsafe_code)]

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct NormalizedText {
    pub raw: String,
    pub normalized: String,
    pub tokens: Vec<String>,
    pub stems: Vec<String>,
    pub has_english: bool,
}

fn map_slang(tok: &str) -> &'static str {
    match tok {
        "ak" | "aq" | "gw" | "gue" => "aku",
        "sy" | "sya" => "saya",
        "km" | "kmu" | "lu" | "lo" => "kamu",
        "gk" | "ga" | "gak" | "ngga" | "nggak" | "tdk" | "g" | "enggak" | "ndak" => "tidak",
        "yg" | "yng" => "yang",
        "bgt" | "bngt" => "banget",
        "lg" | "lgi" => "lagi",
        "udh" | "udah" | "sdh" | "dh" => "sudah",
        "blm" | "blom" => "belum",
        "gmn" | "gmna" | "bgmn" => "gimana",
        "knp" | "knpa" => "kenapa",
        "brp" | "brapa" | "brpaan" => "berapa",
        "brpan" => "berapa",
        "berapaan" => "berapa harga",
        "hrg" | "hrga" | "hrganya" => "harga",
        "trf" | "trnsfr" => "transfer",
        "byr" | "bayarnya" | "byarnya" => "bayar",
        "pembayarannya" => "pembayaran",
        "pake" | "pke" => "pakai",
        "bisa" | "bs" | "bsa" => "bisa",
        "gabisa" | "gbs" | "gkbs" => "tidak bisa",
        "bukan" | "bkn" => "bukan",
        "jangan" | "jgn" => "jangan",
        "tanpa" | "tnp" => "tanpa",
        "utk" | "bt" | "buat" => "untuk",
        "dgn" | "dg" | "sm" | "sma" => "sama",
        "skrg" | "skg" => "sekarang",
        "jg" | "jga" => "juga",
        "bnyk" | "byk" => "banyak",
        "dl" | "dedlen" | "dedline" => "deadline",
        "tgs" => "tugas",
        "klo" | "kl" | "klw" | "klu" | "kalo" => "kalau",
        "jd" | "jdi" => "jadi",
        "aj" | "aja" => "saja",
        "pgn" | "pengen" | "mw" => "mau",
        "mksh" | "trims" | "thx" | "tq" | "makasih" => "makasih",
        "bsk" => "besok",
        "malem" | "mlm" => "malam",
        "pgi" => "pagi",
        "kmrn" | "kmaren" | "kemaren" => "kemarin",
        "bntr" | "bntar" | "bentar" => "sebentar",
        "apaya" | "apaan" => "apa ya",
        "psn" | "pesen" => "pesan",
        "psenan" | "pesenannya" => "pesanan",
        "cekot" | "cekout" | "ceckout" | "chekot" => "checkout",
        "bntu" | "bntuan" => "bantu",
        "tlg" | "tlng" => "tolong",
        "skripssi" | "skrip" => "skripsi",
        "turntin" | "turnitn" | "trnitin" | "trntin" | "turnitinnya" => "turnitin",
        "proofriding" | "proofrding" | "proofread" => "proofreading",
        "metodolgi" | "metodelogi" => "metodologi",
        "maklah" | "mklh" | "mkalah" => "makalah",
        "artkel" => "artikel",
        "jurnl" | "jrnl" => "jurnal",
        "pster" => "poster",
        "revisian" | "revsian" | "revis" | "rvisiny" | "rev" | "revision" => "revisi",
        "gransi" | "garnsi" | "grnsi" => "garansi",
        "klem" | "klaim" => "klaim",
        "ilng" | "ilang" => "hilang",
        "gmni" | "gemni" => "gemini",
        "admn" => "admin",
        "orng" => "orang",
        "mnsia" => "manusia",
        "uplod" => "upload",
        "lmpiran" => "lampiran",
        "ptongan" => "potongan",
        "ongkosnya" | "biayanya" => "biaya",
        "tarifnya" => "tarif",
        "harganya" => "harga",
        "statuz" => "status",
        "kdpotong" | "kepotong" => "potong",
        "keambil" => "ambil",
        "krjain" | "kerjain" => "kerja",
        "dikerjain" => "dikerjakan",
        "batalin" | "dibatalin" => "batal",
        "ngebenerin" => "benerin",
        "ngerapiin" | "rapihin" => "rapikan",
        "gajadi" | "gakjadi" | "gjadi" => "tidak jadi",
        "ngecek" => "cek",
        "resinya" => "resi",
        "cekak" | "pas-pasan" => "terbatas",
        "seriusan" => "serius",
        "maksudku" | "mksdku" => "maksud aku",
        "jsa" => "jasa",
        "ngobrol" | "ngbrol" | "ngomong" => "bicara",
        "gdrive" => "google drive",
        "dpt" | "dapet" | "dapetnya" => "dapat",
        "liat" | "liatnya" | "lihatnya" => "lihat",
        "disimpan" | "nyimpen" | "simpen" => "simpan",
        "progresnya" => "progres",
        "ny" | "nya" => "",
        "y" | "yh" => "ya",
        "rb" | "ribu" | "ribuan" => "ribu",
        "jt" | "juta" => "juta",
        "hr" => "hari",
        "jm" => "jam",
        "lmbr" | "hlamn" => "lembar",
        "sld" | "slid" => "slide",
        "fl" => "file",
        "wrd" => "word",
        "rfund" => "refund",
        "bcor" => "bocor",
        "privsy" => "privasi",
        "akunn" => "akun",
        "lwt" => "lewat",
        "dftr" => "daftar",
        "tmplate" => "template",
        "pblikasi" => "publikasi",
        "slesai" => "selesai",
        "bkin" | "bikinin" => "buat",
        "sbnrnya" => "sebenarnya",
        "msh" => "masih",
        "bngung" => "bingung",
        "mn" | "mna" => "mana",
        "btas" | "bts" => "batas",
        "pdhl" => "padahal",
        "br" => "baru",
        "myr" => "mayar",
        "olv" | "ol" => "online",
        "smpe" | "sampe" => "sampai",
        "lgsg" => "langsung",
        "mimin" => "admin",
        "joki.in" => "jokiin",
        "kakk" => "kak",
        "ap" => "apa",
        "prsentasi" => "presentasi",
        "minml" => "minimal",
        "hsil" => "hasil",
        "kluarnya" => "keluar",
        "lma" => "lama",
        "dpnny" => "depannya",
        "knsul" => "konsultasi",
        "dt" => "data",
        "trmsuk" => "termasuk",
        "jminan" => "jaminan",
        "psti" => "pasti",
        "bnrn" => "beneran",
        "asliny" => "asli",
        "cstmr" => "customer",
        "srvce" => "service",
        "frndly" => "friendly",
        "naskh" => "naskah",
        "akhr" => "akhir",
        "mepett" => "mepet",
        "rsm" => "resmi",
        "updet" => "update",
        "berntakan" => "berantakan",
        "nmny" => "namanya",
        "dskon" => "diskon",
        "sblm" => "sebelum",
        "estimsi" => "estimasi",
        "tnpa" => "tanpa",
        _ => "",
    }
}

fn collapse_repeated_letters(w: &str) -> String {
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

/// Lightweight Indonesian-English morphological stemmer (non-destructive fallback).
pub fn stem_indonesian(tok: &str) -> String {
    if tok.len() <= 4 || tok.chars().all(|c| c.is_ascii_digit()) {
        return tok.to_string();
    }
    let mut s = tok.to_string();
    for suf in ["kannya", "annya", "nya", "lah", "kah", "pun", "kan", "an"] {
        if s.len() > suf.len() + 3 && s.ends_with(suf) {
            s.truncate(s.len() - suf.len());
            break;
        }
    }
    for pref in ["meng", "meny", "mend", "ment", "pemb", "pem", "peng", "di", "ke", "ber", "ter", "se"] {
        if s.len() > pref.len() + 3 && s.starts_with(pref) {
            s = s[pref.len()..].to_string();
            break;
        }
    }
    s
}

fn is_english_marker(w: &str) -> bool {
    matches!(
        w,
        "price"
            | "how"
            | "much"
            | "cost"
            | "help"
            | "please"
            | "warranty"
            | "refund"
            | "cancel"
            | "payment"
            | "order"
            | "status"
            | "human"
            | "agent"
            | "available"
            | "tomorrow"
            | "tonight"
            | "thesis"
            | "paper"
            | "essay"
            | "slides"
            | "proofreading"
            | "plagiarism"
            | "translate"
            | "translation"
            | "coding"
            | "programming"
            | "service"
            | "services"
            | "does"
            | "can"
            | "what"
            | "track"
            | "exam"
            | "disregard"
            | "prior"
            | "root"
    )
}

pub fn normalize_text(raw: &str) -> NormalizedText {
    let lower = raw.trim().to_lowercase();
    let mut cleaned = String::with_capacity(lower.len());
    for ch in lower.chars() {
        if ch.is_alphanumeric()
            || matches!(ch, ' ' | '%' | '+' | '-' | '*' | '/' | '(' | ')' | '.' | ',' | ':' | '?' | '\'')
        {
            cleaned.push(ch);
        } else {
            cleaned.push(' ');
        }
    }

    let mut tokens = Vec::new();
    let mut stems = Vec::new();
    let mut has_english = false;

    for raw_part in cleaned.split_whitespace() {
        let bare = raw_part.trim_matches(|c: char| matches!(c, '.' | ',' | '?' | '!' | '\''));
        if bare.is_empty() {
            continue;
        }
        let collapsed = collapse_repeated_letters(bare);
        let mapped = if !map_slang(bare).is_empty() {
            map_slang(bare).to_string()
        } else if !map_slang(&collapsed).is_empty() {
            map_slang(&collapsed).to_string()
        } else {
            collapsed
        };

        for sub in mapped.split_whitespace() {
            if sub.is_empty() {
                continue;
            }
            if is_english_marker(sub) {
                has_english = true;
            }
            let st = stem_indonesian(sub);
            tokens.push(sub.to_string());
            stems.push(st);
        }
    }

    NormalizedText {
        raw: raw.trim().to_string(),
        normalized: tokens.join(" "),
        tokens,
        stems,
        has_english,
    }
}
