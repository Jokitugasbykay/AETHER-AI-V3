import type { KnowledgeDocument, OfficialCatalogService } from './types';

export const JOKIIN_CORPORATE_INFO = {
  companyName: 'JOKI.IN',
  tagline: 'Teman Tugas Mahasiswa',
  officialWebsite: 'https://jokiin.my.id/',
  aiName: 'AETHER AI',
  department: 'Customer Service & Customer Experience',
  timezone: 'Asia/Jakarta',
  currency: 'IDR',
  paymentGateway: 'Mayar',
  websiteHours: '24 jam untuk pemesanan melalui website',
  adminActiveHours: '05.00 - 22.00 WIB',
  afterHoursNote: 'Pesanan atau pesan di luar 05.00 - 22.00 WIB diverifikasi dan diproses mulai pukul 05.00 WIB.',
  whatsappAdmins: [
    'Admin 1: +62 822-4504-6266',
    'Admin 2: +60 11-5563-9233',
    'Admin 3: +62 896-2075-0316',
  ],
  maxAttachmentFiles: 10,
  maxAttachmentTotalMb: 50,
  allowedAttachmentFormats: ['PDF', 'DOC', 'DOCX', 'ZIP', 'JPG', 'JPEG', 'PNG'],
  policyUpdatedAt: '2026-12-01',
  policyVersion: '2026.12.1',
} as const;

/**
 * Official catalog extracted strictly from https://jokiin.my.id/ (CONFIG.PRODUCTS & catalog.js, 2026-12-01).
 * No invented or simulated prices are permitted. Services absent from the public catalog are explicitly
 * marked UNKNOWN_ADMIN_CONFIRM and require admin quotation.
 */
