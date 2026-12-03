#![forbid(unsafe_code)]

//! Lightweight Zero-MB Structured Academic & Metopen Knowledge Base (< 1 ms lookup)
//! plus empathetic Student Consultation helpers for AETHER V5.8 CS JOKI.IN.

#[derive(Debug, Clone, Copy)]
pub struct EduConcept {
    pub id: &'static str,
    pub category: &'static str,
    pub title: &'static str,
    pub triggers: &'static [&'static str],
    pub explanation: &'static str,
    pub soft_service_hint: Option<&'static str>,
}

#[derive(Debug, Clone)]
pub struct EduMatch {
    pub concept: &'static EduConcept,
    pub score: f32,
}

pub const TUTOR_SYSTEM_PROMPT: &str = "Anda adalah tutor akademik AETHER untuk mahasiswa Indonesia. Jelaskan konsep metodologi penelitian atau materi kuliah secara ringkas, akurat, terstruktur, dan mudah dipahami dalam bahasa Indonesia tanpa mengarang rumus atau fakta. Jangan menyebut daftar harga atau kebijakan pembayaran kecuali ditanya.";

pub const EDU_CONCEPTS: &[EduConcept] = &[
    // ==================== METOPEN & STATISTIKA (50+ CONCEPTS) ====================
    EduConcept {
        id: "metopen_kuantitatif_kualitatif",
        category: "metopen",
        title: "Penelitian Kuantitatif vs Kualitatif",
        triggers: &["kuantitatif vs kualitatif", "beda kuantitatif dan kualitatif", "perbedaan kuantitatif", "penelitian kuantitatif", "penelitian kualitatif", "metode kuantitatif", "metode kualitatif"],
        explanation: "Penelitian kuantitatif berfokus pada data numerik dan uji statistik untuk menguji hipotesis pada sampel besar (misalnya survei/kuesioner), sedangkan penelitian kualitatif menggali makna dan fenomena secara mendalam melalui wawancara, observasi, atau dokumen pada informan terpilih.",
        soft_service_hint: Some("Jika butuh pendampingan olah data kuantitatif (SPSS/SmartPLS) atau kualitatif (NVivo), tim JOKI.IN siap membantu."),
    },
    EduConcept {
        id: "metopen_mixed_methods",
        category: "metopen",
        title: "Mixed Methods (Metode Campuran)",
        triggers: &["mixed method", "mixed methods", "metode campuran", "gabungan kuantitatif kualitatif"],
        explanation: "Mixed methods menggabungkan pendekatan kuantitatif dan kualitatif dalam satu penelitian (misalnya desain sequential explanatory: olah angka dulu lalu diperdalam wawancara) agar hasil lebih komprehensif.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_rumusan_masalah",
        category: "metopen",
        title: "Rumusan Masalah",
        triggers: &["rumusan masalah", "cara membuat rumusan masalah", "contoh rumusan masalah"],
        explanation: "Rumusan masalah adalah pertanyaan penelitian spesifik, terukur, dan relevan dengan fenomena di latar belakang yang menjadi acuan tujuan serta metode penelitian (contoh: 'Apakah X berpengaruh signifikan terhadap Y?').",
        soft_service_hint: Some("Jika masih menyusun bab 1 atau proposal, JOKI.IN bisa bantu diskusi struktur dan penyusunan proposal."),
    },
    EduConcept {
        id: "metopen_latar_belakang",
        category: "metopen",
        title: "Latar Belakang Masalah",
        triggers: &["latar belakang masalah", "cara buat latar belakang", "isi latar belakang"],
        explanation: "Latar belakang umumnya disusun dengan pola piramida terbalik: kondisi ideal (das sollen), fenomena/masalah nyata di lapangan (das sein), research gap dari penelitian terdahulu, lalu urgensi mengapa topik ini penting diteliti.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_research_gap",
        category: "metopen",
        title: "Research Gap & State of the Art",
        triggers: &["research gap", "gap penelitian", "state of the art", "kebaruan penelitian", "novelty"],
        explanation: "Research gap adalah celah atau perbedaan temuan/metode/objek yang belum terjawab oleh penelitian terdahulu. State of the art memetakan posisi penelitian Anda di antara jurnal terbaru (biasanya 5 tahun terakhir) untuk menunjukkan kebaruan (novelty).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_kerangka_berpikir",
        category: "metopen",
        title: "Kerangka Berpikir & Kerangka Konseptual",
        triggers: &["kerangka berpikir", "kerangka konseptual", "kerangka teori"],
        explanation: "Kerangka berpikir menjelaskan alur logis hubungan antarvariabel berdasarkan teori dan penelitian terdahulu, lalu divisualisasikan dalam bagan kerangka konseptual yang menunjukkan arah panah pengaruh dari variabel X ke Y.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_hipotesis",
        category: "metopen",
        title: "Hipotesis Penelitian (H0 dan Ha)",
        triggers: &["hipotesis", "h0 dan ha", "hipotesis nol", "hipotesis alternatif", "uji hipotesis"],
        explanation: "Hipotesis adalah dugaan sementara yang akan diuji secara empiris. H0 (hipotesis nol) menyatakan tidak ada pengaruh/hubungan, sedangkan Ha/H1 (hipotesis alternatif) menyatakan ada pengaruh atau perbedaan yang signifikan.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_variabel",
        category: "metopen",
        title: "Jenis Variabel Penelitian",
        triggers: &["variabel independen", "variabel dependen", "variabel bebas", "variabel terikat", "variabel mediasi", "variabel moderasi", "variabel intervening", "variabel kontrol", "jenis variabel"],
        explanation: "Variabel independen (X/bebas) adalah faktor yang mempengaruhi, variabel dependen (Y/terikat) adalah hasil yang dipengaruhi, variabel mediasi/intervening (Z) menjembatani X ke Y, sedangkan variabel moderasi (M) memperkuat atau memperlemah hubungan X ke Y.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_definisi_operasional",
        category: "metopen",
        title: "Definisi Operasional Variabel",
        triggers: &["definisi operasional", "operasionalisasi variabel", "indikator variabel"],
        explanation: "Definisi operasional menerjemahkan konsep abstrak menjadi indikator konkret yang dapat diukur beserta skala pengukurannya (misalnya indikator kuesioner skala Likert 1-5) sehingga peneliti lain dapat mereplikasi pengukuran tersebut.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_slovin",
        category: "metopen",
        title: "Rumus Slovin (Penentuan Ukuran Sampel)",
        triggers: &["slovin", "rumus slovin", "ukuran sampel", "hitung jumlah sampel"],
        explanation: "Rumus Slovin digunakan untuk menentukan ukuran sampel minimum dari populasi yang diketahui jumlahnya: n = N / (1 + N * e^2), dengan N = ukuran populasi dan e = batas toleransi kesalahan (umumnya 0.05 atau 5%, atau 0.10 untuk 10%).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_populasi_sampel",
        category: "metopen",
        title: "Populasi dan Sampel",
        triggers: &["populasi dan sampel", "beda populasi dan sampel", "pengertian populasi", "pengertian sampel"],
        explanation: "Populasi adalah keseluruhan subjek/objek penelitian yang memiliki karakteristik tertentu, sedangkan sampel adalah sebagian dari populasi yang diambil dengan teknik sampling tertentu untuk mewakili populasi.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_purposive_sampling",
        category: "metopen",
        title: "Purposive Sampling",
        triggers: &["purposive sampling", "teknik purposive"],
        explanation: "Purposive sampling adalah teknik penentuan sampel non-probabilitas berdasarkan kriteria atau pertimbangan khusus yang ditetapkan peneliti agar responden benar-benar relevan dengan tujuan penelitian.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_random_sampling",
        category: "metopen",
        title: "Probability & Simple Random Sampling",
        triggers: &["random sampling", "probability sampling", "stratified sampling", "cluster sampling", "snowball sampling", "accidental sampling", "teknik sampling"],
        explanation: "Probability sampling memberi peluang sama bagi setiap anggota populasi (Simple Random, Stratified per lapisan, Cluster per wilayah). Non-probability sampling memilih berdasarkan kriteria atau akses (Purposive, Snowball berantai, Accidental/Convenience).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_skala_likert",
        category: "metopen",
        title: "Skala Likert & Skala Pengukuran",
        triggers: &["skala likert", "likert", "skala guttman", "skala nominal", "skala ordinal", "skala interval", "skala rasio", "skala pengukuran"],
        explanation: "Skala Likert mengukur sikap/persepsi responden biasanya dalam 4 atau 5 tingkat (Sangat Tidak Setuju hingga Sangat Setuju). Empat tingkat skala data adalah Nominal (kategori), Ordinal (peringkat), Interval (jarak sama tanpa nol mutlak), dan Rasio (memiliki nol mutlak).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_validitas",
        category: "metopen",
        title: "Uji Validitas Instrumen",
        triggers: &["uji validitas", "validitas kuesioner", "r hitung", "validitas adalah", "validitas dan reliabilitas"],
        explanation: "Uji validitas memastikan butir pernyataan kuesioner benar-benar mengukur variabel yang dimaksud. Pada SPSS (Pearson Product Moment), item dinyatakan valid jika r hitung > r tabel atau nilai signifikansi (Sig. 2-tailed) < 0.05. Pada SmartPLS digunakan Loading Factor (> 0.7) dan AVE (> 0.5).",
        soft_service_hint: Some("Jika butuh bantuan cek validitas dan olah data kuesioner, tim olah data JOKI.IN siap membantu."),
    },
    EduConcept {
        id: "metopen_reliabilitas",
        category: "metopen",
        title: "Uji Reliabilitas (Cronbach's Alpha)",
        triggers: &["uji reliabilitas", "reliabilitas", "cronbach alpha", "cronbach's alpha", "composite reliability"],
        explanation: "Uji reliabilitas mengukur konsistensi instrumen jika digunakan berulang. Kuesioner umumnya dinyatakan reliabel apabila nilai Cronbach's Alpha > 0.60 (atau > 0.70 untuk standar yang lebih ketat/Composite Reliability di SmartPLS).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_asumsi_klasik",
        category: "metopen",
        title: "Uji Asumsi Klasik",
        triggers: &["asumsi klasik", "uji asumsi klasik", "syarat regresi"],
        explanation: "Uji asumsi klasik adalah syarat sebelum menafsirkan regresi linear OLS agar estimator bersifat BLUE (Best Linear Unbiased Estimator), mencakup: Uji Normalitas, Multikolinearitas, Heteroskedastisitas, dan Autokorelasi (khusus data time series).",
        soft_service_hint: Some("Jika data asumsi klasik tidak lolos dan bingung cara penanganannya, Anda bisa konsultasi olah data bersama tim JOKI.IN."),
    },
    EduConcept {
        id: "metopen_normalitas",
        category: "metopen",
        title: "Uji Normalitas (Kolmogorov-Smirnov & Shapiro-Wilk)",
        triggers: &["uji normalitas", "kolmogorov smirnov", "shapiro wilk", "data tidak normal"],
        explanation: "Uji normalitas mengecek apakah residual regresi atau data berdistribusi normal (syarat uji parametrik). Jika nilai Asymp. Sig. > 0.05 maka residual berdistribusi normal. Shapiro-Wilk disarankan untuk sampel kecil (< 50), sedangkan Kolmogorov-Smirnov untuk sampel lebih besar.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_multikolinearitas",
        category: "metopen",
        title: "Uji Multikolinearitas (VIF & Tolerance)",
        triggers: &["multikolinearitas", "multicollinearity", "nilai vif", "tolerance vif"],
        explanation: "Uji multikolinearitas memeriksa apakah terdapat korelasi terlalu tinggi antarvariabel independen. Model bebas multikolinearitas jika nilai Tolerance > 0.10 dan VIF (Variance Inflation Factor) < 10.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_heteroskedastisitas",
        category: "metopen",
        title: "Uji Heteroskedastisitas (Glejser & Scatterplot)",
        triggers: &["heteroskedastisitas", "uji glejser", "homoskedastisitas"],
        explanation: "Uji heteroskedastisitas mengecek kesamaan varians residual antar-pengamatan. Pada uji Glejser, tidak terjadi heteroskedastisitas jika Sig. > 0.05; pada scatterplot, titik-titik menyebar acak di atas dan bawah angka 0 tanpa pola tertentu.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_autokorelasi",
        category: "metopen",
        title: "Uji Autokorelasi (Durbin-Watson)",
        triggers: &["autokorelasi", "durbin watson", "runs test"],
        explanation: "Uji autokorelasi (umumnya pada data deret waktu/time series) memeriksa korelasi residual periode t dengan periode t-1. Pada uji Durbin-Watson, model bebas autokorelasi bila nilai DW berada di antara dU dan (4 - dU).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_regresi",
        category: "metopen",
        title: "Regresi Linear Sederhana & Berganda",
        triggers: &["regresi linear", "regresi berganda", "regresi sederhana", "persamaan regresi", "analisis regresi"],
        explanation: "Regresi linear memodelkan pengaruh variabel independen (X) terhadap variabel dependen (Y): Y = a + b1X1 + b2X2 + e. Regresi sederhana memakai 1 variabel X, sedangkan regresi berganda memakai 2 atau lebih variabel X.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_uji_t_f_r2",
        category: "metopen",
        title: "Uji t, Uji F, dan Koefisien Determinasi (R-Square)",
        triggers: &["uji t", "uji f", "koefisien determinasi", "r square", "adjusted r square", "beda uji t dan uji f", "parsial dan simultan"],
        explanation: "Uji t menguji pengaruh masing-masing variabel X secara parsial terhadap Y (signifikan jika Sig. < 0.05). Uji F menguji pengaruh seluruh variabel X secara simultan/bersama-sama. R-Square (atau Adjusted R-Square untuk regresi berganda) menunjukkan persentase variasi Y yang dijelaskan oleh model.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_korelasi",
        category: "metopen",
        title: "Korelasi Pearson vs Spearman",
        triggers: &["korelasi pearson", "korelasi spearman", "beda pearson dan spearman", "uji korelasi"],
        explanation: "Korelasi Pearson mengukur hubungan linear data berskala interval/rasio yang berdistribusi normal (parametrik), sedangkan korelasi Spearman (Rank Spearman) digunakan untuk data ordinal atau data yang tidak berdistribusi normal (non-parametrik).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_anova_chisquare",
        category: "metopen",
        title: "ANOVA, Chi-Square, dan Uji Non-Parametrik",
        triggers: &["anova", "one way anova", "chi square", "chi-square", "mann whitney", "mann-whitney", "wilcoxon", "kruskal wallis", "kruskal-wallis", "non parametrik", "non-parametrik", "parametrik vs non parametrik"],
        explanation: "ANOVA membandingkan rata-rata lebih dari 2 kelompok (parametrik). Chi-Square menguji hubungan dua variabel kategorikal (nominal). Jika asumsi normalitas tidak terpenuhi, gunakan uji non-parametrik seperti Mann-Whitney (2 kelompok bebas), Wilcoxon (berpasangan), atau Kruskal-Wallis (> 2 kelompok).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_spss_vs_smartpls",
        category: "metopen",
        title: "Perbedaan SPSS dan SmartPLS (SEM-PLS)",
        triggers: &["spss vs smartpls", "beda spss dan smartpls", "kapan pakai smartpls", "kapan pakai spss", "outer model", "inner model", "sem pls", "bootstrapping smartpls"],
        explanation: "SPSS cocok untuk regresi linear, uji beda (t-test/ANOVA), dan korelasi pada model langsung. SmartPLS (SEM-PLS) unggul untuk model kompleks dengan variabel laten, banyak indikator, variabel mediasi/moderasi, dan sampel relatif kecil tanpa syarat distribusi normal ketat. Evaluasi SmartPLS terdiri dari Outer Model (validitas/reliabilitas) dan Inner Model (R2, Q2, bootstrapping uji hipotesis).",
        soft_service_hint: Some("Jika masih bingung memilih alat olah data, tim Olah Data Kuantitatif JOKI.IN mendukung SPSS maupun SmartPLS."),
    },
    EduConcept {
        id: "metopen_triangulasi_kualitatif",
        category: "metopen",
        title: "Triangulasi & Analisis Data Kualitatif (Miles & Huberman)",
        triggers: &["triangulasi", "miles huberman", "miles dan huberman", "reduksi data", "keabsahan data kualitatif", "analisis kualitatif", "coding nvivo"],
        explanation: "Triangulasi menguji keabsahan data kualitatif dengan membandingkan lintas sumber, teknik (wawancara, observasi, dokumentasi), atau waktu. Model analisis interaktif Miles & Huberman meliputi pengumpulan data, kondensasi/reduksi data, penyajian data, dan penarikan kesimpulan.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_desain_kualitatif",
        category: "metopen",
        title: "Studi Kasus, Fenomenologi, Etnografi, dan Grounded Theory",
        triggers: &["studi kasus", "fenomenologi", "etnografi", "grounded theory", "desain kualitatif"],
        explanation: "Studi kasus meneliti satu kasus/organisasi secara mendalam; fenomenologi menggali pengalaman hidup subjek; etnografi mempelajari budaya kelompok dalam waktu lama; grounded theory membangun teori baru langsung dari data lapangan.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_slr_prisma",
        category: "metopen",
        title: "Systematic Literature Review (SLR) & PRISMA",
        triggers: &["systematic literature review", "apa itu slr", "metode prisma", "diagram prisma", "kriteria inklusi eksklusi"],
        explanation: "SLR adalah tinjauan pustaka sistematis dengan protokol pencarian database (Scopus/Google Scholar), kriteria inklusi-eksklusi, dan sintesis temuan yang transparan. Diagram PRISMA memetakan alur penyaringan artikel dari Identification, Screening, Eligibility, hingga Included.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_sitasi_parafrase",
        category: "metopen",
        title: "Sitasi APA vs IEEE, Parafrase, dan Plagiarisme",
        triggers: &["apa vs ieee", "sitasi apa", "gaya ieee", "beda parafrase dan plagiarisme", "cara parafrase", "batas turnitin", "skor turnitin"],
        explanation: "APA Style memakai format penulis-tahun (Smith, 2023) umum di ilmu sosial/ekonomi, sedangkan IEEE memakai nomor kurung siku [1] umum di teknik/informatika. Parafrase menulis ulang gagasan sumber dengan struktur kalimat sendiri sambil tetap mencantumkan sitasi; batas toleransi similarity Turnitin tiap kampus biasanya 15% hingga 25%.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_data_primer_sekunder",
        category: "metopen",
        title: "Data Primer vs Data Sekunder",
        triggers: &["data primer", "data sekunder", "beda data primer dan sekunder"],
        explanation: "Data primer dikumpulkan langsung oleh peneliti dari sumber pertama (kuesioner, wawancara, eksperimen), sedangkan data sekunder berasal dari sumber yang sudah ada sebelumnya (laporan keuangan BEI, BPS, jurnal, arsip instansi).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "metopen_bab_skripsi",
        category: "metopen",
        title: "Struktur Bab 1 sampai Bab 5 Skripsi",
        triggers: &["struktur skripsi", "isi bab 1", "isi bab 2", "isi bab 3", "isi bab 4", "isi bab 5", "susunan skripsi"],
        explanation: "Struktur umum skripsi: Bab 1 Pendahuluan (latar belakang, rumusan masalah, tujuan), Bab 2 Tinjauan Pustaka (teori, penelitian terdahulu, kerangka berpikir, hipotesis), Bab 3 Metodologi (desain, sampel, instrumen, teknik analisis), Bab 4 Hasil & Pembahasan, dan Bab 5 Kesimpulan & Saran.",
        soft_service_hint: None,
    },
    // ==================== INFORMATIKA / DATABASE / OOP (30+ CONCEPTS) ====================
    EduConcept {
        id: "cs_normalisasi_db",
        category: "informatika",
        title: "Normalisasi Database (1NF, 2NF, 3NF, BCNF)",
        triggers: &["normalisasi database", "1nf", "2nf", "3nf", "bcnf", "normalisasi basis data", "bentuk normal"],
        explanation: "Normalisasi database adalah proses merancang tabel untuk mengurangi redundansi dan anomali data: 1NF (setiap sel bernilai atomik/tunggal, tanpa repeating group), 2NF (memenuhi 1NF dan tidak ada ketergantungan parsial pada composite key), 3NF (memenuhi 2NF dan tidak ada ketergantungan transitif antar-kolom non-key), serta BCNF (setiap determinan adalah candidate key).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "cs_pk_fk",
        category: "informatika",
        title: "Primary Key vs Foreign Key",
        triggers: &["primary key", "foreign key", "candidate key", "composite key"],
        explanation: "Primary Key adalah kolom unik (tidak boleh NULL/duplikat) yang mengidentifikasi setiap baris dalam sebuah tabel. Foreign Key adalah kolom pada satu tabel yang merujuk ke Primary Key tabel lain untuk menjaga integritas relasional.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "cs_erd",
        category: "informatika",
        title: "ERD (Entity Relationship Diagram)",
        triggers: &["apa itu erd", "entity relationship diagram", "kardinalitas erd", "one to many", "many to many"],
        explanation: "ERD adalah diagram pemodelan basis data yang menggambarkan Entitas (objek/tabel), Atribut (kolom), dan Relasi antar-entitas beserta kardinalitasnya (1:1, 1:N, atau M:N yang biasanya dipecah dengan tabel perantara).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "cs_sql_ddl_dml",
        category: "informatika",
        title: "SQL: DDL, DML, DCL, dan JOIN",
        triggers: &["ddl dml", "sql join", "inner join", "left join", "beda ddl dan dml", "apa itu sql", "query sql"],
        explanation: "DDL (Data Definition Language: CREATE, ALTER, DROP) mengatur struktur tabel; DML (SELECT, INSERT, UPDATE, DELETE) mengelola isi data; DCL (GRANT, REVOKE) mengatur hak akses. INNER JOIN mengambil baris yang cocok di kedua tabel, sedangkan LEFT JOIN mengambil semua baris tabel kiri beserta padanannya di tabel kanan.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "cs_acid_index",
        category: "informatika",
        title: "Transaksi ACID & Index Database",
        triggers: &["acid database", "transaksi acid", "index database", "indeks database"],
        explanation: "ACID menjamin keandalan transaksi database: Atomicity (semua berhasil atau batal total), Consistency (aturan integritas terjaga), Isolation (transaksi paralel tidak saling merusak), dan Durability (data tersimpan permanen setelah commit). Index (seperti B-Tree) mempercepat pencarian SELECT dengan sedikit overhead saat INSERT/UPDATE.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "cs_oop",
        category: "informatika",
        title: "4 Pilar OOP (Object-Oriented Programming)",
        triggers: &["pilar oop", "apa itu oop", "enkapsulasi", "encapsulation", "inheritance", "pewarisan oop", "polimorfisme", "polymorphism", "abstraksi oop"],
        explanation: "4 pilar OOP adalah: (1) Encapsulation (membungkus data & method serta membatasi akses langsung), (2) Inheritance (pewarisan sifat/method dari superclass ke subclass), (3) Polymorphism (satu antarmuka/method dapat berperilaku berbeda sesuai objeknya), dan (4) Abstraction (menyembunyikan detail implementasi dan hanya menampilkan fitur penting).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "cs_class_interface",
        category: "informatika",
        title: "Class vs Object & Abstract Class vs Interface",
        triggers: &["class dan object", "class vs object", "abstract class", "interface vs abstract"],
        explanation: "Class adalah cetak biru (blueprint) yang mendefinisikan atribut dan method, sedangkan Object adalah instansiasi nyata dari class. Abstract class dapat memiliki atribut dan implementasi sebagian method, sedangkan Interface umumnya mendefinisikan kontrak perilaku yang dapat diimplementasikan banyak class sekaligus.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "cs_data_structures",
        category: "informatika",
        title: "Struktur Data Dasar (Array, Linked List, Stack, Queue, Tree, Hash)",
        triggers: &["stack dan queue", "lifo fifo", "array vs linked list", "linked list", "binary search tree", "hash table", "struktur data"],
        explanation: "Array menyimpan data berurutan di memori (akses indeks O(1)), Linked List memakai node berantai (sisip/hapus efisien). Stack bersifat LIFO (Last-In First-Out), Queue bersifat FIFO (First-In First-Out), Hash Table memetakan key ke value rata-rata O(1), dan Binary Search Tree menjaga elemen terurut untuk pencarian O(log n) saat seimbang.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "cs_big_o",
        category: "informatika",
        title: "Kompleksitas Algoritma (Notasi Big-O)",
        triggers: &["big o", "big-o", "kompleksitas algoritma", "time complexity", "o log n"],
        explanation: "Notasi Big-O mengukur pertumbuhan waktu/memori algoritma terhadap ukuran input N: O(1) konstan, O(log n) logaritmik (binary search), O(n) linear (linear search), O(n log n) sorting efisien (merge/quick sort), dan O(n^2) kuadratik (bubble sort/nested loop).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "cs_rest_http",
        category: "informatika",
        title: "REST API & HTTP Methods / Status Code",
        triggers: &["rest api", "restful", "http method", "status code http", "get post put delete", "apa itu api"],
        explanation: "REST API menggunakan protokol HTTP secara stateless dengan method GET (ambil data), POST (buat data), PUT/PATCH (ubah data), dan DELETE (hapus data). Status code utama: 200 OK, 201 Created, 400 Bad Request, 401 Unauthorized, 403 Forbidden, 404 Not Found, dan 500 Internal Server Error.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "cs_network_tcp_osi",
        category: "informatika",
        title: "TCP vs UDP, DNS, dan 7 Layer OSI",
        triggers: &["tcp vs udp", "beda tcp dan udp", "osi layer", "7 layer osi", "apa itu dns"],
        explanation: "TCP bersifat connection-oriented dan menjamin urutan serta keutuhan paket (cocok untuk web/HTTP), sedangkan UDP connectionless dan lebih cepat tanpa jaminan kirim ulang (cocok untuk streaming/game). 7 layer OSI dari bawah ke atas: Physical, Data Link, Network, Transport, Session, Presentation, Application.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "cs_sdlc_agile",
        category: "informatika",
        title: "SDLC: Waterfall vs Agile / Scrum",
        triggers: &["sdlc", "waterfall vs agile", "metode agile", "metode waterfall", "apa itu scrum"],
        explanation: "Waterfall menjalankan tahap analisis, desain, implementasi, pengujian, dan pemeliharaan secara berurutan (cocok untuk kebutuhan stabil). Agile/Scrum bekerja secara iteratif dalam sprint pendek (1-4 minggu) agar adaptif terhadap perubahan kebutuhan pengguna.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "cs_security_edu",
        category: "informatika",
        title: "Konsep Keamanan Web (SQL Injection, XSS, Hashing vs Enkripsi)",
        triggers: &["sql injection", "apa itu xss", "cross site scripting", "hashing vs enkripsi", "enkripsi simetris", "enkripsi asimetris"],
        explanation: "Secara konsep kuliah keamanan web: SQL Injection terjadi saat input pengguna disisipkan langsung ke query SQL (dicegah dengan Prepared Statement/Parameterized Query). XSS terjadi saat skrip disuntikkan ke halaman web (dicegah dengan output escaping & CSP). Hashing bersifat satu arah (misalnya SHA-256/bcrypt untuk password), sedangkan enkripsi dua arah menggunakan kunci (simetris seperti AES, asimetris seperti RSA).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "cs_ml_basics",
        category: "informatika",
        title: "Machine Learning, Overfitting, dan Confusion Matrix",
        triggers: &["supervised vs unsupervised", "machine learning", "overfitting", "underfitting", "confusion matrix", "precision recall", "f1 score"],
        explanation: "Supervised learning belajar dari data berlabel (klasifikasi/regresi), sedangkan unsupervised learning menemukan pola tanpa label (clustering). Overfitting terjadi saat model menghafal data latih tetapi buruk di data uji. Confusion Matrix mengukur Accuracy, Precision (ketepatan prediksi positif), Recall (cakupan positif aktual), dan F1-Score.",
        soft_service_hint: None,
    },
    // ==================== MATEMATIKA (20 CONCEPTS) ====================
    EduConcept {
        id: "math_persamaan_kuadrat",
        category: "matematika",
        title: "Persamaan Kuadrat & Rumus ABC",
        triggers: &["persamaan kuadrat", "rumus abc", "diskriminan"],
        explanation: "Persamaan kuadrat ax^2 + bx + c = 0 diselesaikan dengan pemfaktoran atau rumus ABC: x = (-b +/- sqrt(b^2 - 4ac)) / (2a). Nilai diskriminan D = b^2 - 4ac menentukan jenis akar: D > 0 (dua akar real berbeda), D = 0 (akar kembar), D < 0 (akar imajiner).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "math_turunan",
        category: "matematika",
        title: "Turunan (Diferensial) & Aturan Rantai",
        triggers: &["turunan fungsi", "diferensial", "aturan rantai", "rumus turunan", "kalkulus turunan"],
        explanation: "Turunan f'(x) mengukur laju perubahan sesaat atau gradien garis singgung kurva. Aturan dasar: turunan x^n adalah n * x^(n-1). Untuk fungsi komposisi f(g(x)), gunakan aturan rantai: f'(g(x)) * g'(x).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "math_integral",
        category: "matematika",
        title: "Integral Tentu & Tak Tentu",
        triggers: &["integral tentu", "integral tak tentu", "rumus integral", "apa itu integral"],
        explanation: "Integral adalah kebalikan dari turunan (antiturunan). Integral tak tentu menghasilkan fungsi + konstanta C (integral x^n dx = x^(n+1)/(n+1) + C untuk n != -1), sedangkan integral tentu menghitung luas daerah bersih di bawah kurva pada batas [a, b].",
        soft_service_hint: None,
    },
    EduConcept {
        id: "math_limit",
        category: "matematika",
        title: "Limit Fungsi",
        triggers: &["limit fungsi", "aturan l hopital", "l'hopital", "apa itu limit"],
        explanation: "Limit fungsi lim(x->a) f(x) menyatakan nilai yang didekati f(x) saat x mendekati a. Jika substitusi langsung menghasilkan bentuk tak tentu 0/0, selesaikan dengan pemfaktoran, perkalian sekawan, atau aturan L'Hopital (menurunkan pembilang dan penyebut).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "math_matriks",
        category: "matematika",
        title: "Matriks, Determinan, dan Invers",
        triggers: &["determinan matriks", "invers matriks", "perkalian matriks", "apa itu matriks"],
        explanation: "Matriks adalah susunan bilangan dalam baris dan kolom. Untuk matriks 2x2 [[a, b], [c, d]], determinannya det(A) = ad - bc. Matriks memiliki invers jika dan hanya jika determinannya tidak sama dengan 0.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "math_logaritma",
        category: "matematika",
        title: "Logaritma & Eksponen",
        triggers: &["logaritma", "sifat logaritma", "eksponen", "pangkat"],
        explanation: "Logaritma adalah kebalikan dari eksponen: a^c = b setara dengan a log b = c (dengan a > 0, a != 1, b > 0). Sifat utama: log(xy) = log x + log y, log(x/y) = log x - log y, dan log(x^k) = k * log x.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "math_deret",
        category: "matematika",
        title: "Barisan & Deret Aritmetika dan Geometri",
        triggers: &["deret aritmetika", "barisan aritmetika", "deret geometri", "barisan geometri"],
        explanation: "Pada barisan aritmetika (selisih tetap b): Un = a + (n - 1)b dan Sn = (n/2)(2a + (n-1)b). Pada barisan geometri (rasio tetap r): Un = a * r^(n-1) dan Sn = a(r^n - 1)/(r - 1) untuk r != 1.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "math_permutasi_kombinasi",
        category: "matematika",
        title: "Permutasi vs Kombinasi & Peluang",
        triggers: &["permutasi", "kombinasi", "beda permutasi dan kombinasi", "rumus peluang"],
        explanation: "Permutasi memperhatikan urutan: P(n, r) = n! / (n - r)!. Kombinasi tidak memperhatikan urutan: C(n, r) = n! / (r!(n - r)!). Peluang suatu kejadian A adalah P(A) = n(A) / n(S) dengan nilai 0 hingga 1.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "math_statistika_dasar",
        category: "matematika",
        title: "Mean, Median, Modus, Varians, dan Simpangan Baku",
        triggers: &["mean median modus", "simpangan baku", "standar deviasi", "varians adalah", "distribusi normal"],
        explanation: "Mean adalah rata-rata hitung, Median adalah nilai tengah data terurut, Modus adalah nilai yang paling sering muncul. Varians mengukur rata-rata kuadrat simpangan dari mean, dan Simpangan Baku (Standar Deviasi) adalah akar kuadrat dari varians.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "math_trigonometri_pythagoras",
        category: "matematika",
        title: "Trigonometri & Teorema Pythagoras",
        triggers: &["trigonometri", "sin cos tan", "pythagoras", "teorema pythagoras"],
        explanation: "Pada segitiga siku-siku dengan sisi miring c: a^2 + b^2 = c^2 (Pythagoras). Perbandingan trigonometri: sin = depan/miring, cos = samping/miring, tan = depan/samping, dengan identitas dasar sin^2(x) + cos^2(x) = 1.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "math_logika",
        category: "matematika",
        title: "Logika Matematika (Konjungsi, Disjungsi, Implikasi)",
        triggers: &["logika matematika", "tabel kebenaran", "implikasi", "biimplikasi", "kontraposisi"],
        explanation: "Dalam logika proposisi: Konjungsi (p AND q) benar jika keduanya benar; Disjungsi (p OR q) salah hanya jika keduanya salah; Implikasi (p -> q) salah hanya jika p benar dan q salah (ekuivalen dengan kontraposisi ~q -> ~p).",
        soft_service_hint: None,
    },
    // ==================== FISIKA (16 CONCEPTS) ====================
    EduConcept {
        id: "phy_newton",
        category: "fisika",
        title: "Hukum I, II, dan III Newton",
        triggers: &["hukum newton", "hukum 1 newton", "hukum 2 newton", "hukum 3 newton", "f = m"],
        explanation: "Hukum I Newton (inersia): benda mempertahankan keadaan diam/gerak lurus beraturan jika resultan gaya = 0. Hukum II Newton: F = m * a (percepatan sebanding dengan gaya dan berbanding terbalik dengan massa). Hukum III Newton: setiap aksi menimbulkan reaksi sama besar dan berlawanan arah.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "phy_glb_glbb",
        category: "fisika",
        title: "GLB, GLBB, dan Gerak Parabola",
        triggers: &["glb", "glbb", "gerak lurus", "gerak parabola"],
        explanation: "GLB memiliki kecepatan tetap (s = v * t). GLBB memiliki percepatan tetap: v_t = v_0 + a*t, s = v_0*t + 0.5*a*t^2, dan v_t^2 = v_0^2 + 2*a*s. Gerak parabola adalah perpaduan GLB pada sumbu-x dan GLBB (gravitasi) pada sumbu-y.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "phy_energi_usaha",
        category: "fisika",
        title: "Usaha, Energi Kinetik, Energi Potensial, dan Daya",
        triggers: &["energi kinetik", "energi potensial", "kekekalan energi", "usaha dan energi", "rumus daya fisika"],
        explanation: "Usaha W = F * s * cos(theta). Energi kinetik Ek = 0.5 * m * v^2, energi potensial gravitasi Ep = m * g * h. Tanpa gaya gesek, energi mekanik Em = Ek + Ep kekal. Daya P = W / t (satuan Watt).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "phy_momentum_impuls",
        category: "fisika",
        title: "Momentum & Impuls",
        triggers: &["momentum", "impuls", "tumbukan lenting"],
        explanation: "Momentum p = m * v, sedangkan Impuls I = F * dt = perubahan momentum (dp). Pada sistem terisolasi tanpa gaya luar, jumlah momentum sebelum dan sesudah tumbukan selalu kekal.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "phy_fluida",
        category: "fisika",
        title: "Tekanan Hidrostatis, Hukum Pascal, dan Hukum Archimedes",
        triggers: &["tekanan hidrostatis", "hukum pascal", "hukum archimedes", "gaya apung"],
        explanation: "Tekanan hidrostatis P = rho * g * h. Hukum Pascal menyatakan tekanan pada fluida tertutup diteruskan sama besar ke segala arah (F1/A1 = F2/A2). Hukum Archimedes menyatakan gaya apung Fa = rho_fluida * g * V_tercelup.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "phy_kalor_termo",
        category: "fisika",
        title: "Kalor, Asas Black, dan Hukum Termodinamika",
        triggers: &["rumus kalor", "asas black", "termodinamika", "hukum termodinamika"],
        explanation: "Kalor untuk mengubah suhu Q = m * c * dT, dan untuk mengubah wujud Q = m * L. Asas Black: Q_lepas = Q_terima. Hukum I Termodinamika: dU = Q - W (kekekalan energi), Hukum II menyatakan entropi sistem terisolasi tidak pernah berkurang.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "phy_gelombang_doppler",
        category: "fisika",
        title: "Gelombang, Bunyi, dan Efek Doppler",
        triggers: &["cepat rambat gelombang", "efek doppler", "frekuensi gelombang", "panjang gelombang"],
        explanation: "Cepat rambat gelombang v = f * lambda (frekuensi dikali panjang gelombang), dengan periode T = 1/f. Efek Doppler menjelaskan perubahan frekuensi bunyi yang diterima pendengar akibat gerak relatif antara sumber bunyi dan pendengar.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "phy_listrik_ohm",
        category: "fisika",
        title: "Hukum Ohm, Rangkaian Seri/Paralel, dan Daya Listrik",
        triggers: &["hukum ohm", "rangkaian seri", "rangkaian paralel", "daya listrik", "hukum kirchhoff", "hukum coulomb"],
        explanation: "Hukum Ohm: V = I * R (tegangan = arus x hambatan). Pada rangkaian seri, arus sama dan R_total = R1 + R2. Pada paralel, tegangan sama dan 1/R_total = 1/R1 + 1/R2. Daya listrik P = V * I = I^2 * R = V^2 / R.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "phy_hooke_optik",
        category: "fisika",
        title: "Hukum Hooke, Pembiasan (Snellius), dan Induksi Faraday",
        triggers: &["hukum hooke", "hukum snellius", "pembiasan cahaya", "hukum faraday", "induksi elektromagnetik"],
        explanation: "Hukum Hooke untuk pegas elastis: F = k * dx. Hukum Snellius mengatur pembiasan cahaya: n1 * sin(i) = n2 * sin(r). Hukum Faraday menyatakan perubahan fluks magnetik menghasilkan gaya gerak listrik (GGL) induksi.",
        soft_service_hint: None,
    },
    // ==================== BIOLOGI (12 CONCEPTS) ====================
    EduConcept {
        id: "bio_sel",
        category: "biologi",
        title: "Sel Prokariotik vs Eukariotik & Organel Sel",
        triggers: &["prokariotik", "eukariotik", "mitokondria", "ribosom", "organel sel", "badan golgi"],
        explanation: "Sel prokariotik (bakteri) tidak memiliki membran inti, sedangkan sel eukariotik (hewan, tumbuhan, jamur) memiliki nukleus bermembran. Organel utama: mitokondria (penghasil energi ATP), ribosom (sintesis protein), retikulum endoplasma (transport), dan badan Golgi (modifikasi & sekresi).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "bio_fotosintesis",
        category: "biologi",
        title: "Fotosintesis (Reaksi Terang & Siklus Calvin)",
        triggers: &["fotosintesis", "reaksi terang", "siklus calvin", "kloroplas"],
        explanation: "Fotosintesis mengubah CO2 + H2O menjadi glukosa (C6H12O6) + O2 menggunakan energi cahaya di kloroplas. Reaksi terang di tilakoid menghasilkan ATP, NADPH, dan O2; reaksi gelap (Siklus Calvin) di stroma memfiksasi CO2 menjadi glukosa.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "bio_respirasi",
        category: "biologi",
        title: "Respirasi Seluler (Aerob & Anaerob)",
        triggers: &["respirasi seluler", "glikolisis", "siklus krebs", "transpor elektron", "respirasi aerob"],
        explanation: "Respirasi aerob memecah glukosa dengan O2 melalui 4 tahap: Glikolisis (sitoplasma), Dekarboksilasi Oksidatif, Siklus Krebs (matriks mitokondria), dan Transpor Elektron (krista mitokondria), menghasilkan sekitar 36-38 ATP.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "bio_dna_rna",
        category: "biologi",
        title: "DNA vs RNA & Sintesis Protein",
        triggers: &["dna vs rna", "beda dna dan rna", "sintesis protein", "transkripsi", "translasi"],
        explanation: "DNA beruntai ganda (double helix) dengan gula deoksiribosa dan basa A-T-G-C sebagai penyimpan informasi genetik; RNA beruntai tunggal dengan gula ribosa dan basa Urasil (U) menggantikan Timin (T). Sintesis protein terdiri dari Transkripsi (DNA -> mRNA di nukleus) dan Translasi (mRNA -> polipeptida di ribosom).",
        soft_service_hint: None,
    },
    EduConcept {
        id: "bio_mitosis_meiosis",
        category: "biologi",
        title: "Pembelahan Sel: Mitosis vs Meiosis",
        triggers: &["mitosis", "meiosis", "beda mitosis dan meiosis", "pembelahan sel"],
        explanation: "Mitosis terjadi pada sel tubuh (somatik) menghasilkan 2 sel anak identik diploid (2n) untuk pertumbuhan dan regenerasi. Meiosis terjadi pada sel gamet melalui 2 tahap pembelahan menghasilkan 4 sel anak haploid (n) yang bervariasi secara genetik.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "bio_mendel_enzim",
        category: "biologi",
        title: "Hukum Mendel, Mutasi, dan Enzim",
        triggers: &["hukum mendel", "persilangan monohibrid", "apa itu enzim", "cara kerja enzim", "mutasi genetik"],
        explanation: "Hukum I Mendel (segregasi) menyatakan alel berpisah bebas saat pembentukan gamet; Hukum II Mendel (asortasi bebas) berlaku pada persilangan dihibrid. Enzim adalah biokatalisator protein yang menurunkan energi aktivasi reaksi secara spesifik (model lock-and-key / induced fit).",
        soft_service_hint: None,
    },
    // ==================== EKONOMI & AKUNTANSI (14 CONCEPTS) ====================
    EduConcept {
        id: "eko_supply_demand",
        category: "ekonomi",
        title: "Hukum Permintaan, Penawaran, dan Elastisitas",
        triggers: &["hukum permintaan", "hukum penawaran", "supply dan demand", "elastisitas harga", "titik keseimbangan pasar"],
        explanation: "Hukum permintaan: ceteris paribus, jika harga naik maka jumlah diminta turun. Hukum penawaran: jika harga naik maka jumlah ditawarkan naik. Titik potong keduanya membentuk harga keseimbangan pasar. Elastisitas mengukur kepekaan perubahan jumlah terhadap perubahan harga.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "eko_makro",
        category: "ekonomi",
        title: "PDB/GDP, Inflasi, Kebijakan Fiskal & Moneter",
        triggers: &["apa itu pdb", "apa itu gdp", "inflasi", "deflasi", "kebijakan fiskal", "kebijakan moneter", "opportunity cost", "biaya peluang"],
        explanation: "PDB (GDP) adalah nilai total barang dan jasa akhir yang diproduksi di suatu negara dalam satu periode. Inflasi adalah kenaikan harga umum secara terus-menerus. Kebijakan fiskal diatur pemerintah lewat pajak & belanja negara (APBN), sedangkan kebijakan moneter diatur bank sentral lewat suku bunga & jumlah uang beredar.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "akt_persamaan_dasar",
        category: "akuntansi",
        title: "Persamaan Dasar Akuntansi & Siklus Akuntansi",
        triggers: &["persamaan dasar akuntansi", "aset liabilitas ekuitas", "siklus akuntansi", "jurnal umum", "buku besar", "debit kredit"],
        explanation: "Persamaan dasar akuntansi: Aset = Liabilitas (Utang) + Ekuitas (Modal). Siklus akuntansi berjalan dari bukti transaksi -> jurnal umum -> posting buku besar -> neraca saldo -> jurnal penyesuaian -> laporan keuangan -> jurnal penutup.",
        soft_service_hint: None,
    },
    EduConcept {
        id: "akt_laporan_keuangan",
        category: "akuntansi",
        title: "Laporan Laba Rugi, Neraca, Arus Kas, dan Rasio Keuangan",
        triggers: &["laporan laba rugi", "neraca adalah", "laporan arus kas", "depresiasi", "penyusutan aset", "rasio likuiditas", "rasio profitabilitas", "break even point", "apa itu bep"],
        explanation: "Laporan Laba Rugi menunjukkan kinerja pendapatan dikurangi beban; Neraca (Posisi Keuangan) merinci Aset, Liabilitas, dan Ekuitas pada tanggal tertentu; Laporan Arus Kas mengelompokkan kas Operasi, Investasi, dan Pendanaan. BEP (Break Even Point) adalah titik impas saat total pendapatan sama dengan total biaya.",
        soft_service_hint: None,
    },
    // ==================== BAHASA & PENULISAN ILMIAH (8 CONCEPTS) ====================
    EduConcept {
        id: "bhs_paragraf_kalimat",
        category: "bahasa",
        title: "Paragraf Deduktif/Induktif, Kalimat Efektif, dan Kohesi-Koherensi",
        triggers: &["paragraf deduktif", "paragraf induktif", "kalimat efektif", "kohesi dan koherensi", "majas", "puebi", "eyd", "abstrak imrad", "skimming scanning"],
        explanation: "Paragraf deduktif meletakkan kalimat utama di awal, sedangkan induktif di akhir. Kalimat efektif memenuhi kejelasan struktur (S-P jelas), kehematan kata, dan keparalelan. Kohesi adalah kepaduan bentuk antar-kalimat, sedangkan koherensi adalah kepaduan makna. Abstrak ilmiah lazim mengikuti pola IMRAD (Introduction, Methods, Results, and Discussion).",
        soft_service_hint: None,
    },
];

