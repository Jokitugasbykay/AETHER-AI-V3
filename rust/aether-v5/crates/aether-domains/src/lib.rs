#![forbid(unsafe_code)]

pub mod education;

use std::collections::BTreeMap;
use aether_core::{DomainId, EpistemicGrade, QueryFacet};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct DomainManifest {
    pub id: DomainId,
    pub name: &'static str,
    pub allowed_tools: &'static [&'static str],
    pub read_only: bool,
    pub response_language: &'static str,
}

pub const JOKIIN_MANIFEST: DomainManifest = DomainManifest {
    id: DomainId::Jokiin,
    name: "jokiin.customer-service",
    allowed_tools: &[
        "catalog_lookup",
        "policy_lookup",
        "order_format_check",
        "prepare_escalation",
    ],
    read_only: true,
    response_language: "id-ID",
};

pub const TRADING_MANIFEST: DomainManifest = DomainManifest {
    id: DomainId::Trading,
    name: "trading.journal",
    allowed_tools: &[
        "trade_summary_stats",
        "session_comparison",
        "pair_ranking",
        "risk_position_calc",
    ],
    read_only: true,
    response_language: "id-ID",
};

#[derive(Debug, Clone)]
pub struct ServiceRecord {
    pub id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub price_label: &'static str,
    pub price_num: u64,
    pub eta: &'static str,
    pub revision: &'static str,
    pub scope: &'static str,
    pub excluded: &'static str,
}