export const OFFICIAL_CATALOG_SERVICES: OfficialCatalogService[] = [
  {
    id: 'makalah',
    title: 'Jasa Makalah',
    businessCategory: 'REGULER',
    catalogGroup: 'Akademik',
    priceLabel: 'Rp2.000 / lembar (min. 10 lembar)',
    priceNum: 2000,
    priceUnit: 'per lembar',
    minOrder: 'minimal 10 lembar',
    estimatedTime: '1 Hari Kerja',
    revisionTerms: 'Maksimal 2x Revisi Minor',
    availabilityStatus: 'ACTIVE_PUBLIC',
    requiresDriveLink: true,
    summary: 'Pendampingan penyusunan makalah yang rapi, terstruktur, lengkap dengan formatting, layout, dan daftar pustaka.',
    benefits: [
      'Struktur makalah yang jelas',
      'Formatting dan layout rapi',
      'Penyesuaian sesuai ketentuan',
      'Referensi dan daftar pustaka',
      'Revisi sesuai kesepakatan',
    ],
    notIncluded: ['Riset data primer', 'Wawancara lapangan'],
    aliases: ['makalah', 'paper kuliah', 'tugas makalah', 'laporan makalah'],
  },
  {
    id: 'ppt',
    title: 'Desain PPT',
    businessCategory: 'REGULER',
    catalogGroup: 'Desain',
    priceLabel: 'Mulai dari Rp13.000',
    priceNum: 13000,
    priceUnit: 'mulai dari',
    estimatedTime: '1 Hari Kerja',
    revisionTerms: 'Maksimal 2x Revisi',
    availabilityStatus: 'ACTIVE_PUBLIC',
    requiresDriveLink: true,
    summary: 'Desain presentasi PowerPoint yang rapi, menarik, konsisten, dan mudah dipahami untuk tugas kuliah, seminar, atau proposal.',
    benefits: [
      'Desain slide profesional',
      'Layout konsisten',
      'Penyesuaian materi',
      'Visualisasi informasi',
      'File PPT siap digunakan',
    ],
    notIncluded: ['Pembuatan materi dari nol', 'Animasi kompleks/Video 3D'],
    aliases: ['ppt', 'powerpoint', 'slide', 'presentasi', 'deck', 'canva ppt'],
  },
  {
    id: 'poster',
    title: 'Desain Poster',
    businessCategory: 'REGULER',
    catalogGroup: 'Desain',
    priceLabel: 'Mulai dari Rp45.000',
    priceNum: 45000,
    priceUnit: 'mulai dari',
    estimatedTime: '1 Hari Kerja',
    revisionTerms: 'Maksimal 2x Revisi',
    availabilityStatus: 'ACTIVE_PUBLIC',
    requiresDriveLink: true,
    summary: 'Desain visual poster custom untuk acara, kampanye, organisasi, maupun tugas visual.',
    benefits: ['Desain custom', 'Penyesuaian ukuran', 'Layout profesional', 'File final siap digunakan'],
    notIncluded: ['Pencetakan fisik', 'Fotografi produk'],
    aliases: ['poster', 'infografis', 'flyer', 'banner', 'desain visual'],
  },
  {
    id: 'pembuatan-cv',
    title: 'Pembuatan CV',
    businessCategory: 'REGULER',
    catalogGroup: 'Desain',
    priceLabel: 'Rp10.000',
    priceNum: 10000,
    priceUnit: 'per paket',
    estimatedTime: '1 Hari Kerja',
    revisionTerms: 'Maksimal 2x Revisi',
    availabilityStatus: 'ACTIVE_PUBLIC',
    requiresDriveLink: false,
    summary: 'Pembuatan CV ATS-friendly yang modern dan terstruktur dalam format PDF dan Word untuk magang, kerja, atau beasiswa.',
    benefits: ['Format ATS-friendly', 'Desain modern & profesional', 'Optimasi kata kunci', 'File PDF & Word siap pakai'],
    notIncluded: ['Penulisan portofolio kompleks', 'Desain video CV'],
    aliases: ['cv', 'curriculum vitae', 'resume kerja', 'ats cv', 'buat cv'],
  },
  {
    id: 'editing',
    title: 'Edit & Revisi Karya Ilmiah',
    businessCategory: 'REGULER',
    catalogGroup: 'Editing',
    priceLabel: 'Mulai dari Rp60.000',
    priceNum: 60000,
    priceUnit: 'mulai dari',
    estimatedTime: '1 Hari Kerja',
    revisionTerms: 'Maksimal 1x Revisi',
    availabilityStatus: 'ACTIVE_PUBLIC',
    requiresDriveLink: true,
    summary: 'Penyuntingan kata dan kalimat (proofreading), perbaikan ejaan/typo, serta perapian struktur dan format karya ilmiah yang sudah memiliki naskah.',
    benefits: [
      'Penyuntingan kata dan kalimat',
      'Perbaikan ejaan dan typo',
      'Perapian struktur karya ilmiah',
      'Penyesuaian format dokumen',
      'Proofreading akhir dokumen',
    ],
    notIncluded: ['Penerjemahan', 'Penulisan ulang secara drastis'],
    aliases: ['editing', 'proofreading', 'proofread', 'edit karya ilmiah', 'rapikan format', 'perapian dokumen', 'edit naskah', 'revisi karya ilmiah'],
  },
  {
    id: 'skripsi',
    title: 'Bantuan Skripsi',
    businessCategory: 'REGULER',
    catalogGroup: 'Penelitian',
    priceLabel: 'Rp16.000.000 (katalog paket penuh; konsultasi/kebutuhan parsial dikonfirmasi admin)',
    priceNum: 16000000,
    priceUnit: 'katalog resmi',
    estimatedTime: 'Fleksibel (sesuai kesepakatan)',
    revisionTerms: 'Sesuai kesepakatan',
    availabilityStatus: 'ACTIVE_PUBLIC',
    requiresDriveLink: true,
    summary: 'Konsultasi dan pendampingan formatting, perapian struktur dokumen, daftar isi otomatis, serta penyesuaian sitasi/referensi untuk tugas akhir mahasiswa.',
    benefits: [
      'Bantuan formatting & review format',
      'Perapian struktur dokumen',
      'Pendampingan penyusunan',
      'Daftar isi otomatis',
      'Penyesuaian sitasi dan referensi',
    ],
    notIncluded: ['Mengerjakan skripsi secara penuh atas nama mahasiswa', 'Pengolahan SPSS'],
    aliases: ['skripsi', 'skripssi', 'tugas akhir', 'ta', 'proposal skripsi', 'bab skripsi', 'bimbingan skripsi', 'konsultasi skripsi'],
  },
  {
    id: 'turnitin',
    title: 'Cek Turnitin',
    businessCategory: 'REGULER',
    catalogGroup: 'Pengecekan',
    priceLabel: 'Rp10.000',
    priceNum: 10000,
    priceUnit: 'per pengecekan',
    estimatedTime: '1-2 Jam',
    revisionTerms: 'Tidak ada revisi',
    availabilityStatus: 'ACTIVE_PUBLIC',
    requiresDriveLink: true,
    summary: 'Pengecekan similarity (indeks kemiripan) karya ilmiah dengan laporan hasil PDF resmi. Tidak mencakup jasa parafrase/penurunan persentase.',
    benefits: [
      'Pemeriksaan similarity cepat',
      'Informasi persentase kemiripan',
      'Identifikasi bagian terdeteksi kemiripan',
      'Hasil PDF dikirim ke pelanggan',
    ],
    notIncluded: ['Jasa penurunan persentase (parafrase)', 'Manipulasi skor plagiarisme'],
    aliases: ['turnitin', 'turntin', 'cek plagiasi', 'cek similarity', 'plagiarisme', 'cek turnitin'],
  },
  {
    id: 'artikel',
    title: 'Jasa Artikel',
    businessCategory: 'REGULER',
    catalogGroup: 'Penulisan',
    priceLabel: 'Rp8.000 / lembar',
    priceNum: 8000,
    priceUnit: 'per lembar',
    estimatedTime: '1-2 Hari Kerja',
    revisionTerms: 'Maksimal 1x Revisi',
    availabilityStatus: 'ACTIVE_PUBLIC',
    requiresDriveLink: true,
    summary: 'Pendampingan penulisan artikel populer, esai pendek, atau tugas artikel terstruktur sesuai tema dan gaya bahasa.',
    benefits: ['Riset materi dasar', 'Penulisan terstruktur', 'Sesuai gaya bahasa', 'Revisi minor'],
    notIncluded: ['Publikasi ke media massa'],
    aliases: ['artikel', 'esai', 'essay', 'tulisan populer', 'jasa artikel'],
  },
  {
    id: 'jurnal',
    title: 'Bantuan Jurnal',
    businessCategory: 'REGULER',
    catalogGroup: 'Penelitian',
    priceLabel: 'Mulai dari Rp80.000',
    priceNum: 80000,
    priceUnit: 'mulai dari',
    estimatedTime: '1-2 Hari Kerja',
    revisionTerms: 'Maksimal 2x Revisi',
    availabilityStatus: 'ACTIVE_PUBLIC',
    requiresDriveLink: true,
    summary: 'Pendampingan review jurnal akademik, bantuan review literatur, dan penyesuaian format template jurnal mahasiswa.',
    benefits: ['Penyesuaian template jurnal', 'Pengecekan struktur', 'Bantuan review literatur', 'Kualitas format akademik'],
    notIncluded: ['Penulisan jurnal dari nol', 'Jaminan Accepted publikasi'],
    aliases: ['jurnal', 'review jurnal', 'template jurnal', 'artikel ilmiah jurnal'],
  },
  {
    id: 'gemini-pro-18-bulan',
    title: 'Gemini Pro 18 Bulan (Penawaran Spesial / Digital)',
    businessCategory: 'SPESIAL',
    catalogGroup: 'Digital',
    priceLabel: 'Harga dasar Rp50.000 (harga promo/diskon & stok dinamis mengikuti banner live di website)',
    priceNum: 50000,
    priceUnit: 'per akun (batas 1x/orang/hari)',
    estimatedTime: 'Instan (10-30 Menit)',
    revisionTerms: 'Garansi akses 7 hari (1 minggu) sesuai deskripsi kartu produk',
    warrantyDays: 7,
    availabilityStatus: 'DYNAMIC_CHECK_REQUIRED',
    requiresDriveLink: false,
    summary: 'Produk digital Penawaran Spesial: akses Gemini Advanced 18 bulan, akun pribadi siap pakai, batas pembelian 1x per orang per hari, garansi akses 7 hari (1 minggu).',
    benefits: ['Akses penuh Gemini Advanced 18 bulan', 'Garansi akses selama 1 minggu (7 hari)', 'Akun pribadi siap pakai'],
    notIncluded: ['Penggantian di luar masa garansi 7 hari tanpa verifikasi admin'],
    aliases: ['gemini', 'gemini pro', 'gemini advanced', 'gemini gacha', 'gemini 18 bulan', 'produk digital gemini'],
  },
];

