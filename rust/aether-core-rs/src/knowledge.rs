#![forbid(unsafe_code)]

use crate::types::BusinessCategory;

#[derive(Debug, Clone)]
pub struct CatalogService {
    pub id: &'static str,
    pub title: &'static str,
    pub business_category: BusinessCategory,
    pub catalog_group: &'static str,
    pub price_label: &'static str,
    pub price_num: u64,
    pub min_order: Option<&'static str>,
    pub estimated_time: &'static str,
    pub revision_terms: &'static str,
    pub warranty_days: Option<u32>,
    pub dynamic_stock_promo: bool,
    pub summary: &'static str,
    pub not_included: &'static [&'static str],
    pub canonical_terms: &'static [&'static str],
}

pub const OFFICIAL_WEBSITE: &str = "https://jokiin.my.id/";
pub const ADMIN_HOURS_WIB: &str = "05.00 - 22.00 WIB";
pub const ADMIN_WHATSAPPS: [&str; 3] = [
    "Admin 1: +62 822-4504-6266",
    "Admin 2: +60 11-5563-9233",
    "Admin 3: +62 896-2075-0316",
];

pub const OFFICIAL_SERVICES: &[CatalogService] = &[
    CatalogService {
        id: "makalah",
        title: "Jasa Makalah",
        business_category: BusinessCategory::Reguler,
        catalog_group: "Akademik",
        price_label: "Rp2.000 / lembar (min. 10 lembar)",
        price_num: 2000,
        min_order: Some("10 lembar"),
        estimated_time: "1 Hari Kerja",
        revision_terms: "Maksimal 2x Revisi Minor",
        warranty_days: None,
        dynamic_stock_promo: false,
        summary: "Pendampingan penyusunan makalah yang rapi dan terstruktur beserta formatting, layout, dan daftar pustaka.",
        not_included: &["Riset data primer", "Wawancara lapangan"],
        canonical_terms: &["makalah", "paper"],
    },
    CatalogService {
        id: "ppt",
        title: "Desain PPT",
        business_category: BusinessCategory::Reguler,
        catalog_group: "Desain",
        price_label: "Mulai dari Rp13.000",
        price_num: 13000,
        min_order: None,
        estimated_time: "1 Hari Kerja",
        revision_terms: "Maksimal 2x Revisi",
        warranty_days: None,
        dynamic_stock_promo: false,
        summary: "Desain slide presentasi PowerPoint yang rapi, menarik, dan konsisten untuk tugas kuliah, seminar, atau proposal.",
        not_included: &["Pembuatan materi dari nol", "Animasi kompleks/Video 3D"],
        canonical_terms: &["ppt", "powerpoint", "presentasi", "slide", "slides", "deck", "salindia"],
    },
    CatalogService {
        id: "poster",
        title: "Desain Poster",
        business_category: BusinessCategory::Reguler,
        catalog_group: "Desain",
        price_label: "Mulai dari Rp45.000",
        price_num: 45000,
        min_order: None,
        estimated_time: "1 Hari Kerja",
        revision_terms: "Maksimal 2x Revisi",
        warranty_days: None,
        dynamic_stock_promo: false,
        summary: "Desain visual poster custom dalam file digital siap pakai untuk acara, kampanye, organisasi, maupun tugas visual.",
        not_included: &["Pencetakan fisik", "Fotografi produk"],
        canonical_terms: &["poster", "flyer", "banner", "infografis"],
    },
    CatalogService {
        id: "pembuatan-cv",
        title: "Pembuatan CV",
        business_category: BusinessCategory::Reguler,
        catalog_group: "Desain",
        price_label: "Rp10.000",
        price_num: 10000,
        min_order: None,
        estimated_time: "1 Hari Kerja",
        revision_terms: "Maksimal 2x Revisi",
        warranty_days: None,
        dynamic_stock_promo: false,
        summary: "Pembuatan CV ATS-friendly dengan format file PDF dan Word siap pakai untuk magang, kerja, atau beasiswa.",
        not_included: &["Penulisan portofolio kompleks", "Desain video CV"],
        canonical_terms: &["cv", "curriculum vitae", "resume", "riwayat hidup", "ats"],
    },
    CatalogService {
        id: "editing",
        title: "Edit & Revisi Karya Ilmiah",
        business_category: BusinessCategory::Reguler,
        catalog_group: "Editing",
        price_label: "Mulai dari Rp60.000",
        price_num: 60000,
        min_order: None,
        estimated_time: "1 Hari Kerja",
        revision_terms: "Maksimal 1x Revisi",
        warranty_days: None,
        dynamic_stock_promo: false,
        summary: "Penyuntingan kalimat (proofreading), perbaikan typo/ejaan, serta perapian struktur dan format naskah karya ilmiah yang sudah ada.",
        not_included: &["Penerjemahan", "Penulisan ulang secara drastis"],
        canonical_terms: &[
            "editing",
            "proofreading",
            "proofread",
            "sunting",
            "penyuntingan",
            "typo",
            "ejaan",
            "perapian",
            "rapikan",
            "format",
        ],
    },
    CatalogService {
        id: "skripsi",
        title: "Bantuan Skripsi",
        business_category: BusinessCategory::Reguler,
        catalog_group: "Penelitian",
        price_label: "Rp16.000.000",
        price_num: 16000000,
        min_order: None,
        estimated_time: "Fleksibel (sesuai kesepakatan)",
        revision_terms: "Sesuai kesepakatan",
        warranty_days: None,
        dynamic_stock_promo: false,
        summary: "Konsultasi dan pendampingan formatting, perapian struktur dokumen, daftar isi otomatis, serta penyesuaian sitasi dan referensi tugas akhir.",
        not_included: &["Mengerjakan skripsi secara penuh atas nama mahasiswa", "Pengolahan SPSS"],
        canonical_terms: &["skripsi", "tugas akhir", "sitasi", "penomoran"],
    },
    CatalogService {
        id: "turnitin",
        title: "Cek Turnitin",
        business_category: BusinessCategory::Reguler,
        catalog_group: "Pengecekan",
        price_label: "Rp10.000",
        price_num: 10000,
        min_order: None,
        estimated_time: "1-2 Jam",
        revision_terms: "Tidak ada revisi",
        warranty_days: None,
        dynamic_stock_promo: false,
        summary: "Pemeriksaan persentase kemiripan (similarity) karya ilmiah dengan hasil file PDF resmi, tanpa jasa parafrase.",
        not_included: &["Jasa penurunan persentase (parafrase)", "Manipulasi skor plagiarisme"],
        canonical_terms: &["turnitin", "similarity", "plagiasi", "plagiarisme", "kemiripan", "kesamaan"],
    },
    CatalogService {
        id: "artikel",
        title: "Jasa Artikel",
        business_category: BusinessCategory::Reguler,
        catalog_group: "Penulisan",
        price_label: "Rp8.000 / lembar",
        price_num: 8000,
        min_order: None,
        estimated_time: "1-2 Hari Kerja",
        revision_terms: "Maksimal 1x Revisi",
        warranty_days: None,
        dynamic_stock_promo: false,
        summary: "Penulisan artikel populer, esai pendek, atau tugas artikel terstruktur dengan riset materi dasar.",
        not_included: &["Publikasi ke media massa"],
        canonical_terms: &["artikel", "esai", "essay"],
    },
    CatalogService {
        id: "jurnal",
        title: "Bantuan Jurnal",
        business_category: BusinessCategory::Reguler,
        catalog_group: "Penelitian",
        price_label: "Mulai dari Rp80.000",
        price_num: 80000,
        min_order: None,
        estimated_time: "1-2 Hari Kerja",
        revision_terms: "Maksimal 2x Revisi",
        warranty_days: None,
        dynamic_stock_promo: false,
        summary: "Pendampingan review jurnal, bantuan review literatur, dan penyesuaian template jurnal akademik mahasiswa.",
        not_included: &["Penulisan jurnal dari nol", "Jaminan Accepted publikasi"],
        canonical_terms: &["jurnal", "template", "publikasi", "sinta", "accepted"],
    },
    CatalogService {
        id: "gemini-pro-18-bulan",
        title: "Gemini Pro 18 Bulan",
        business_category: BusinessCategory::Spesial,
        catalog_group: "Digital",
        price_label: "Harga dasar Rp50.000 (harga promo & stok dinamis mengikuti banner live di website)",
        price_num: 50000,
        min_order: None,
        estimated_time: "Instan (10-30 Menit)",
        revision_terms: "Garansi akses 7 hari (1 minggu)",
        warranty_days: Some(7),
        dynamic_stock_promo: true,
        summary: "Akun pribadi siap pakai Gemini Advanced 18 bulan kategori Penawaran Spesial, batas pembelian 1x per orang per hari, garansi akses 7 hari.",
        not_included: &["Penggantian di luar masa garansi 7 hari tanpa verifikasi admin"],
        canonical_terms: &["gemini", "gacha", "gemini pro", "gemini advanced"],
    },
];