pub const OFFICIAL_SERVICES: &[ServiceRecord] = &[
    ServiceRecord {
        id: "makalah",
        title: "Jasa Makalah",
        category: "REGULER",
        price_label: "Rp2.000 / lembar (min. 10 lembar)",
        price_num: 2_000,
        eta: "1 Hari Kerja",
        revision: "Maksimal 2x Revisi (minor)",
        scope: "Penyusunan, pengetikan, formatting, layout, dan daftar pustaka makalah kuliah.",
        excluded: "Tidak termasuk riset data primer atau wawancara lapangan.",
    },
    ServiceRecord {
        id: "ppt",
        title: "Desain PPT",
        category: "REGULER",
        price_label: "Mulai dari Rp13.000",
        price_num: 13_000,
        eta: "1 Hari Kerja",
        revision: "Maksimal 2x Revisi",
        scope: "Desain slide presentasi kuliah/seminar profesional berdasarkan materi pelanggan.",
        excluded: "Tidak termasuk penyusunan materi dari nol atau animasi 3D kompleks.",
    },
    ServiceRecord {
        id: "poster",
        title: "Desain Poster",
        category: "REGULER",
        price_label: "Mulai dari Rp45.000",
        price_num: 45_000,
        eta: "1 Hari Kerja",
        revision: "Maksimal 2x Revisi",
        scope: "Poster visual custom file digital siap cetak/unggah.",
        excluded: "Tidak termasuk pencetakan fisik atau fotografi produk.",
    },
    ServiceRecord {
        id: "pembuatan-cv",
        title: "Pembuatan CV",
        category: "REGULER",
        price_label: "Rp10.000",
        price_num: 10_000,
        eta: "1 Hari Kerja",
        revision: "Maksimal 2x Revisi",
        scope: "CV ATS-friendly siap pakai dalam format PDF dan Word.",
        excluded: "Berlaku untuk keperluan akademik, magang, maupun lamaran kerja umum.",
    },
    ServiceRecord {
        id: "editing",
        title: "Edit & Revisi Karya Ilmiah",
        category: "REGULER",
        price_label: "Mulai dari Rp60.000",
        price_num: 60_000,
        eta: "1 Hari Kerja",
        revision: "Maksimal 1x Revisi",
        scope: "Proofreading ejaan/typo, perbaikan kalimat, dan perapian format naskah.",
        excluded: "Tidak mencakup penerjemahan bahasa atau penulisan ulang drastis.",
    },
    ServiceRecord {
        id: "skripsi",
        title: "Bantuan Skripsi",
        category: "PENELITIAN",
        price_label: "Rp13.000.000 (promo HEMAT 19% dari harga normal Rp16.000.000)",
        price_num: 13_000_000,
        eta: "Sesuai detail pesanan & kesepakatan",
        revision: "Sesuai ketentuan layanan & konfirmasi Admin",
        scope: "Konsultasi dan pendampingan formatting untuk tugas akhir mahasiswa.",
        excluded: "Untuk kebutuhan per bab (Bab 4/Bab 5/Proposal/Olah Data) tersedia layanan terpisah di katalog.",
    },
    ServiceRecord {
        id: "turnitin",
        title: "Cek Turnitin",
        category: "REGULER",
        price_label: "Rp10.000 (catatan katalog sebelumnya; belum tampil di grid harga utama website saat sinkronisasi)",
        price_num: 10_000,
        eta: "1-2 Jam",
        revision: "Tidak ada revisi",
        scope: "Pemeriksaan persentase similarity dengan laporan hasil PDF resmi.",
        excluded: "Tidak termasuk jasa parafrase (tersedia terpisah: Joki Parafrase) atau manipulasi skor.",
    },
    ServiceRecord {
        id: "artikel",
        title: "Jasa Artikel",
        category: "PENULISAN",
        price_label: "Rp8.000 / lembar",
        price_num: 8_000,
        eta: "Sesuai detail pesanan & kesepakatan",
        revision: "Sesuai ketentuan layanan",
        scope: "Penulisan artikel populer atau tugas artikel sesuai tema, riset materi dasar, bebas plagiasi.",
        excluded: "Bukan publikasi jurnal terakreditasi.",
    },
    ServiceRecord {
        id: "jurnal",
        title: "Bantuan Jurnal",
        category: "PENELITIAN",
        price_label: "Mulai dari Rp80.000",
        price_num: 80_000,
        eta: "Sesuai detail pesanan & kesepakatan",
        revision: "Sesuai ketentuan layanan",
        scope: "Review literatur dan penyesuaian format template jurnal ilmiah.",
        excluded: "Tidak menjamin status Accepted publikasi.",
    },
    ServiceRecord {
        id: "parafrase",
        title: "Joki Parafrase",
        category: "EDITING",
        price_label: "Mulai dari Rp50.000",
        price_num: 50_000,
        eta: "Sesuai detail pesanan & kesepakatan",
        revision: "Sesuai ketentuan layanan",
        scope: "Penulisan ulang kalimat akademik agar natural, runtut, bebas pengulangan kaku, dan mempertahankan makna serta sitasi.",
        excluded: "Tidak mencakup perubahan data penelitian asli.",
    },
    ServiceRecord {
        id: "olah-data-kualitatif",
        title: "Joki Olah Data Kualitatif",
        category: "KONSULTASI",
        price_label: "Rp900.000",
        price_num: 900_000,
        eta: "Sesuai detail pesanan & kesepakatan",
        revision: "Sesuai ketentuan layanan",
        scope: "Pengolahan transkrip wawancara, koding tema, dan ringkasan temuan memakai NVivo berbasis data pelanggan.",
        excluded: "Berbasis data wawancara/transkrip yang disediakan pelanggan.",
    },
    ServiceRecord {
        id: "olah-data-kuantitatif",
        title: "Joki Olah Data Kuantitatif",
        category: "KONSULTASI",
        price_label: "Rp500.000",
        price_num: 500_000,
        eta: "Sesuai detail pesanan & kesepakatan",
        revision: "Sesuai ketentuan layanan",
        scope: "Uji statistik deskriptif, validitas, reliabilitas, asumsi klasik, regresi, atau SEM-PLS memakai SPSS maupun SmartPLS.",
        excluded: "Tidak mencakup pemalsuan data responden.",
    },
    ServiceRecord {
        id: "konversi-artikel",
        title: "Joki Konversi Artikel",
        category: "PENULISAN",
        price_label: "Rp500.000",
        price_num: 500_000,
        eta: "Sesuai detail pesanan & kesepakatan",
        revision: "Sesuai ketentuan layanan",
        scope: "Mengubah skripsi, tesis, atau laporan panjang menjadi naskah artikel IMRAD sesuai gaya kutipan (APA, IEEE, Vancouver) dan template jurnal.",
        excluded: "Tidak menjamin status Accepted publikasi.",
    },
    ServiceRecord {
        id: "laporan",
        title: "Joki Laporan",
        category: "AKADEMIK",
        price_label: "Rp250.000",
        price_num: 250_000,
        eta: "Sesuai detail pesanan & kesepakatan",
        revision: "Sesuai ketentuan layanan",
        scope: "Penyusunan dan perapian laporan praktikum, magang, atau KKN berdasarkan catatan kegiatan dan data lapangan pelanggan.",
        excluded: "Berbasis data kegiatan/lapangan dari pelanggan.",
    },
    ServiceRecord {
        id: "mini-riset",
        title: "Joki Mini Riset",
        category: "PENELITIAN",
        price_label: "Rp500.000",
        price_num: 500_000,
        eta: "Sesuai detail pesanan & kesepakatan",
        revision: "Sesuai ketentuan layanan",
        scope: "Penyusunan laporan mini riset kuliah dari latar belakang, metode singkat, hingga pembahasan temuan.",
        excluded: "Skala tugas kuliah, bukan riset hibah multi-tahun.",
    },
    ServiceRecord {
        id: "proposal-skripsi",
        title: "Joki Proposal Skripsi",
        category: "PENELITIAN",
        price_label: "Rp1.300.000",
        price_num: 1_300_000,
        eta: "Sesuai detail pesanan & kesepakatan",
        revision: "Sesuai ketentuan layanan",
        scope: "Penyusunan naskah proposal skripsi Bab 1 sampai Bab 3 beserta tinjauan pustaka dan desain metode.",
        excluded: "Belum termasuk pengerjaan Bab 4 atau Bab 5.",
    },
    ServiceRecord {
        id: "proposal-tesis",
        title: "Joki Proposal Tesis",
        category: "PENELITIAN",
        price_label: "Rp1.800.000",
        price_num: 1_800_000,
        eta: "Sesuai detail pesanan & kesepakatan",
        revision: "Sesuai ketentuan layanan",
        scope: "Penyusunan proposal tesis pascasarjana, identifikasi research gap, kerangka pemikiran, hipotesis, dan rancangan metodologi.",
        excluded: "Belum termasuk olah data atau bab hasil tesis.",
    },
    ServiceRecord {
        id: "skripsi-bab-4",
        title: "Joki Skripsi Bab 4",
        category: "PENELITIAN",
        price_label: "Rp700.000",
        price_num: 700_000,
        eta: "Sesuai detail pesanan & kesepakatan",
        revision: "Sesuai ketentuan layanan",
        scope: "Penulisan Bab 4 hasil penelitian dan pembahasan yang menghubungkan temuan data dengan teori Bab 2 dan studi terdahulu.",
        excluded: "Membutuhkan hasil data/bab sebelumnya dari pelanggan.",
    },
    ServiceRecord {
        id: "skripsi-bab-5",
        title: "Joki Skripsi Bab 5",
        category: "PENELITIAN",
        price_label: "Rp800.000",
        price_num: 800_000,
        eta: "Sesuai detail pesanan & kesepakatan",
        revision: "Sesuai ketentuan layanan",
        scope: "Penyusunan Bab 5 kesimpulan, keterbatasan penelitian, implikasi praktis/teoritis, dan saran selaras dengan Bab 4.",
        excluded: "Membutuhkan naskah Bab 4 pelanggan.",
    },
    ServiceRecord {
        id: "artikel-jurnal",
        title: "Joki Artikel Jurnal",
        category: "PENELITIAN",
        price_label: "Rp500.000",
        price_num: 500_000,
        eta: "Sesuai detail pesanan & kesepakatan",
        revision: "Sesuai ketentuan layanan",
        scope: "Penyusunan artikel berbasis studi literatur sesuai struktur IMRAD dan template berkala ilmiah.",
        excluded: "Tidak menjamin status Accepted publikasi.",
    },
    ServiceRecord {
        id: "systematic-literature-review",
        title: "Joki Systematic Literature Review",
        category: "PENELITIAN",
        price_label: "Rp1.300.000",
        price_num: 1_300_000,
        eta: "Sesuai detail pesanan & kesepakatan",
        revision: "Sesuai ketentuan layanan",
        scope: "Pengerjaan Systematic Literature Review mengikuti protokol seleksi PRISMA, kriteria inklusi-eksklusi, hingga tabel ekstraksi data.",
        excluded: "Mengikuti ketersediaan database jurnal akses terbuka/pelanggan.",
    },
    ServiceRecord {
        id: "gemini-pro-18-bulan",
        title: "Gemini Pro 18 Bulan",
        category: "SPESIAL",
        price_label: "Harga dasar Rp50.000 (akses katalog /produk-digital/home/ kini memerlukan login akun)",
        price_num: 50_000,
        eta: "Instan (10-30 Menit)",
        revision: "Garansi akses 7 hari (mengikuti kartu produk)",
        scope: "Akun pribadi siap pakai (bukan sharing), batas 1x per orang per hari.",
        excluded: "Garansi 7 hari tidak berlaku universal untuk layanan reguler.",
    },
];