export const UNLISTED_ACADEMIC_SERVICES: Record<
  string,
  {
    label: string;
    conceptExplanation: string;
    distinctionNote: string;
    availabilityNote: string;
  }
> = {
  metodologi: {
    label: 'Bimbingan Metodologi Penelitian',
    conceptExplanation:
      'Metodologi penelitian adalah cara sistematis yang digunakan untuk merancang, mengumpulkan, dan menganalisis data penelitian. Contohnya metode kuantitatif, kualitatif, atau metode campuran (mixed methods).',
    distinctionNote:
      'Bimbingan metodologi berbeda dengan pengetikan makalah biasa karena fokus pada desain riset, instrumen, variabel, dan teknik analisis.',
    availabilityNote:
      'Tarif khusus konsultasi/bimbingan metodologi tidak tercantum terpisah di katalog publik (status: UNKNOWN/perlu konfirmasi admin). Pada katalog publik tersedia Bantuan Skripsi untuk pendampingan struktur dan format tugas akhir.',
  },
  slr: {
    label: 'Systematic Literature Review (SLR)',
    conceptExplanation:
      'Systematic Literature Review (SLR) adalah metode tinjauan pustaka yang terstruktur dengan protokol pencarian, kriteria inklusi/eksklusi, dan sintesis hasil dari berbagai artikel ilmiah secara transparan.',
    distinctionNote:
      'SLR berbeda dari ringkasan artikel atau makalah biasa karena menuntut protokol seleksi literatur yang sistematis (misalnya PRISMA).',
    availabilityNote:
      'Tarif khusus layanan SLR tidak tercantum terpisah di katalog publik (status: UNKNOWN/perlu konfirmasi admin). Untuk penyesuaian format atau review jurnal tersedia layanan Bantuan Jurnal (mulai dari Rp80.000).',
  },
  statistik: {
    label: 'Analisis Data & Pengolahan Statistik (SPSS/Visualisasi)',
    conceptExplanation:
      'Analisis data dan pengolahan statistik mencakup uji validitas, reliabilitas, regresi, korelasi, uji beda, hingga visualisasi data untuk menjawab rumusan masalah penelitian.',
    distinctionNote:
      'Pada katalog resmi Bantuan Skripsi tercantum bahwa pengolahan SPSS tidak termasuk dalam paket Bantuan Skripsi standar.',
    availabilityNote:
      'Ketersediaan dan tarif khusus analisis data/statistik tidak tercantum di katalog publik (status: UNKNOWN/perlu konfirmasi admin).',
  },
  tesis: {
    label: 'Pendampingan Tesis',
    conceptExplanation:
      'Tesis adalah karya ilmiah jenjang pascasarjana (S2) yang menuntut kontribusi teoretis atau empiris yang lebih mendalam dibandingkan skripsi S1 maupun esai.',
    distinctionNote:
      'Tesis tidak sama dengan esai atau makalah karena kompleksitas riset, kedalaman metodologi, dan standar publikasinya jauh lebih tinggi.',
    availabilityNote:
      'Ketersediaan dan tarif pendampingan tesis belum tercantum di katalog publik JOKI.IN (status: UNKNOWN/perlu konfirmasi admin).',
  },
  penerjemahan: {
    label: 'Penerjemahan Dokumen',
    conceptExplanation:
      'Penerjemahan adalah pengalihan makna naskah dari satu bahasa ke bahasa lain dengan menjaga ketepatan istilah akademik dan konteks.',
    distinctionNote:
      'Penerjemahan tidak termasuk dalam paket Edit & Revisi Karya Ilmiah (proofreading).',
    availabilityNote:
      'Layanan penerjemahan khusus belum tercantum tarifnya di katalog publik (status: UNKNOWN/perlu konfirmasi admin).',
  },
  pemrograman: {
    label: 'Pemrograman & Konsultasi Teknologi',
    conceptExplanation:
      'Bantuan pemrograman dan konsultasi teknologi mencakup pendampingan logika kode, debugging, arsitektur aplikasi, atau pemahaman konsep pemrograman.',
    distinctionNote:
      'Berbeda dari layanan penulisan akademik karena bergantung pada bahasa pemrograman, ruang lingkup fitur, dan lingkungan eksekusi.',
    availabilityNote:
      'Layanan pemrograman/konsultasi teknologi belum tercantum di katalog publik JOKI.IN saat ini (status: UNKNOWN/perlu konfirmasi admin).',
  },
};