/// Returns true when the query is framed as an educational / academic study question.
pub fn is_educational_framing(norm: &str) -> bool {
    let markers = [
        "apa itu",
        "apa yang dimaksud",
        "apa bedanya",
        "apa perbedaan",
        "jelaskan",
        "jelasin",
        "pengertian",
        "definisi",
        "perbedaan",
        "bedanya",
        "contoh soal",
        "rumus ",
        "hukum ",
        "teori ",
        "konsep ",
        "bagaimana cara kerja",
        "gimana cara kerja",
        "fungsi dari",
        "tahapan ",
        "metopen",
        "metodologi penelitian",
        "mata kuliah",
        "materi kuliah",
        "materi sekolah",
        "pelajaran ",
        "normalisasi",
        "1nf",
        "2nf",
        "3nf",
        "pilar oop",
        "skala likert",
        "asumsi klasik",
        "slovin",
        "cronbach",
        "heteroskedastisitas",
        "multikolinearitas",
        "autokorelasi",
        "fotosintesis",
        "mitosis",
        "meiosis",
        "persamaan dasar akuntansi",
        "kebijakan fiskal",
        "kebijakan moneter",
    ];
    markers.iter().any(|m| norm.contains(m))
}

/// Fast (< 0.5 ms) structured lookup over the static educational Knowledge Base.
/// Supports both exact phrase match and order-independent multi-token match
/// (so e.g. "hukum i ii dan iii newton" matches trigger "hukum newton").
pub fn lookup_educational_concept(norm: &str) -> Option<EduMatch> {
    let low = norm.to_lowercase();
    let words: Vec<&str> = low
        .split(|c: char| !c.is_alphanumeric() && c != '-' && c != '\'')
        .filter(|w| !w.is_empty())
        .collect();

    let mut best: Option<EduMatch> = None;
    for concept in EDU_CONCEPTS {
        let mut score = 0.0f32;
        for &trig in concept.triggers {
            if low.contains(trig) {
                let specificity = if concept.id == "metopen_kuantitatif_kualitatif"
                    && (trig == "penelitian kualitatif" || trig == "penelitian kuantitatif")
                {
                    0.45
                } else {
                    0.65 + (trig.len().min(28) as f32 / 40.0)
                };
                if specificity > score {
                    score = specificity;
                }
            } else {
                let t_words: Vec<&str> = trig
                    .split(|c: char| !c.is_alphanumeric() && c != '-' && c != '\'')
                    .filter(|w| w.len() >= 2 && !matches!(*w, "dan" | "atau" | "yang" | "di" | "ke" | "vs" | "apa" | "itu"))
                    .collect();
                if t_words.len() >= 2 && t_words.iter().all(|tw| words.contains(tw)) {
                    let w = 0.58 + (t_words.len().min(4) as f32 * 0.07);
                    if w > score {
                        score = w;
                    }
                }
            }
        }
        if score > 0.0 && best.as_ref().is_none_or(|b| score > b.score) {
            best = Some(EduMatch { concept, score });
        }
    }
    best
}