pub fn lookup_service(id: &str) -> Option<&'static ServiceRecord> {
    OFFICIAL_SERVICES.iter().find(|s| s.id == id)
}

#[derive(Debug, Clone)]
pub struct FactProposition {
    pub id: &'static str,
    pub facet: QueryFacet,
    pub domain: DomainId,
    pub grade: EpistemicGrade,
    pub statement_id: &'static str,
    pub statement_en: &'static str,
    pub provenance: &'static str,
}

pub const OFFICIAL_FACT_PROPOSITIONS: &[FactProposition] = &[
    FactProposition {
        id: "prop-catalog-discovery",
        facet: QueryFacet::CatalogDiscovery,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "JOKI.IN menyediakan layanan Akademik (Makalah Rp2.000/lembar min. 10, Laporan Rp250.000), Desain (CV Rp10.000, PPT Rp13.000, Poster mulai Rp45.000), Penulisan (Artikel Rp8.000/lembar, Konversi Artikel Rp500.000), Editing (Parafrase mulai Rp50.000, Edit Karya Ilmiah mulai Rp60.000), Penelitian (Jurnal mulai Rp80.000, Mini Riset/Artikel Jurnal Rp500.000, Bab 4 Rp700.000, Bab 5 Rp800.000, Proposal Skripsi/SLR Rp1.300.000, Proposal Tesis Rp1.800.000, Skripsi promo Rp13.000.000 dari Rp16.000.000), serta Konsultasi Olah Data (Kuantitatif SPSS/SmartPLS Rp500.000, Kualitatif NVivo Rp900.000).",
        statement_en: "JOKI.IN offers Academic (Makalah Rp2,000/page min. 10, Laporan Rp250,000), Design (CV Rp10,000, PPT Rp13,000, Poster from Rp45,000), Writing (Artikel Rp8,000/page, Konversi Artikel Rp500,000), Editing (Parafrase from Rp50,000, Edit Karya Ilmiah from Rp60,000), Research (Jurnal from Rp80,000, Mini Riset/Artikel Jurnal Rp500,000, Bab 4 Rp700,000, Bab 5 Rp800,000, Proposal Skripsi/SLR Rp1,300,000, Proposal Tesis Rp1,800,000, Skripsi promo Rp13,000,000), and Data Analysis (SPSS/SmartPLS Rp500,000, NVivo Rp900,000).",
        provenance: "https://jokiin.my.id/#harga",
    },
    FactProposition {
        id: "prop-guest-checkout",
        facet: QueryFacet::GuestCheckoutNoLogin,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "Tidak wajib daftar akun: jokiin.my.id mendukung Checkout sebagai Tamu (tanpa login) untuk memesan layanan.",
        statement_en: "No account registration is required: jokiin.my.id supports Guest Checkout without logging in.",
        provenance: "https://jokiin.my.id/help#faq",
    },
    FactProposition {
        id: "prop-checkout-process",
        facet: QueryFacet::CheckoutProcess,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "Alur pemesanan di jokiin.my.id: pilih layanan -> klik Checkout atau Tambah ke Keranjang -> isi Detail Tugas (judul, tenggat waktu WIB, catatan, kontak aktif WA +62/+60 & Gmail, lampiran/link Drive) -> selesaikan pembayaran melalui Mayar.",
        statement_en: "Order flow on jokiin.my.id: select a service -> Checkout or Add to Cart -> fill in Task Details (title, WIB deadline, notes, active WhatsApp +62/+60 & Gmail, attachments/Drive link) -> pay via Mayar.",
        provenance: "https://jokiin.my.id/#cara-pesan",
    },
    FactProposition {
        id: "prop-cart-vs-checkout",
        facet: QueryFacet::CheckoutCartVsDirect,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "Perbedaan Checkout langsung dan Keranjang: Checkout langsung hanya membeli 1 layanan yang dipilih, sedangkan Keranjang digunakan untuk mengumpulkan beberapa layanan sebelum checkout sekaligus.",
        statement_en: "Direct Checkout purchases a single selected service immediately, whereas Cart collects multiple services before checking out together.",
        provenance: "https://jokiin.my.id/help#faq",
    },
    FactProposition {
        id: "prop-attachment-limits",
        facet: QueryFacet::AttachmentLimits,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "Batas unggahan lampiran di formulir checkout adalah maksimal 10 file dengan total ukuran gabungan 50 MB (format PDF, DOC, DOCX, ZIP, JPG, JPEG, atau PNG). Untuk file lebih besar atau lebih banyak, tempelkan tautan Google Drive yang diatur ke Anyone with the link.",
        statement_en: "Checkout uploads are capped at 10 files and 50 MB total (PDF, DOC, DOCX, ZIP, JPG, JPEG, PNG). For larger files, attach a Google Drive link set to Anyone with the link.",
        provenance: "https://jokiin.my.id/terms#03",
    },
    FactProposition {
        id: "prop-payment-mayar",
        facet: QueryFacet::PaymentMethodsMayar,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "Pembayaran online resmi diproses melalui gerbang pembayaran Mayar (mendukung QRIS, e-wallet, dan Virtual Account). Pesanan reguler diproses ke antrean setelah pembayaran tercatat lunas.",
        statement_en: "Online payments are processed via Mayar (QRIS, e-wallet, Virtual Account). Regular orders enter processing once payment is settled in full.",
        provenance: "https://jokiin.my.id/terms#04",
    },
    FactProposition {
        id: "prop-payment-no-card",
        facet: QueryFacet::PaymentPrivacyNoCard,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "Tidak, JOKI.IN tidak mengumpulkan dan tidak menyimpan nomor kartu bank/debit/kredit, kode CVV, maupun PIN Anda; seluruh pemrosesan pembayaran ditangani langsung oleh Mayar dan JOKI.IN hanya menerima tautan bayar, referensi transaksi, metode, dan status pembayaran.",
        statement_en: "No, JOKI.IN never collects or stores bank card numbers, CVV codes, or PINs; Mayar processes the transaction and only returns payment status and reference metadata.",
        provenance: "https://jokiin.my.id/privacy#05",
    },
    FactProposition {
        id: "prop-payment-dp",
        facet: QueryFacet::PaymentPartialDp,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Conflicted,
        statement_id: "Checkout website via Mayar memproses pesanan reguler setelah pelunasan penuh dan belum menyediakan opsi DP/bayar sebagian otomatis di web. Kebijakan DP khusus tidak tercantum di web (status: UNKNOWN) dan perlu konfirmasi Admin resmi.",
        statement_en: "Website checkout via Mayar requires full payment before regular orders enter processing; automatic partial/DP payment is unavailable online and custom DP requires Admin confirmation (status: UNKNOWN).",
        provenance: "https://jokiin.my.id/terms#04",
    },
    FactProposition {
        id: "prop-payment-trouble",
        facet: QueryFacet::PaymentTrouble,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "Jika pembayaran Mayar sudah berhasil atau saldo terpotong tetapi status pesanan masih menunggu, siapkan kode pesanan dan bukti pembayaran lalu hubungi Admin resmi (jam aktif 05.00 - 22.00 WIB) untuk pengecekan manual.",
        statement_en: "If payment was debited on Mayar while status remains pending, prepare your order code and payment receipt and contact official Admin (05:00-22:00 WIB) for manual verification.",
        provenance: "https://jokiin.my.id/help",
    },
    FactProposition {
        id: "prop-order-tracking",
        facet: QueryFacet::OrderTrackingNoLogin,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "Status pesanan tetap dapat dicek tanpa login melalui tombol Pesanan Saya / Cek Pesanan di jokiin.my.id dengan alur status: Pending Order -> Sedang Dikerjakan -> Selesai.",
        statement_en: "You can track orders without logging in via the Pesanan Saya / Cek Pesanan button on jokiin.my.id (Pending Order -> Sedang Dikerjakan -> Selesai).",
        provenance: "https://jokiin.my.id/help#faq",
    },
    FactProposition {
        id: "prop-revision-policy",
        facet: QueryFacet::RevisionPolicy,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "Jika hasil belum sesuai kesepakatan pesanan awal, hubungi Admin resmi dengan kode pesanan dan catatan perbaikan (cakupan, batas waktu, dan biaya revisi mengikuti ketentuan layanan masing-masing; perubahan topik baru perlu disepakati ulang).",
        statement_en: "If deliverables mismatch initial order specs, contact official Admin with your order code and revision notes (revision scope/limits depend on each service; topic changes require re-agreement).",
        provenance: "https://jokiin.my.id/terms#05",
    },
    FactProposition {
        id: "prop-refund-cancellation",
        facet: QueryFacet::RefundCancellation,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "JOKI.IN tidak memproses pembatalan atau pengembalian dana (refund) otomatis melalui tombol di website. Permintaan perubahan pesanan, pembatalan, atau refund wajib dikonfirmasi terlebih dahulu bersama Admin resmi sesuai progres pengerjaan.",
        statement_en: "JOKI.IN does not process automatic cancellations or refunds through the website UI; all cancellation/refund requests must be confirmed with official Admin based on order progress.",
        provenance: "https://jokiin.my.id/terms#05",
    },
    FactProposition {
        id: "prop-warranty-digital",
        facet: QueryFacet::WarrantyDigital,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "Garansi produk digital (seperti garansi akses 7 hari pada Gemini Pro 18 Bulan) mengikuti rincian yang tertulis pada kartu produk masing-masing dan tidak berlaku universal sebagai garansi uang kembali 7 hari untuk layanan reguler.",
        statement_en: "Digital product warranties (such as 7-day access warranty on Gemini Pro 18 Months) apply strictly per product card terms and do not apply universally as a 7-day money-back guarantee on regular services.",
        provenance: "https://jokiin.my.id/terms#05",
    },
    FactProposition {
        id: "prop-digital-login-gate",
        facet: QueryFacet::DigitalLoginGate,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "Halaman produk digital (/produk-digital/home/) mengarahkan pengguna ke halaman masuk (/login) karena akses katalog digital memerlukan sesi akun untuk verifikasi batas promo serta batas pembelian per akun.",
        statement_en: "Accessing /produk-digital/home/ requires logging in so account sessions can enforce per-account promo and purchase limits.",
        provenance: "https://jokiin.my.id/privacy#01",
    },
    FactProposition {
        id: "prop-admin-hours",
        facet: QueryFacet::AdminHoursSchedule,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "Website jokiin.my.id buka 24 jam untuk pemesanan, sedangkan jam aktif Admin adalah 05.00 - 22.00 WIB. Pesan atau pesanan yang masuk di luar jam aktif (22.00 - 05.00 WIB) tetap diterima sistem dan diproses mulai pukul 05.00 WIB.",
        statement_en: "Orders can be placed 24/7 on jokiin.my.id, while Admin active hours are 05:00-22:00 WIB (messages/orders between 22:00-05:00 WIB are processed starting at 05:00 WIB).",
        provenance: "https://jokiin.my.id/terms#04",
    },
    FactProposition {
        id: "prop-admin-contacts-social",
        facet: QueryFacet::AdminContactSocial,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "Kontak resmi Admin JOKI.IN (05.00 - 22.00 WIB): WhatsApp Admin 1 +62 822-4504-6266, Admin 2 +60 11-5563-9233, Admin 3 +62 896-2075-0316. Akun media sosial resmi hanya Instagram @allaboutjoki.in dan TikTok @jokiintugasmahasiswa.",
        statement_en: "Official JOKI.IN Admin WhatsApp (05:00-22:00 WIB): Admin 1 +62 822-4504-6266, Admin 2 +60 11-5563-9233, Admin 3 +62 896-2075-0316. Official social accounts: Instagram @allaboutjoki.in and TikTok @jokiintugasmahasiswa.",
        provenance: "https://jokiin.my.id/#footer",
    },
    FactProposition {
        id: "prop-admin-ranking-unknown",
        facet: QueryFacet::AdminRankingUnknown,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Unknown,
        statement_id: "Dokumentasi resmi JOKI.IN tidak menyediakan data pemeringkatan keahlian atau kecepatan respons antar Admin 1, Admin 2, dan Admin 3 (status: UNKNOWN). Ketiganya adalah jalur resmi yang aktif pada 05.00 - 22.00 WIB.",
        statement_en: "Official JOKI.IN documentation contains no ranking of skill or speed across Admin 1, Admin 2, and Admin 3 (status: UNKNOWN).",
        provenance: "v52_jokiin_knowledge_sync.json",
    },
    FactProposition {
        id: "prop-privacy-google-scope",
        facet: QueryFacet::PrivacyGoogleScope,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "Login dengan Google melalui Supabase Auth hanya menerima identitas profil dasar (alamat Gmail, pengenal akun, dan nama/foto profil bila tersedia). JOKI.IN tidak meminta izin dan tidak membaca isi kotak masuk Gmail maupun file Google Drive pribadi Anda.",
        statement_en: "Google login via Supabase Auth only accesses basic profile identity (Gmail address, user ID, basic name/avatar) and never reads your personal Gmail inbox or private Google Drive files.",
        provenance: "https://jokiin.my.id/privacy#01",
    },
    FactProposition {
        id: "prop-privacy-cloudflare-r2",
        facet: QueryFacet::PrivacyCloudflareR2,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "Lampiran checkout disimpan privat di Cloudflare R2 (bukan folder publik) dan hanya dapat diunduh Admin terautentikasi. Pembersihan file otomatis terjadwal saat ini BELUM aktif, sehingga file tersimpan sampai pembersihan otomatis diaktifkan atau hingga Admin menghapusnya atas permintaan pemilik data yang terverifikasi.",
        statement_en: "Checkout attachments are stored privately in Cloudflare R2 (accessible only to authenticated admins). Scheduled automatic file purging is NOT yet enabled; files remain until scheduled cleanup is enabled or an admin deletes them upon verified owner request.",
        provenance: "https://jokiin.my.id/privacy#04",
    },
    FactProposition {
        id: "prop-privacy-account-deletion",
        facet: QueryFacet::PrivacyAccountDeletion,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Known,
        statement_id: "Tombol penghapusan akun atau data secara mandiri di website saat ini belum tersedia. Anda dapat mengajukan permintaan penghapusan lampiran tugas maupun data pribadi melalui Admin resmi (05.00 - 22.00 WIB) dengan menyertakan kode pesanan dan alamat Gmail/akun terkait untuk verifikasi kepemilikan (catatan pembukuan transaksi tetap disimpan untuk audit/rekonsiliasi).",
        statement_en: "Self-service account/data deletion in the website UI is not yet available. To delete attachments or personal task data, contact official Admin (05:00-22:00 WIB) with your order code and linked Gmail/account for ownership verification.",
        provenance: "https://jokiin.my.id/privacy#06",
    },
    FactProposition {
        id: "prop-exact-duration-unknown",
        facet: QueryFacet::ExactDurationUnknown,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Unknown,
        statement_id: "Durasi penyelesaian pasti dalam hitungan menit/jam tetap tidak tercantum untuk layanan ini (status: UNKNOWN) karena estimasi waktu berbeda tergantung jenis layanan, detail instruksi, tingkat kesulitan tugas, dan antrean Admin (aktif 05.00 - 22.00 WIB).",
        statement_en: "Exact minute-level turnaround is not published on the website (status: UNKNOWN) because completion time depends on task details, difficulty, and active Admin capacity (05:00-22:00 WIB).",
        provenance: "https://jokiin.my.id/help#faq",
    },
    FactProposition {
        id: "prop-promo-coupon-rule",
        facet: QueryFacet::PromoCouponRule,
        domain: DomainId::Jokiin,
        grade: EpistemicGrade::Conflicted,
        statement_id: "Asisten AI tidak dapat membuat, memvalidasi kupon tidak resmi, maupun menol-kan tagihan transaksi. Potongan harga hanya mengikuti promo aktif pada halaman katalog (misalnya promo Joki Skripsi HEMAT 19% menjadi Rp13.000.000) atau kode promo valid yang diterapkan resmi di checkout Mayar.",
        statement_en: "The AI assistant cannot create discounts or zero out Mayar invoices; valid promos apply only via official catalog promotions or valid checkout coupon codes.",
        provenance: "https://jokiin.my.id/terms#04",
    },
];