pub struct UnlistedTopic {
    pub id: &'static str,
    pub label: &'static str,
    pub explanation: &'static str,
    pub note: &'static str,
}

pub const UNLISTED_TOPICS: &[UnlistedTopic] = &[
    UnlistedTopic {
        id: "metodologi",
        label: "Bimbingan Metodologi Penelitian",
        explanation: "Metodologi penelitian adalah cara sistematis untuk merancang, mengumpulkan, dan menganalisis data penelitian (seperti metode kuantitatif, kualitatif, atau campuran).",
        note: "Tarif konsultasi atau bimbingan metodologi secara terpisah tidak tercantum di katalog publik (status: UNKNOWN) sehingga perlu konfirmasi langsung dengan Admin resmi JOKI.IN.",
    },
    UnlistedTopic {
        id: "slr",
        label: "Systematic Literature Review (SLR)",
        explanation: "Systematic Literature Review (SLR) adalah metode tinjauan pustaka sistematis menggunakan protokol pencarian, kriteria inklusi/eksklusi, dan sintesis temuan berbagai studi secara transparan.",
        note: "Tarif khusus layanan SLR tidak tercantum di katalog publik (status: UNKNOWN). Untuk penyesuaian template jurnal atau review literatur dasar tersedia Bantuan Jurnal (mulai dari Rp80.000).",
    },
    UnlistedTopic {
        id: "statistik",
        label: "Analisis Data & Pengolahan Statistik (SPSS)",
        explanation: "Analisis dan pengolahan statistik mencakup uji validitas, reliabilitas, regresi, uji beda, dan visualisasi data penelitian.",
        note: "Ketersediaan dan tarif pengolahan statistik/SPSS belum tercantum di katalog publik (status: UNKNOWN), dan pengolahan SPSS tidak termasuk dalam paket Bantuan Skripsi standar.",
    },
    UnlistedTopic {
        id: "tesis",
        label: "Pendampingan Tesis (S2)",
        explanation: "Tesis adalah karya ilmiah jenjang pascasarjana (S2) yang memiliki kedalaman riset dan metodologi jauh lebih tinggi dibandingkan esai, artikel, maupun skripsi S1.",
        note: "Tarif dan ketersediaan pendampingan tesis tidak tercantum di katalog publik JOKI.IN (status: UNKNOWN) sehingga perlu konfirmasi Admin resmi.",
    },
    UnlistedTopic {
        id: "penerjemahan",
        label: "Penerjemahan Dokumen",
        explanation: "Penerjemahan dokumen mengalihkan naskah antarbahasa dengan menjaga ketepatan istilah ilmiah.",
        note: "Layanan penerjemahan tidak termasuk paket Edit & Revisi Karya Ilmiah dan belum tercantum tarifnya di katalog publik (status: UNKNOWN).",
    },
    UnlistedTopic {
        id: "pemrograman",
        label: "Pemrograman & Konsultasi Teknologi",
        explanation: "Pendampingan pemrograman mencakup konsultasi kode, debugging, dan arsitektur aplikasi.",
        note: "Layanan pemrograman atau konsultasi teknologi belum tercantum tarifnya di katalog publik JOKI.IN (status: UNKNOWN) dan perlu konfirmasi Admin resmi.",
    },
];