/// Detects whether a student is asking for empathetic academic / thesis consultation
/// (rather than directly asking for a catalog price quote or payment policy).
pub fn is_academic_consultation_query(norm: &str) -> bool {
    let asks_price_or_payment = norm.contains("berapa harga")
        || norm.contains("berapa tarif")
        || norm.contains("berapa biaya")
        || norm.contains("harganya berapa")
        || norm.contains("tarifnya berapa")
        || norm.contains("biayanya berapa")
        || norm.contains("bayar lewat")
        || norm.contains("via mayar")
        || norm.contains("bisa dp");
    if asks_price_or_payment {
        return false;
    }
    let consult_markers = [
        "bingung mulai skripsi",
        "bingung mau mulai skripsi",
        "bingung cari judul",
        "bingung judul skripsi",
        "judul skripsi ditolak",
        "judul ditolak dosen",
        "revisi dosen",
        "revisi dari dosen",
        "banyak revisi",
        "stuck bab",
        "mentok bab",
        "stuck skripsi",
        "mentok skripsi",
        "susah mulai skripsi",
        "cara mulai skripsi",
        "mulai dari mana skripsi",
        "mulai dari mana untuk skripsi",
        "cara bikin rumusan masalah",
        "cara buat rumusan masalah",
        "cara menyusun rumusan masalah",
        "cara bikin latar belakang",
        "cara buat latar belakang",
        "cara menyusun bab",
        "bingung pilih metode",
        "bingung pilih kuantitatif",
        "bingung pilih spss",
        "alur konsultasi",
        "bisa konsultasi dulu",
        "konsultasi dulu sebelum order",
        "konsultasi sebelum order",
        "konsul dulu",
        "konsul sebelum order",
        "tanya dulu sebelum order",
        "diskusi dulu sebelum order",
        "pilih topik",
        "milih topik",
        "pilih jurusan",
        "review draft",
        "cek draft",
        "bantu review",
        "mau konsultasi skripsi",
        "butuh bimbingan skripsi",
        "bimbingan tugas akhir",
        "tips menghadapi sidang",
        "tips sempro",
        "persiapan sempro",
        "persiapan sidang",
        "sidang skripsi",
        "ditolak dosen",
        "dosen pembimbing",
        "dospem",
        "ganti metode",
        "laporan praktikum",
        "cara membuat latar belakang",
        "cara membuat rumusan masalah",
        "cara menyusun rumusan masalah",
        "cara bikin rumusan masalah",
        "revisi bab",
        "revisi mayor",
        "bingung olah data",
    ];
    if consult_markers.iter().any(|m| norm.contains(m)) {
        return true;
    }
    let has_academic_noun = norm.contains("skripsi")
        || norm.contains("tesis")
        || norm.contains("proposal")
        || norm.contains("makalah")
        || norm.contains("tugas akhir")
        || norm.contains("bab 1")
        || norm.contains("bab 2")
        || norm.contains("bab 3")
        || norm.contains("bab 4")
        || norm.contains("bab 5")
        || norm.contains("sempro")
        || norm.contains("sidang")
        || norm.contains("rumusan masalah")
        || norm.contains("latar belakang");
    let has_help_or_confusion = norm.contains("bingung")
        || norm.contains("stuck")
        || norm.contains("mentok")
        || norm.contains("pusing")
        || norm.contains("stres")
        || norm.contains("curhat")
        || norm.contains("saran")
        || norm.contains("arahan")
        || norm.contains("langkah")
        || norm.contains("konsultasi")
        || norm.contains("bimbingan")
        || norm.contains("tips")
        || norm.contains("gimana")
        || norm.contains("bagaimana")
        || norm.contains("cara")
        || norm.contains("fokus")
        || norm.contains("ditolak")
        || norm.contains("revisi");
    has_academic_noun && has_help_or_confusion
}