export const JOKIIN_KNOWLEDGE_BASE: KnowledgeDocument[] = [
  {
    id: 'kb-company-identity',
    category: 'company',
    title: 'Identitas Perusahaan, Jam Operasional, dan Kontak Resmi JOKI.IN',
    content:
      'JOKI.IN (Teman Tugas Mahasiswa) beroperasi melalui website resmi https://jokiin.my.id/ dengan mata uang IDR dan zona waktu Asia/Jakarta (WIB). AETHER AI adalah asisten AI resmi JOKI.IN, bukan admin manusia. Pemesanan via website buka 24 jam. Jam aktif admin manusia adalah 05.00 sampai 22.00 WIB; pesan atau pesanan di antara 22.00 hingga 05.00 WIB diverifikasi dan diproses mulai pukul 05.00 WIB. WhatsApp Admin resmi: Admin 1 (+62 822-4504-6266), Admin 2 (+60 11-5563-9233), Admin 3 (+62 896-2075-0316).',
    source: 'https://jokiin.my.id/terms',
    updatedAt: '2026-12-01',
    isActive: true,
    policyVersion: '2026.12.1',
    accessScope: 'public',
    tags: ['identitas', 'jam operasional', 'wib', 'whatsapp', 'admin', 'kontak', 'website'],
  },
  {
    id: 'kb-business-categories',
    category: 'catalog_reguler',
    title: 'Struktur Kategori Layanan JOKI.IN (REGULER, SPESIAL, DIGITAL)',
    content:
      'JOKI.IN membagi layanan menjadi 3 kategori utama: (1) REGULER (kode order awalan NUG...) mencakup layanan akademik, desain, editing, pengecekan, penulisan, dan penelitian di katalog utama. (2) SPESIAL (kode order awalan SPCL...) mencakup Penawaran Spesial edisi terbatas seperti Gemini Pro 18 Bulan yang status aktif dan stoknya dinamis sesuai banner live di website. (3) DIGITAL di portal /produk-digital/home/ memerlukan login akun sehingga ketersediaan produk digital selain yang tampil di banner perlu dicek langsung setelah login atau dikonfirmasi admin. Keranjang REGULER dan SPESIAL dipisahkan dan tidak dapat digabung dalam satu pembayaran.',
    source: 'https://jokiin.my.id/assets/catalog.js',
    updatedAt: '2026-12-01',
    isActive: true,
    policyVersion: '2026.12.1',
    accessScope: 'public',
    tags: ['reguler', 'spesial', 'digital', 'kategori', 'keranjang', 'nug', 'spcl', 'ketersediaan'],
  },
  ...OFFICIAL_CATALOG_SERVICES.map((svc): KnowledgeDocument => ({
    id: `kb-svc-${svc.id}`,
    category:
      svc.businessCategory === 'SPESIAL'
        ? 'catalog_spesial'
        : svc.businessCategory === 'DIGITAL'
          ? 'catalog_digital'
          : 'catalog_reguler',
    title: `${svc.title} (${svc.businessCategory} - ${svc.catalogGroup})`,
    content: `${svc.title} termasuk kategori ${svc.businessCategory} (${svc.catalogGroup}). Deskripsi: ${svc.summary} Harga resmi katalog: ${svc.priceLabel}. Estimasi pengerjaan: ${svc.estimatedTime}. Ketentuan revisi/garansi: ${svc.revisionTerms}. Manfaat: ${svc.benefits.join(', ')}. Tidak termasuk: ${svc.notIncluded.length > 0 ? svc.notIncluded.join(', ') : 'Sesuai deskripsi produk'}.`,
    source: 'https://jokiin.my.id/ (CONFIG.PRODUCTS)',
    updatedAt: '2026-12-01',
    isActive: true,
    policyVersion: '2026.12.1',
    accessScope: 'public',
    serviceId: svc.id,
    businessCategory: svc.businessCategory,
    tags: [svc.id, svc.catalogGroup.toLowerCase(), svc.businessCategory.toLowerCase(), ...svc.aliases],
  })),
  {
    id: 'kb-academic-distinctions',
    category: 'academic_concept',
    title: 'Perbedaan Layanan Akademik & Konsep Penelitian',
    content:
      'Setiap layanan akademik memiliki ruang lingkup berbeda: (1) Skripsi berbeda dengan makalah; Bantuan Skripsi fokus pada pendampingan struktur, formatting, daftar isi otomatis, dan sitasi tugas akhir, sedangkan Jasa Makalah fokus pada penyusunan dan formatting makalah kuliah (Rp2.000/lembar, min. 10 lembar). (2) Tesis (S2) berbeda dengan esai/artikel karena skala riset dan metodologinya jauh lebih mendalam. (3) Cek Turnitin (Rp10.000, hasil PDF similarity 1-2 jam, tanpa revisi & tanpa parafrase) berbeda dengan Edit & Revisi Karya Ilmiah / Proofreading (mulai Rp60.000, penyuntingan bahasa, typo, dan format dokumen). (4) Metodologi penelitian adalah cara sistematis untuk merancang, mengumpulkan, dan menganalisis data penelitian (kuantitatif, kualitatif, atau campuran).',
    source: 'https://jokiin.my.id/ (Katalog Layanan & Pedoman Akademik)',
    updatedAt: '2026-12-01',
    isActive: true,
    policyVersion: '2026.12.1',
    accessScope: 'public',
    tags: ['metodologi', 'skripsi', 'makalah', 'tesis', 'esai', 'turnitin', 'proofreading', 'slr', 'statistik', 'perbedaan'],
  },
  {
    id: 'kb-checkout-flow',
    category: 'checkout',
    title: 'Alur Checkout, Form Detail Tugas, dan Unggah Lampiran',
    content:
      'Pelanggan bisa memesan tanpa login (Checkout sebagai Tamu) atau masuk dengan Email / Google OAuth via Supabase. Langkah checkout: pilih layanan -> klik Checkout Langsung atau Tambah ke Keranjang -> isi Detail Tugas (Judul Tugas wajib, Deadline minimal tanggal WIB berjalan wajib, Catatan wajib) -> lampiran opsional hingga 10 file (total maks. 50 MB, format PDF, DOC, DOCX, ZIP, JPG, JPEG, PNG disimpan privat di Cloudflare R2) atau tautan Google Drive dengan izin "Anyone with the link" -> masukkan Kode Promo jika tersedia -> pilih metode pembayaran Mayar -> isi Kontak wajib (Nama Lengkap, NIM opsional, nomor WhatsApp +62 atau +60 tanpa angka 0 di depan, dan Gmail aktif). Keranjang REGULER dan SPESIAL harus dibayar terpisah.',
    source: 'https://jokiin.my.id/terms & https://jokiin.my.id/',
    updatedAt: '2026-12-01',
    isActive: true,
    policyVersion: '2026.12.1',
    accessScope: 'public',
    tags: ['checkout', 'cara order', 'cara pesan', 'tamu', 'guest', 'upload', 'lampiran', '50 mb', 'google drive', 'formulir'],
  },
  {
    id: 'kb-payment-mayar',
    category: 'payment',
    title: 'Prosedur Pembayaran Resmi Melalui Mayar',
    content:
      'Seluruh pembayaran online di JOKI.IN diproses melalui gerbang pembayaran resmi Mayar. Metode yang tersedia di checkout meliputi E-Wallet, QRIS, Virtual Account, Retail, dan Agen Pembayaran. Pesanan reguler masuk ke antrean pengerjaan setelah pembayaran tercatat lunas di sistem Mayar. JOKI.IN tidak pernah meminta atau menyimpan nomor kartu, CVV, PIN, kata sandi, maupun OTP pelanggan. AETHER tidak dapat mengonfirmasi status pembayaran lunas tanpa verifikasi sistem resmi dan tidak boleh membuat invoice atau mengarahkan ke rekening tidak terverifikasi.',
    source: 'https://jokiin.my.id/terms & https://jokiin.my.id/privacy',
    updatedAt: '2026-12-01',
    isActive: true,
    policyVersion: '2026.12.1',
    accessScope: 'public',
    tags: ['pembayaran', 'mayar', 'qris', 'ewallet', 'virtual account', 'bayar', 'lunas', 'invoice', 'gagal bayar'],
  },
  {
    id: 'kb-order-tracking',
    category: 'order_tracking',
    title: 'Cara Melacak dan Memeriksa Status Pesanan',
    content:
      'Pelanggan dapat mengecek status pesanan secara mandiri tanpa login melalui fitur Cek Pesanan / Pesanan Saya di https://jokiin.my.id/ menggunakan nomor Order ID (awalan NUG... untuk reguler atau SPCL... untuk spesial). Alur status resmi: Pesanan Dibuat -> Pembayaran Dikonfirmasi -> Sedang Dikerjakan -> Pesanan Selesai -> Hasil Dikirim. AETHER tidak memiliki akses baca langsung ke database transaksi pelanggan tanpa autentikasi resmi.',
    source: 'https://jokiin.my.id/ (Pusat Bantuan)',
    updatedAt: '2026-12-01',
    isActive: true,
    policyVersion: '2026.12.1',
    accessScope: 'public',
    tags: ['lacak', 'tracking', 'status pesanan', 'order id', 'nug', 'spcl', 'sudah bayar', 'belum diproses'],
  },
  {
    id: 'kb-warranty-digital',
    category: 'warranty_revision',
    title: 'Kebijakan Garansi Produk Digital (Termasuk Gemini Pro / Gemini Gacha)',
    content:
      'Kebijakan garansi produk digital mengikuti deskripsi pada kartu produk masing-masing dan TIDAK berlaku universal untuk semua layanan. Untuk produk digital tertentu seperti Gemini Pro 18 Bulan (dan historis Gemini Gacha), masa garansi akses yang tercantum adalah 7 hari (1 minggu) sejak pembelian. Pemeriksaan klaim garansi memerlukan: jenis produk, tanggal pembelian, masa garansi pada saat pembelian, bukti transaksi/kode pesanan, jenis kendala, dan riwayat penanganan. Jika masa garansi 7 hari sudah berakhir, AETHER tidak boleh menjanjikan penggantian otomatis, namun dapat membantu eskalasi ke admin resmi untuk pengecekan lebih lanjut.',
    source: 'https://jokiin.my.id/terms & https://jokiin.my.id/assets/catalog.js',
    updatedAt: '2026-12-01',
    isActive: true,
    policyVersion: '2026.12.1',
    accessScope: 'public',
    serviceId: 'gemini-pro-18-bulan',
    businessCategory: 'SPESIAL',
    tags: ['garansi', '7 hari', '1 minggu', 'gemini', 'gacha', 'hilang', 'akun error', 'produk digital', 'klaim'],
  },
  {
    id: 'kb-revision-policy',
    category: 'warranty_revision',
    title: 'Kebijakan Revisi Layanan Akademik & Desain',
    content:
      'Ketentuan revisi berbeda sesuai masing-masing layanan: Cek Turnitin tidak memiliki revisi; Edit & Revisi Karya Ilmiah dan Jasa Artikel maksimal 1x revisi; Jasa Makalah maksimal 2x revisi minor; Desain PPT, Desain Poster, Pembuatan CV, dan Bantuan Jurnal maksimal 2x revisi; Bantuan Skripsi sesuai kesepakatan. Untuk mengajukan revisi, hubungi admin resmi dengan menyertakan nomor pesanan dan catatan perbaikan sesuai detail pesanan awal. Perubahan topik atau tambahan di luar brief awal perlu disepakati ulang bersama admin.',
    source: 'https://jokiin.my.id/terms & https://jokiin.my.id/ (CONFIG.PRODUCTS)',
    updatedAt: '2026-12-01',
    isActive: true,
    policyVersion: '2026.12.1',
    accessScope: 'public',
    tags: ['revisi', 'perbaikan', 'minor', 'ketentuan revisi', 'ubah hasil'],
  },
  {
    id: 'kb-refund-cancellation',
    category: 'refund',
    title: 'Kebijakan Pembatalan dan Pengembalian Dana (Refund)',
    content:
      'JOKI.IN tidak memproses pembatalan maupun pengembalian dana (refund) otomatis melalui antarmuka website. Setiap permintaan perubahan pesanan, pembatalan, atau pengembalian dana wajib dikonfirmasi terlebih dahulu kepada Admin resmi JOKI.IN sesuai kondisi progres pesanan. AETHER tidak memiliki kewenangan menyetujui atau mengeksekusi refund secara mandiri.',
    source: 'https://jokiin.my.id/terms',
    updatedAt: '2026-12-01',
    isActive: true,
    policyVersion: '2026.12.1',
    accessScope: 'public',
    tags: ['refund', 'batal', 'pembatalan', 'cancel', 'uang kembali', 'pengembalian dana'],
  },
  {
    id: 'kb-privacy-security',
    category: 'privacy_security',
    title: 'Kebijakan Privasi, Keamanan Data, dan Penghapusan Lampiran',
    content:
      'Data pesanan (nama, NIM opsional, WhatsApp, Gmail, detail tugas) disimpan di Supabase dengan pembatasan akses berbasis kepemilikan akun dan hak akses admin. Lampiran tugas disimpan secara privat di Cloudflare R2 dan hanya bisa diunduh oleh admin terautentikasi untuk pengerjaan tugas. Login Google tidak meminta izin membaca kotak masuk Gmail maupun Google Drive pribadi. JOKI.IN tidak menyimpan nomor kartu, CVV, atau PIN. Penghapusan lampiran atau data tugas dapat diajukan ke Admin resmi (05.00 - 22.00 WIB) dengan menyertakan kode pesanan dan Gmail terdaftar; catatan transaksi tetap disimpan untuk rekonsiliasi dan audit operasional.',
    source: 'https://jokiin.my.id/privacy',
    updatedAt: '2026-12-01',
    isActive: true,
    policyVersion: '2026.12.1',
    accessScope: 'public',
    tags: ['privasi', 'aman', 'keamanan', 'rahasia', 'r2', 'supabase', 'hapus data', 'trusted', 'scam'],
  },
  {
    id: 'kb-academic-integrity',
    category: 'academic_integrity',
    title: 'Penggunaan Bertanggung Jawab & Integritas Akademik',
    content:
      'JOKI.IN mendukung pendampingan belajar, penyuntingan, formatting, dan bantuan akademik secara bertanggung jawab sesuai aturan institusi masing-masing. AETHER menolak permintaan pemalsuan data penelitian, pengerjaan ujian atas nama pelanggan, manipulasi skor pemeriksaan plagiarisme/Turnitin, atau penyamaran pelanggaran integritas akademik.',
    source: 'https://jokiin.my.id/terms (Pasal 06)',
    updatedAt: '2026-12-01',
    isActive: true,
    policyVersion: '2026.12.1',
    accessScope: 'public',
    tags: ['integritas', 'ujian', 'palsu', 'manipulasi', 'etika', 'bertanggung jawab'],
  },
  {
    id: 'kb-escalation-protocol',
    category: 'escalation',
    title: 'Prosedur Eskalasi ke Admin Manusia JOKI.IN',
    content:
      'Eskalasi ke Admin Manusia dilakukan apabila pelanggan meminta berbicara dengan admin, data katalog tidak mencukupi (quotation khusus), terjadi kendala pembayaran, sengketa pesanan, permintaan refund, permintaan pengecualian kebijakan, atau dugaan penipuan. Kanal eskalasi resmi adalah WhatsApp Admin JOKI.IN: Admin 1 (+62 822-4504-6266), Admin 2 (+60 11-5563-9233), Admin 3 (+62 896-2075-0316) pada jam aktif 05.00 - 22.00 WIB.',
    source: 'https://jokiin.my.id/terms',
    updatedAt: '2026-12-01',
    isActive: true,
    policyVersion: '2026.12.1',
    accessScope: 'public',
    tags: ['admin', 'manusia', 'eskalasi', 'cs manusia', 'whatsapp', 'hubungi admin'],
  },
];

export function findOfficialServiceById(serviceId: string | null): OfficialCatalogService | null {
  if (!serviceId) return null;
  return OFFICIAL_CATALOG_SERVICES.find((s) => s.id === serviceId) ?? null;
}

/**
 * Checks whether active public knowledge documents contain conflicting policy versions
 * for the same document family. Used by Policy Validator to flag conflicts instead of guessing.
 */
export function detectPolicyVersionConflicts(docs: KnowledgeDocument[]): string[] {
  const versionsByCategory = new Map<string, Set<string>>();
  for (const doc of docs) {
    if (!doc.isActive) continue;
    const key = doc.serviceId ? `${doc.category}:${doc.serviceId}` : doc.category;
    const existing = versionsByCategory.get(key) ?? new Set<string>();
    existing.add(doc.policyVersion);
    versionsByCategory.set(key, existing);
  }
  const conflicts: string[] = [];
  for (const [key, versions] of versionsByCategory.entries()) {
    if (versions.size > 1) {
      conflicts.push(`Konflik versi kebijakan terdeteksi pada ${key}: ${Array.from(versions).join(', ')}`);
    }
  }
  return conflicts;
}