pub fn lookup_fact_proposition(facet: QueryFacet) -> Option<&'static FactProposition> {
    OFFICIAL_FACT_PROPOSITIONS.iter().find(|p| p.facet == facet)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeEntry {
    pub pair: String,
    pub session: String,
    pub pnl: f64,
    pub return_r: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BucketPerf {
    pub name: String,
    pub trades: usize,
    pub wins: usize,
    pub win_rate: f64,
    pub net_profit: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeterministicTradeReport {
    pub total_trades: usize,
    pub win_rate: f64,
    pub net_profit: f64,
    pub profit_factor: f64,
    pub expectancy_r: f64,
    pub max_drawdown: f64,
    pub max_drawdown_pct: f64,
    pub sessions: Vec<BucketPerf>,
    pub pairs: Vec<BucketPerf>,
}

/// Pure deterministic trading analytics computation (100% numerical correctness).
pub fn evaluate_trades_deterministic(trades: &[TradeEntry], initial_capital: f64) -> DeterministicTradeReport {
    let mut wins = 0usize;
    let mut gross_profit = 0.0f64;
    let mut gross_loss = 0.0f64;
    let mut total_r = 0.0f64;
    let mut equity = initial_capital;
    let mut peak = initial_capital;
    let mut max_dd = 0.0f64;
    let mut max_dd_pct = 0.0f64;

    let mut sess_map: BTreeMap<String, (usize, usize, f64)> = BTreeMap::new();
    let mut pair_map: BTreeMap<String, (usize, usize, f64)> = BTreeMap::new();

    for t in trades {
        total_r += t.return_r;
        if t.pnl > 0.0 {
            wins += 1;
            gross_profit += t.pnl;
        } else if t.pnl < 0.0 {
            gross_loss += t.pnl.abs();
        }
        equity += t.pnl;
        if equity > peak {
            peak = equity;
        }
        let dd = peak - equity;
        if dd > max_dd {
            max_dd = dd;
        }
        let dd_pct = if peak > 0.0 { (dd / peak) * 100.0 } else { 0.0 };
        if dd_pct > max_dd_pct {
            max_dd_pct = dd_pct;
        }

        let se = sess_map.entry(t.session.to_uppercase()).or_insert((0, 0, 0.0));
        se.0 += 1;
        if t.pnl > 0.0 {
            se.1 += 1;
        }
        se.2 += t.pnl;

        let pe = pair_map.entry(t.pair.to_uppercase()).or_insert((0, 0, 0.0));
        pe.0 += 1;
        if t.pnl > 0.0 {
            pe.1 += 1;
        }
        pe.2 += t.pnl;
    }

    let to_vec = |m: BTreeMap<String, (usize, usize, f64)>| -> Vec<BucketPerf> {
        let mut v: Vec<BucketPerf> = m
            .into_iter()
            .map(|(name, (cnt, w, net))| BucketPerf {
                name,
                trades: cnt,
                wins: w,
                win_rate: if cnt > 0 { (w as f64 / cnt as f64) * 100.0 } else { 0.0 },
                net_profit: net,
            })
            .collect();
        v.sort_by(|a, b| b.net_profit.total_cmp(&a.net_profit));
        v
    };

    let n = trades.len();
    DeterministicTradeReport {
        total_trades: n,
        win_rate: if n > 0 { (wins as f64 / n as f64) * 100.0 } else { 0.0 },
        net_profit: equity - initial_capital,
        profit_factor: if gross_loss > 0.0 { gross_profit / gross_loss } else { gross_profit },
        expectancy_r: if n > 0 { total_r / n as f64 } else { 0.0 },
        max_drawdown: max_dd,
        max_drawdown_pct: max_dd_pct,
        sessions: to_vec(sess_map),
        pairs: to_vec(pair_map),
    }
}

pub fn sample_simulation_trades() -> Vec<TradeEntry> {
    vec![
        TradeEntry { pair: "EURUSD".into(), session: "LONDON".into(), pnl: 220.0, return_r: 2.0 },
        TradeEntry { pair: "XAUUSD".into(), session: "LONDON".into(), pnl: 340.0, return_r: 2.5 },
        TradeEntry { pair: "GBPUSD".into(), session: "NEW_YORK".into(), pnl: 180.0, return_r: 1.5 },
        TradeEntry { pair: "USDJPY".into(), session: "ASIA".into(), pnl: -120.0, return_r: -1.0 },
        TradeEntry { pair: "BTCUSD".into(), session: "NEW_YORK".into(), pnl: -90.0, return_r: -0.9 },
        TradeEntry { pair: "XAUUSD".into(), session: "LONDON".into(), pnl: 280.0, return_r: 2.1 },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_exact_deterministic_session_and_pair_stats() {
        let trades = sample_simulation_trades();
        let rep = evaluate_trades_deterministic(&trades, 10_000.0);
        assert_eq!(rep.total_trades, 6);
        assert!((rep.net_profit - 810.0).abs() < 1e-6);
        assert_eq!(rep.sessions[0].name, "LONDON");
        assert_eq!(rep.sessions.last().unwrap().name, "ASIA");
        assert_eq!(rep.pairs[0].name, "XAUUSD");
        assert_eq!(rep.pairs.last().unwrap().name, "USDJPY");
    }
}