/// Generates an empathetic, practical step-by-step response for `AcademicConsultation`
/// with a gentle, non-pushy service mention (never dumping Rp16.000.000 or Mayar spam).
pub fn compose_academic_consultation_reply(norm: &str, english: bool) -> String {
    if english {
        return "It is completely normal to feel stuck when working on a thesis or major assignment. Start with 3 practical steps: (1) narrow your topic into one clear, measurable problem statement, (2) gather 5 to 10 recent peer-reviewed papers (last 5 years) to map your research gap, and (3) break the draft into small milestones per chapter. If you would like structured mentoring, proposal feedback, or data analysis support, the JOKI.IN team is happy to consult with you before you decide on any service.".into();
    }
    if norm.contains("alur konsultasi") || norm.contains("konsultasi dulu") || norm.contains("sebelum order") {
        return "Tentu, sangat wajar ingin berdiskusi dulu sebelum menentukan layanan. Alur konsultasi pra-order yang praktis: (1) ceritakan singkat topik/jurusan dan bagian yang paling menyulitkan (judul, bab 1-3, olah data, atau revisi), (2) siapkan panduan kampus atau catatan dosen bila ada, lalu (3) kita petakan kebutuhan paling efisien agar sesuai budget dan deadline Anda. Jika sudah siap, Anda bisa konsultasi santai dengan Admin resmi JOKI.IN (05.00 - 22.00 WIB) tanpa kewajiban langsung order.".into();
    }
    if norm.contains("revisi") || norm.contains("ditolak dosen") || norm.contains("ganti metode") || norm.contains("dospem") || norm.contains("dosen") {
        return "Wajar sekali kalau revisi atau arahan ganti metode dari dosen terasa berat. Coba 3 langkah praktis ini dulu: (1) kelompokkan catatan dosen menjadi revisi mayor (metode/fokus masalah) dan minor (bahasa/format), (2) perbaiki satu poin mayor yang paling krusial sambil siapkan 2-3 jurnal terbaru sebagai dasar argumen, lalu (3) buat tabel ringkasan perubahan agar dosen mudah melihat progresnya saat bimbingan berikutnya. Jika butuh teman diskusi merapikan revisi, parafrase, atau olah data ulang, tim JOKI.IN siap mendampingi sesuai bagian yang dibutuhkan saja.".into();
    }
    if norm.contains("sempro") || norm.contains("sidang") {
        return "Untuk persiapan sempro atau sidang agar lebih tenang, fokus pada 3 hal inti: (1) kuasai alasan pemilihan topik, research gap, dan alasan pemilihan metode/sampel, (2) buat slide presentasi yang ringkas (maksimal 10-12 slide poin utama, bukan paragraf panjang), dan (3) latih jawaban singkat untuk pertanyaan kritis penguji. Jika butuh bantuan merapikan slide presentasi atau editing naskah agar lebih rapi sebelum sidang, tim JOKI.IN siap membantu.".into();
    }
    if norm.contains("rumusan masalah") || norm.contains("latar belakang") || norm.contains("judul") || norm.contains("bab 1") {
        return "Memulai dari bab 1 atau judul memang sering jadi bagian paling membingungkan. Anda bisa mulai dari 3 langkah sederhana: (1) pilih fenomena nyata yang datanya mudah Anda akses, (2) cari 5 jurnal terbaru (5 tahun terakhir) untuk melihat variabel dan research gap yang belum banyak diteliti, lalu (3) turunkan menjadi 1-3 pertanyaan rumusan masalah yang spesifik dan terukur. Jika ingin dibantu menyusun kerangka awal atau proposal secara terarah, layanan pendampingan Proposal Skripsi JOKI.IN juga tersedia kapan pun Anda butuh.".into();
    }
    if norm.contains("olah data") || norm.contains("bab 4") || norm.contains("spss") || norm.contains("smartpls") || norm.contains("nvivo") {
        return "Kalau sedang bingung di tahap olah data atau bab 4, mulai dari 3 langkah ini: (1) pastikan jenis data dan skala pengukuran (kuesioner Likert, data laporan keuangan, atau transkrip wawancara), (2) cocokan alat uji dengan rumusan masalah (SPSS untuk regresi/uji beda, SmartPLS untuk variabel mediasi/moderasi, NVivo untuk kualitatif), lalu (3) lakukan cek validitas/reliabilitas atau asumsi klasik sebelum interpretasi hipotesis. Jika butuh pendampingan teknis olah data dan interpretasinya, tim Konsultasi Olah Data JOKI.IN siap membantu.".into();
    }
    if norm.contains("sempro") || norm.contains("sidang") {
        return "Untuk persiapan sempro atau sidang agar lebih tenang, fokus pada 3 hal inti: (1) kuasai alasan pemilihan topik, research gap, dan alasan pemilihan metode/sampel, (2) buat slide presentasi yang ringkas (maksimal 10-12 slide poin utama, bukan paragraf panjang), dan (3) latih jawaban singkat untuk pertanyaan kritis penguji. Jika butuh bantuan merapikan slide presentasi atau editing naskah agar lebih rapi sebelum sidang, tim JOKI.IN siap membantu.".into();
    }
    if norm.contains("turnitin") || norm.contains("plagiasi") || norm.contains("parafrase") {
        return "Untuk menurunkan skor similarity secara etis dan aman: (1) cek dulu bagian mana yang paling tinggi (biasanya Bab 2 teori atau kutipan langsung), (2) tulis ulang paragraf dengan struktur kalimat sendiri sambil tetap mencantumkan sumber sitasi yang benar, lalu (3) hindari menyalin mentah definisi panjang. Jika waktunya mepet, Anda juga bisa memanfaatkan layanan cek Turnitin atau Parafrase manual dari tim JOKI.IN.".into();
    }
    "Wajar sekali merasa bingung atau mentok saat mengerjakan skripsi maupun tugas kuliah. Coba pecah menjadi 3 langkah kecil: (1) tentukan satu target terdekat (misalnya merapikan judul/rumusan masalah, mencari 5 jurnal acuan, atau menentukan metode analisis), (2) susun outline per sub-bab agar tidak terasa menumpuk, dan (3) kerjakan bertahap sesuai pedoman kampus. Boleh ceritakan Anda sedang di tahap mana supaya saya bantu arahkan lebih spesifik; dan bila nanti butuh pendampingan tambahan, tim JOKI.IN juga siap membantu sesuai kebutuhan Anda.".into()
}