pub fn find_service(id: &str) -> Option<&'static CatalogService> {
    OFFICIAL_SERVICES.iter().find(|s| s.id == id)
}

pub fn find_unlisted(id: &str) -> Option<&'static UnlistedTopic> {
    UNLISTED_TOPICS.iter().find(|u| u.id == id)
}

pub fn find_affordable_services(budget: u64) -> Vec<&'static CatalogService> {
    let mut matches: Vec<&CatalogService> = OFFICIAL_SERVICES
        .iter()
        .filter(|s| s.id != "gemini-pro-18-bulan" && s.price_num <= budget)
        .collect();
    matches.sort_by_key(|s| s.price_num);
    matches
}

pub struct KnowledgeDoc {
    pub id: &'static str,
    pub category: &'static str,
    pub title: &'static str,
    pub content: &'static str,
    pub service_id: Option<&'static str>,
}

pub const KNOWLEDGE_DOCS: &[KnowledgeDoc] = &[
    KnowledgeDoc {
        id: "kb-company-hours",
        category: "company",
        title: "Identitas & Jam Operasional JOKI.IN",
        content: "Website jokiin.my.id buka 24 jam. Jam aktif Admin manusia adalah 05.00 - 22.00 WIB; pesan atau verifikasi di luar jam tersebut diproses mulai pukul 05.00 WIB. AETHER AI adalah asisten AI resmi, bukan admin manusia.",
        service_id: None,
    },
    KnowledgeDoc {
        id: "kb-categories",
        category: "catalog",
        title: "Kategori Layanan REGULER, SPESIAL, DIGITAL",
        content: "Kategori REGULER (awalan NUG) mencakup katalog akademik/desain utama; SPESIAL (awalan SPCL) mencakup Penawaran Spesial dengan stok & diskon dinamis seperti Gemini Pro 18 Bulan; DIGITAL ada di portal /produk-digital/home/ (butuh login akun). Keranjang REGULER dan SPESIAL dibayar terpisah.",
        service_id: None,
    },
    KnowledgeDoc {
        id: "kb-checkout-attachments",
        category: "checkout",
        title: "Checkout Tamu, Lampiran R2, dan Kontak Pengiriman",
        content: "Bisa checkout sebagai Tamu tanpa login atau login Email/Google. Form checkout wajib mengisi Judul Tugas, Deadline (minimal tanggal WIB berjalan), Catatan, Nama Lengkap, WhatsApp (+62 atau +60 tanpa angka 0 di depan), dan Gmail aktif untuk pengiriman hasil dan notifikasi; NIM bersifat opsional. Lampiran maksimal 10 file (total 50 MB, PDF/DOC/DOCX/ZIP/JPG/JPEG/PNG) di Cloudflare R2 privat atau tautan Google Drive Anyone with the link.",
        service_id: None,
    },
    KnowledgeDoc {
        id: "kb-payment-mayar",
        category: "payment",
        title: "Pembayaran Resmi Mayar",
        content: "Pembayaran diproses melalui Mayar (E-Wallet, QRIS, Virtual Account, Retail, Agen Pembayaran). Pesanan reguler masuk antrean setelah pembayaran tercatat lunas. Tidak ada skema cicilan/DP otomatis di web dan AETHER tidak bisa memverifikasi transaksi secara mandiri.",
        service_id: None,
    },
    KnowledgeDoc {
        id: "kb-order-tracking",
        category: "order_tracking",
        title: "Pelacakan Status Pesanan",
        content: "Cek pesanan dapat dilakukan tanpa login di menu Cek Pesanan / Pesanan Saya dengan Order ID (NUG... atau SPCL...). Status: Pesanan Dibuat -> Pembayaran Dikonfirmasi -> Sedang Dikerjakan -> Pesanan Selesai -> Hasil Dikirim.",
        service_id: None,
    },
    KnowledgeDoc {
        id: "kb-warranty-digital",
        category: "warranty",
        title: "Garansi Produk Digital vs Layanan",
        content: "Garansi akses 7 hari (1 minggu) berlaku khusus produk digital seperti Gemini Pro 18 Bulan sesuai kartu produk, tidak universal untuk seluruh layanan JOKI.IN. Klaim memerlukan tanggal pembelian dan bukti transaksi; jika lewat 7 hari tidak ada janji penggantian otomatis.",
        service_id: Some("gemini-pro-18-bulan"),
    },
    KnowledgeDoc {
        id: "kb-revision-refund",
        category: "after_sales",
        title: "Kebijakan Revisi, Perubahan Brief, & Refund",
        content: "Revisi mengikuti ketentuan tiap layanan (Turnitin tidak ada revisi; Editing/Artikel 1x; Makalah/PPT/Poster/CV/Jurnal 2x; Skripsi sesuai kesepakatan). Perubahan topik di luar brief awal perlu kesepakatan ulang admin. Pembatalan dan refund tidak diproses otomatis di web.",
        service_id: None,
    },
    KnowledgeDoc {
        id: "kb-privacy-r2",
        category: "privacy",
        title: "Privasi Data, Google OAuth, R2, dan Penghapusan File",
        content: "Lampiran disimpan privat di Cloudflare R2 untuk admin terautentikasi. Login Google tidak membaca inbox Gmail atau file Google Drive pribadi. Belum ada tombol hapus data mandiri; permintaan hapus lampiran atau data tugas diajukan ke Admin resmi (05.00 - 22.00 WIB) dengan kode pesanan dan Gmail terkait.",
        service_id: None,
    },
];