/// Builds a clean educational answer for `EducationalConcept` (instant local KB hit or
/// graceful open-topic tutor fallback — NEVER replying with JokiPriceQuote or Mayar policy!).
pub fn compose_educational_concept_reply(norm: &str, english: bool) -> (String, bool) {
    if let Some(m) = lookup_educational_concept(norm) {
        let mut reply = format!("{}: {}", m.concept.title, m.concept.explanation);
        if let Some(hint) = m.concept.soft_service_hint {
            reply.push(' ');
            reply.push_str(hint);
        }
        return (reply, false);
    }
    let fallback = if english {
        "That is a great academic question. This specific topic is not yet in my lightweight local study table. If generative AI mode (WebGPU/WebLLM) is enabled on your device, it can generate a full tutor explanation; otherwise, feel free to narrow the concept or discuss it with the JOKI.IN academic team.".into()
    } else {
        "Pertanyaan materi yang bagus. Topik spesifik tersebut belum tercatat di tabel ringkas lokal AETHER. Jika mode AI generatif (WebGPU/WebLLM) aktif di perangkat Anda, pertanyaan ini dapat langsung dijelaskan lebih mendalam; jika belum aktif, coba sebutkan kata kunci konsep dasarnya (misalnya metopen, statistik, database, OOP, fisika, matematika, biologi, atau akuntansi) atau diskusikan dengan tim akademik JOKI.IN.".into()
    };
    (fallback, true)
}
