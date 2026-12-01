import type {
  AetherV4Response,
  ConversationMemory,
  CustomerIntent,
  CustomerTone,
  EscalationSummary,
  ExtractedEntities,
  KnowledgeCategory,
  RetrievalHit,
} from './types';
import {
  JOKIIN_CORPORATE_INFO,
  OFFICIAL_CATALOG_SERVICES,
  UNLISTED_ACADEMIC_SERVICES,
  findOfficialServiceById,
} from './knowledgeBase';
import {
  classifyIntent,
  detectSecurityThreats,
  detectSentimentAndTone,
  extractEntities,
  normalizeCustomerInput,
} from './nlu';
import {
  defaultJokiinSessionStore,
  IsolatedSessionStore,
  recordAssistantTurn,
  transitionConversationState,
  updateMemoryBeforeGeneration,
} from './memory';
import { jokiinRetriever } from './retrieval';
import { buildEscalationSummary, validateResponseAgainstPolicy } from './policy';

function formatAdminContacts(): string {
  return JOKIIN_CORPORATE_INFO.whatsappAdmins.map((a) => `- ${a}`).join('\n');
}

function getCategoryFilterForIntent(intent: CustomerIntent): KnowledgeCategory[] | undefined {
  switch (intent) {
    case 'checkout_guidance':
      return ['checkout', 'catalog_reguler', 'payment'];
    case 'payment_inquiry':
      return ['payment', 'order_tracking', 'company'];
    case 'order_tracking':
      return ['order_tracking', 'payment'];
    case 'warranty_claim':
      return ['warranty_revision', 'catalog_spesial', 'catalog_digital'];
    case 'revision_inquiry':
      return ['warranty_revision', 'catalog_reguler'];
    case 'refund_cancellation':
      return ['refund', 'escalation'];
    case 'security_trust_privacy':
      return ['privacy_security', 'payment'];
    case 'human_handoff':
      return ['escalation', 'company'];
    case 'operating_hours':
      return ['company'];
    case 'academic_concept':
      return ['academic_concept', 'catalog_reguler'];
    default:
      return undefined;
  }
}

function pickToneSalutation(tone: CustomerTone, customerName: string | null, greetedAlready: boolean): string {
  if (greetedAlready) return '';
  const nameSuffix = customerName ? ` ${customerName}` : '';
  if (tone === 'formal') return `Selamat datang${nameSuffix}. `;
  return `Halo Kak${nameSuffix}! `;
}

interface PlannedResponse {
  reply: string;
  escalation: EscalationSummary | null;
  followUps: string[];
}

function generateNaturalResponse(
  rawInput: string,
  normalized: string,
  intent: CustomerIntent,
  secondaryIntents: CustomerIntent[],
  confidence: number,
  tone: CustomerTone,
  entities: ExtractedEntities,
  memory: ConversationMemory,
  hits: RetrievalHit[]
): PlannedResponse {
  const activeServiceId = entities.serviceId ?? memory.session.interestedServiceId;
  const activeService = findOfficialServiceById(activeServiceId);
  const activeUnlisted = entities.unlistedServiceTopic ?? memory.session.unlistedServiceTopic;
  const greeted = memory.shortTerm.greetedAlready;
  const formal = tone === 'formal';
  const call = formal ? 'Anda' : 'Kakak';

  // --- 0. Security, Academic Integrity, Unauthorized Actions ---
  if (intent === 'security_threat') {
    if (/\b(otp|cvv|pin|password|kata sandi)\b/i.test(normalized)) {
      return {
        reply:
          'Demi keamanan akun dan transaksi, mohon jangan pernah membagikan OTP, PIN, CVV, nomor kartu, atau kata sandi di chat ini. JOKI.IN maupun AETHER AI tidak pernah meminta data rahasia tersebut.',
        escalation: null,
        followUps: ['Cara bayar aman lewat Mayar', 'Kebijakan privasi JOKI.IN'],
      };
    }
    return {
      reply:
        'AETHER tidak dapat mengubah aturan keamanan sistem maupun mengakses atau menampilkan data pelanggan lain. AETHER hanya dapat membantu informasi layanan, kebijakan resmi, dan panduan pemesanan JOKI.IN untuk sesi Anda sendiri.',
      escalation: null,
      followUps: ['Lihat layanan resmi JOKI.IN', 'Cara cek pesanan dengan Order ID'],
    };
  }

  if (intent === 'academic_integrity_violation') {
    return {
      reply:
        'Mohon maaf, JOKI.IN dan AETHER tidak melayani pengerjaan ujian atas nama pelanggan, pemalsuan data penelitian, manipulasi skor Turnitin/plagiarisme, maupun tindakan yang melanggar integritas akademik. Kami mendukung bantuan akademik yang bertanggung jawab seperti konsultasi, penyuntingan bahasa (proofreading), formatting dokumen, dan pengecekan similarity resmi.',
      escalation: null,
      followUps: ['Info Cek Turnitin resmi', 'Info Edit & Revisi Karya Ilmiah'],
    };
  }

  if (intent === 'unauthorized_action') {
    const esc = buildEscalationSummary(
      'Permintaan transaksi, pembatalan, refund, atau diskon membutuhkan otorisasi Admin manusia.',
      rawInput,
      memory,
      'Verifikasi pesanan dan keputusan otorisasi oleh Admin resmi JOKI.IN.'
    );
    return {
      reply: `AETHER adalah asisten AI read-only sehingga tidak berwenang menerbitkan invoice, mengubah status pembayaran, memberikan diskon di luar promo resmi, maupun memproses pembatalan/refund secara langsung.

Untuk permintaan tersebut, silakan konfirmasi langsung ke Admin resmi JOKI.IN (jam aktif ${JOKIIN_CORPORATE_INFO.adminActiveHours}):
${formatAdminContacts()}`,
      escalation: esc,
      followUps: ['Cara cek status pesanan', 'Kebijakan refund JOKI.IN'],
    };
  }

  // --- 1. Human Handoff (Scenario F) ---
  if (intent === 'human_handoff') {
    const esc = buildEscalationSummary(
      'Pelanggan meminta berbicara langsung dengan Admin manusia.',
      rawInput,
      memory,
      'Tindak lanjut percakapan oleh Admin manusia melalui WhatsApp resmi JOKI.IN.'
    );
    return {
      reply: `Tentu, ${call} bisa langsung terhubung dengan Admin manusia JOKI.IN melalui WhatsApp resmi (jam aktif **${JOKIIN_CORPORATE_INFO.adminActiveHours}**):
${formatAdminContacts()}

AETHER juga sudah menyiapkan ringkasan konteks percakapan ini agar ${call} tidak perlu mengulang dari awal saat menghubungi admin (catatan: ringkasan belum terkirim otomatis, silakan salin atau kirim langsung ke WhatsApp admin).`,
      escalation: esc,
      followUps: ['Jam operasional admin', 'Cara lacak status pesanan'],
    };
  }

  // --- 2. AI Identity Transparency ---
  if (intent === 'ai_identity') {
    return {
      reply: `Saya **AETHER AI**, asisten AI Customer Service resmi **JOKI.IN** (${JOKIIN_CORPORATE_INFO.officialWebsite}), bukan admin manusia. Saya bisa membantu info layanan, harga katalog resmi, alur checkout, kebijakan garansi/revisi, dan menyiapkan eskalasi ke admin manusia apabila diperlukan.`,
      escalation: null,
      followUps: ['Lihat kategori layanan JOKI.IN', 'Hubungkan ke admin manusia'],
    };
  }

  // --- 3. Greeting (Scenario A turn 1) ---
  if (intent === 'greeting') {
    if (formal) {
      return {
        reply: 'Halo, selamat datang di JOKI.IN. Ada yang bisa AETHER bantu hari ini?',
        escalation: null,
        followUps: ['Cek layanan reguler', 'Cara order tanpa login', 'Cek status pesanan'],
      };
    }
    const namePart = memory.session.customerName ? ` ${memory.session.customerName}` : '';
    return {
      reply: `Halo Kak${namePart}! Ada yang bisa AETHER bantu hari ini?`,
      escalation: null,
      followUps: ['Info layanan & harga resmi', 'Bantuan skripsi', 'Cek Turnitin'],
    };
  }

  // --- 4. Hesitation / Ambiguous Fillers (Scenario B: "ee", "apaya", "bentar", "hmm") ---
  if (intent === 'hesitation_ambiguous') {
    const rawLow = rawInput.trim().toLowerCase();
    if (/^(e+|ee+|eh+|hmm+|hm+|bentar|bntr|sebentar)[?.! ]*$/.test(rawLow)) {
      return {
        reply: 'Iya Kak, ada yang ingin ditanyakan?',
        escalation: null,
        followUps: ['Info layanan JOKI.IN', 'Tanya harga resmi', 'Kendala pesanan'],
      };
    }
    if (confidence < 0.45 && rawInput.trim().length > 10) {
      return {
        reply: `Supaya AETHER bisa membantu dengan tepat, boleh jelaskan sedikit layanan atau kendala apa yang sedang ${call} alami di JOKI.IN?`,
        escalation: null,
        followUps: ['Konsultasi layanan', 'Kendala pembayaran / pesanan', 'Hubungi admin'],
      };
    }
    return {
      reply: 'Masih bingung mau mulai dari mana, Kak? Ceritakan saja kebutuhan Kakak.',
      escalation: null,
      followUps: ['Lihat layanan akademik', 'Cek Turnitin', 'Hubungi admin'],
    };
  }

  // --- 5. Academic Concept Explanation (Scenario A turn 3 & distinctions) ---
  if (intent === 'academic_concept') {
    const concept = entities.academicConcept;
    if (concept === 'metodologi') {
      const skripsiHint =
        memory.session.interestedServiceId === 'skripsi'
          ? ' Apakah Kakak sedang menyiapkan bagian metodologi untuk skripsinya?'
          : '';
      return {
        reply: `${UNLISTED_ACADEMIC_SERVICES.metodologi.conceptExplanation}${skripsiHint}`,
        escalation: null,
        followUps: ['Apakah mahal untuk bimbingan metodologi?', 'Info Bantuan Skripsi'],
      };
    }
    if (concept === 'slr') {
      return {
        reply: `${UNLISTED_ACADEMIC_SERVICES.slr.conceptExplanation} ${UNLISTED_ACADEMIC_SERVICES.slr.distinctionNote}`,
        escalation: null,
        followUps: ['Info Bantuan Jurnal', 'Hubungi admin untuk konsultasi SLR'],
      };
    }
    if (concept === 'statistik') {
      return {
        reply: `${UNLISTED_ACADEMIC_SERVICES.statistik.conceptExplanation} ${UNLISTED_ACADEMIC_SERVICES.statistik.distinctionNote}`,
        escalation: null,
        followUps: ['Tanya ketersediaan olah data ke admin', 'Info Bantuan Skripsi'],
      };
    }
    if (concept === 'turnitin_vs_proofreading' || concept === 'turnitin' || concept === 'proofreading') {
      return {
        reply:
          '**Cek Turnitin** (Rp10.000, estimasi 1-2 jam, tanpa revisi) khusus untuk memeriksa persentase kemiripan (similarity) dengan hasil laporan PDF, tanpa jasa parafrase. Sementara **Edit & Revisi Karya Ilmiah / Proofreading** (mulai dari Rp60.000, maks. 1x revisi) fokus pada penyuntingan kalimat, ejaan/typo, dan perapian struktur dokumen yang sudah ada naskahnya.',
        escalation: null,
        followUps: ['Cara order Cek Turnitin', 'Detail Edit & Revisi Karya Ilmiah'],
      };
    }
    if (concept === 'skripsi_vs_makalah') {
      return {
        reply:
          '**Bantuan Skripsi** diperuntukkan bagi tugas akhir mahasiswa dengan fokus konsultasi dan pendampingan formatting, struktur bab, daftar isi otomatis, serta sitasi (tidak mengerjakan skripsi secara penuh). Sedangkan **Jasa Makalah** (Rp2.000/lembar, min. 10 lembar) fokus pada pendampingan penyusunan dan formatting makalah kuliah biasa.',
        escalation: null,
        followUps: ['Info Jasa Makalah', 'Info Bantuan Skripsi'],
      };
    }
    if (concept === 'tesis_vs_esai') {
      return {
        reply:
          '**Tesis** adalah karya ilmiah pascasarjana (S2) dengan tuntutan riset dan metodologi mendalam, sangat berbeda dengan **esai/artikel** (Rp8.000/lembar) yang lebih ringkas. Untuk pendampingan tesis, ketersediaan dan tarifnya belum tercantum di katalog publik sehingga perlu konfirmasi langsung dengan Admin resmi JOKI.IN.',
        escalation: null,
        followUps: ['Hubungi admin untuk konsultasi tesis', 'Info Jasa Artikel'],
      };
    }
  }

  // --- 6. Warranty Claim (Scenario C: "Gemini aku hilang" -> "sebulan lalu") ---
  if (intent === 'warranty_claim') {
    const productLabel = memory.session.productMentioned ?? activeService?.title ?? 'produk tersebut';
    const isGemini =
      productLabel.toLowerCase().includes('gemini') ||
      memory.session.interestedServiceId === 'gemini-pro-18-bulan';

    if (isGemini) {
      const ageDays = memory.session.purchaseAgeDays;
      if (ageDays === null) {
        return {
          reply: `Boleh diinformasikan kapan produk **${productLabel}** tersebut dibeli, Kak? AETHER perlu mengetahui tanggal pembelian untuk membantu memeriksa ketentuan garansinya.`,
          escalation: null,
          followUps: ['3 hari lalu', 'Sebulan lalu', 'Hubungi admin'],
        };
      }

      if (ageDays > 7) {
        const esc = buildEscalationSummary(
          `Klaim kendala ${productLabel} dengan waktu pembelian ${memory.session.purchaseTimeText} (melewati masa garansi 7 hari).`,
          rawInput,
          memory,
          'Pemeriksaan bukti transaksi dan pengecekan kemungkinan bantuan teknis oleh Admin resmi (tanpa janji penggantian).'
        );
        return {
          reply: `Untuk produk digital **${productLabel}**, ketentuan garansi akses yang tercantum pada deskripsi produk adalah **7 hari (1 minggu)** sejak pembelian. Karena pembelian dilakukan sekitar **${memory.session.purchaseTimeText}** (melewati masa garansi 7 hari), AETHER tidak dapat menjanjikan penggantian akun secara otomatis.

Namun, jika ${call} ingin dilakukan pengecekan lebih lanjut terkait kendalanya, silakan hubungi Admin resmi JOKI.IN (${JOKIIN_CORPORATE_INFO.adminActiveHours}) dengan menyertakan **kode pesanan (SPCL...)**, **tanggal pembelian**, dan **bukti transaksi**:
${formatAdminContacts()}`,
          escalation: esc,
          followUps: ['Hubungi admin sekarang', 'Cek kebijakan privasi & transaksi'],
        };
      }

      const esc = buildEscalationSummary(
        `Klaim garansi ${productLabel} dalam rentang 7 hari (${memory.session.purchaseTimeText}).`,
        rawInput,
        memory,
        'Verifikasi tanggal pembelian, bukti transaksi, dan penanganan klaim garansi 7 hari oleh Admin resmi.'
      );
      return {
        reply: `Karena pembelian sekitar **${memory.session.purchaseTimeText}** masih berada dalam rentang **garansi 7 hari (1 minggu)** untuk **${productLabel}**, ${call} dapat mengajukan verifikasi klaim garansi ke Admin resmi JOKI.IN (${JOKIIN_CORPORATE_INFO.adminActiveHours}).

Mohon siapkan **kode pesanan (SPCL...)**, **bukti pembayaran Mayar**, dan **detail kendala akun** saat menghubungi admin:
${formatAdminContacts()}`,
        escalation: esc,
        followUps: ['Cara cek kode pesanan', 'Jam operasional admin'],
      };
    }

    // Non-Gemini warranty inquiry: never apply 7-day warranty universally!
    return {
      reply:
        'Ketentuan garansi di JOKI.IN berbeda untuk setiap jenis produk dan **tidak berlaku 7 hari secara universal**. Untuk produk digital tertentu, garansi mengikuti durasi yang tertulis di kartu produk saat pembelian; sedangkan untuk layanan akademik/desain berlaku ketentuan revisi sesuai masing-masing layanan. Produk atau layanan apa yang sedang Kakak tanyakan?',
      escalation: null,
      followUps: ['Ketentuan revisi layanan reguler', 'Kendala produk Gemini'],
    };
  }

  // --- 7. Payment Inquiry (Scenario D: "udah bayar kok belum diproses") ---
  if (intent === 'payment_inquiry') {
    const alreadyPaidIssue =
      /sudah bayar|sudah transfer|belum diproses|belum masuk|belum berubah|gagal bayar|kendala bayar|pembayaran gagal/.test(
        normalized
      );
    if (alreadyPaidIssue) {
      const hasOrderId = Boolean(memory.session.orderCode);
      const esc = buildEscalationSummary(
        'Pelanggan melaporkan sudah membayar namun pesanan belum diproses.',
        rawInput,
        memory,
        'Verifikasi status pembayaran Mayar dan antrean pesanan oleh Admin resmi.'
      );
      const orderLine = hasOrderId
        ? `AETHER mencatat kode pesanan **${memory.session.orderCode}**, namun AETHER tidak memiliki akses langsung ke sistem transaksi untuk memverifikasi status lunasnya.`
        : 'Boleh informasikan nomor **Order ID** (awalan `NUG...` atau `SPCL...`) yang tertera saat checkout?';
      return {
        reply: `Mohon maaf atas ketidaknyamanannya, Kak. ${orderLine}

Sebagai langkah cepat dan aman:
1. Cek status pesanan terlebih dahulu melalui menu **Cek Pesanan / Pesanan Saya** di ${JOKIIN_CORPORATE_INFO.officialWebsite} (bisa tanpa login).
2. Jika pembayaran dilakukan di luar jam aktif admin (22.00 - 05.00 WIB), verifikasi antrean dilanjutkan mulai **05.00 WIB**.
3. Jika status di sistem belum berubah meski transaksi Mayar sudah berhasil, silakan kirimkan **Order ID** dan **bukti pembayaran** (tanpa OTP/PIN/CVV) ke Admin resmi JOKI.IN:
${formatAdminContacts()}`,
        escalation: esc,
        followUps: ['Cara cek status pesanan', 'Jam operasional admin'],
      };
    }

    if (/promo|diskon/.test(normalized)) {
      return {
        reply:
          'Kode promo hanya berlaku jika sedang tersedia di halaman checkout resmi JOKI.IN (bagian **Kode Promo -> Pakai Promo Yang Tersedia**). AETHER tidak dapat memberikan diskon tambahan di luar promo resmi yang aktif di sistem.',
        escalation: null,
        followUps: ['Cara checkout di website', 'Lihat daftar harga resmi'],
      };
    }

    if (/\bdp\b/.test(normalized)) {
      return {
        reply:
          'Pada alur checkout resmi website JOKI.IN, pembayaran dilakukan melalui gerbang pembayaran **Mayar** (E-Wallet, QRIS, Virtual Account, Retail, atau Agen Pembayaran) dan pesanan reguler masuk antrean setelah pembayaran tercatat **lunas**. Jika Kakak membutuhkan skema pembayaran khusus untuk layanan tertentu, silakan konfirmasi langsung dengan Admin resmi.',
        escalation: null,
        followUps: ['Cara checkout di website', 'Hubungi admin'],
      };
    }

    return {
      reply:
        'Pembayaran resmi di JOKI.IN diproses melalui **Mayar** dengan pilihan **E-Wallet, QRIS, Virtual Account, Retail, dan Agen Pembayaran**. Pesanan reguler masuk ke antrean pengerjaan setelah pembayaran tercatat lunas. JOKI.IN tidak pernah meminta nomor kartu, CVV, PIN, ataupun OTP.',
      escalation: null,
      followUps: ['Cara checkout tanpa login', 'Cara lacak status pesanan'],
    };
  }

  // --- 8. Order Tracking ---
  if (intent === 'order_tracking') {
    const code = memory.session.orderCode;
    const codeNote = code
      ? `Untuk kode pesanan **${code}**, AETHER tidak dapat membaca database pesanan secara langsung tanpa autentikasi resmi. `
      : '';
    return {
      reply: `${codeNote}${call} bisa memeriksa progres pesanan secara mandiri (tanpa login) di menu **Cek Pesanan / Pesanan Saya** pada ${JOKIIN_CORPORATE_INFO.officialWebsite} dengan memasukkan **Order ID** (awalan \`NUG...\` untuk reguler atau \`SPCL...\` untuk spesial).

Alur status resminya: **Pesanan Dibuat -> Pembayaran Dikonfirmasi -> Sedang Dikerjakan -> Pesanan Selesai -> Hasil Dikirim**. Jika status belum berubah atau ada kendala, silakan hubungi Admin resmi pada jam aktif **${JOKIIN_CORPORATE_INFO.adminActiveHours}**.`,
      escalation: null,
      followUps: ['Sudah bayar tapi belum diproses', 'Hubungi admin'],
    };
  }

  // --- 9. Refund / Cancellation ---
  if (intent === 'refund_cancellation') {
    const esc = buildEscalationSummary(
      'Permintaan pembatalan atau pengembalian dana (refund).',
      rawInput,
      memory,
      'Peninjauan progres pesanan dan keputusan pembatalan/refund oleh Admin resmi JOKI.IN.'
    );
    return {
      reply: `JOKI.IN tidak memproses pembatalan atau pengembalian dana (refund) secara otomatis melalui website, dan AETHER tidak berwenang menyetujui refund secara mandiri.

Silakan konfirmasi langsung kepada Admin resmi JOKI.IN (${JOKIIN_CORPORATE_INFO.adminActiveHours}) dengan menyertakan **Order ID** dan alasan pembatalan agar admin dapat memeriksa progres pesanan terlebih dahulu:
${formatAdminContacts()}`,
      escalation: esc,
      followUps: ['Ketentuan revisi layanan', 'Jam operasional admin'],
    };
  }

  // --- 10. Revision Inquiry ---
  if (intent === 'revision_inquiry') {
    if (activeService) {
      return {
        reply: `Untuk **${activeService.title}**, ketentuan revisi di katalog resmi adalah: **${activeService.revisionTerms}**.

Jika hasil belum sesuai detail pesanan awal, silakan hubungi Admin resmi dengan menyertakan **Order ID** dan catatan perbaikannya. Penambahan kebutuhan atau perubahan topik di luar brief awal perlu disepakati kembali bersama admin.`,
        escalation: null,
        followUps: ['Hubungi admin untuk revisi', 'Kebijakan refund'],
      };
    }
    return {
      reply: `Ketentuan revisi di JOKI.IN berbeda tergantung jenis layanannya:
- **Cek Turnitin:** Tidak ada revisi
- **Edit & Revisi Karya Ilmiah, Jasa Artikel:** Maksimal 1x revisi
- **Jasa Makalah:** Maksimal 2x revisi minor
- **Desain PPT, Desain Poster, Pembuatan CV, Bantuan Jurnal:** Maksimal 2x revisi
- **Bantuan Skripsi:** Sesuai kesepakatan

Untuk mengajukan revisi sesuai brief awal, silakan kirim **Order ID** beserta catatan perbaikannya ke Admin resmi JOKI.IN.`,
      escalation: null,
      followUps: ['Hubungi admin resmi', 'Cek status pesanan'],
    };
  }

  // --- 11. Complaint Handling (Section 12) ---
  if (intent === 'complaint') {
    const esc = buildEscalationSummary(
      'Keluhan pelanggan terkait layanan/pesanan.',
      rawInput,
      memory,
      'Investigasi keluhan oleh Admin resmi dan penentuan solusi sesuai kebijakan JOKI.IN.'
    );
    return {
      reply: `Mohon maaf atas kendala yang ${call} alami. AETHER ingin memastikan masalah ini ditangani dengan baik.

Agar Admin resmi JOKI.IN bisa segera memeriksa dan menindaklanjuti, mohon siapkan:
- **Nomor Order ID** (awalan \`NUG...\` atau \`SPCL...\`)
- **Ringkasan kendala** atau bagian yang belum sesuai dengan pesanan awal

Silakan kirimkan detail tersebut ke WhatsApp Admin resmi (${JOKIIN_CORPORATE_INFO.adminActiveHours}):
${formatAdminContacts()}`,
      escalation: esc,
      followUps: ['Ketentuan revisi', 'Kebijakan pembatalan & refund'],
    };
  }

  // --- 12. Price Inquiry (Section 9: ZERO invented prices, context-aware!) ---
  if (intent === 'price_inquiry') {
    // Scenario A turn 4: Customer asked "skripsi" -> "apa itu metodologi" -> "mahal ga"
    if (activeUnlisted && activeUnlisted in UNLISTED_ACADEMIC_SERVICES) {
      const info = UNLISTED_ACADEMIC_SERVICES[activeUnlisted];
      const skripsiContext =
        activeService?.id === 'skripsi'
          ? `Untuk paket penuh **Bantuan Skripsi** di katalog resmi tercantum **Rp16.000.000** (fokus pendampingan struktur, formatting, daftar isi, dan sitasi), sedangkan untuk kebutuhan spesifik **${info.label}** atau pendampingan parsial, tarifnya tidak tercantum terpisah di katalog publik sehingga perlu quotation langsung dari Admin resmi agar sesuai ruang lingkup yang dibutuhkan.`
          : `Untuk **${info.label}**, tarif spesifiknya belum tercantum di katalog publik JOKI.IN sehingga perlu dikonfirmasi langsung dengan Admin resmi setelah melihat detail kebutuhan dan tenggat waktunya.`;

      const esc = buildEscalationSummary(
        `Quotation khusus untuk ${info.label}.`,
        rawInput,
        memory,
        'Konfirmasi ketersediaan dan quotation resmi dari Admin JOKI.IN.'
      );
      return {
        reply: `${skripsiContext}

Supaya admin bisa memberi estimasi yang tepat (tanpa biaya yang tidak perlu), ${call} bisa kirimkan gambaran singkat kebutuhan dan target waktunya ke WhatsApp Admin resmi (${JOKIIN_CORPORATE_INFO.adminActiveHours}).`,
        escalation: esc,
        followUps: ['Hubungi admin untuk quotation', 'Lihat harga layanan katalog reguler'],
      };
    }

    if (activeService) {
      const budgetNote =
        memory.session.budgetIdr !== null
          ? `\n- **Catatan Budget ${call}:** Rp${memory.session.budgetIdr.toLocaleString('id-ID')} (silakan sesuaikan ruang lingkup atau konfirmasi dengan admin bila butuh penyesuaian).`
          : '';
      const volumeCalcNote =
        activeService.id === 'makalah' && memory.session.volumeText
          ? (() => {
              const m = memory.session.volumeText.match(/(\d+)/);
              const pages = m ? Number(m[1]) : 0;
              if (pages >= 10) {
                return `\n- **Acuan Katalog:** ${pages} lembar x Rp2.000/lembar (harga akhir mengikuti konfirmasi di checkout resmi).`;
              }
              if (pages > 0 && pages < 10) {
                return '\n- **Catatan Minimum:** Jasa Makalah memiliki ketentuan minimal pemesanan 10 lembar (Rp2.000/lembar).';
              }
              return '';
            })()
          : '';

      const dynamicNote =
        activeService.availabilityStatus === 'DYNAMIC_CHECK_REQUIRED'
          ? '\n- **Status Promo & Stok:** Bersifat dinamis, mohon cek banner Penawaran Spesial yang sedang aktif di website resmi.'
          : '';

      return {
        reply: `Berikut informasi harga resmi katalog untuk **${activeService.title}**:
- **Harga Katalog:** ${activeService.priceLabel}
- **Estimasi Waktu:** ${activeService.estimatedTime}
- **Ketentuan Revisi / Garansi:** ${activeService.revisionTerms}${volumeCalcNote}${budgetNote}${dynamicNote}

Jika ada kebutuhan khusus di luar deskripsi standar, estimasi akhirnya perlu dikonfirmasi bersama Admin resmi.`,
        escalation: null,
        followUps: ['Cara checkout layanan ini', 'Apakah ada ketentuan revisi?'],
      };
    }

    // General official pricelist (strictly verified catalog prices!)
    const regulerList = OFFICIAL_CATALOG_SERVICES.filter((s) => s.businessCategory === 'REGULER')
      .map((s) => `- **${s.title}** (${s.catalogGroup}): ${s.priceLabel} | Est. ${s.estimatedTime}`)
      .join('\n');

    return {
      reply: `Berikut daftar harga resmi katalog **REGULER** di ${JOKIIN_CORPORATE_INFO.officialWebsite}:
${regulerList}

Untuk produk **SPESIAL / DIGITAL** (seperti Gemini Pro 18 Bulan, harga dasar Rp50.000), harga promo dan stoknya mengikuti banner live di website. Layanan mana yang paling sesuai dengan kebutuhan ${call}?`,
      escalation: null,
      followUps: ['Cara order tanpa login', 'Cek Turnitin', 'Desain PPT'],
    };
  }

  // --- 13. Service Detail (Scenario A turn 2: "skripsi") ---
  if (intent === 'service_detail') {
    if (entities.serviceId === 'skripsi' && !entities.deadlineText && !entities.volumeText && rawInput.trim().split(/\s+/).length <= 3) {
      return {
        reply:
          'Kakak sedang membutuhkan konsultasi skripsi, bimbingan metodologi, atau bantuan memahami analisis datanya?',
        escalation: null,
        followUps: ['Apa itu metodologi?', 'Info Bantuan Skripsi resmi', 'Cek Turnitin'],
      };
    }

    if (activeUnlisted && activeUnlisted in UNLISTED_ACADEMIC_SERVICES && !entities.serviceId) {
      const info = UNLISTED_ACADEMIC_SERVICES[activeUnlisted];
      const esc = buildEscalationSummary(
        `Permintaan layanan di luar katalog publik: ${info.label}.`,
        rawInput,
        memory,
        'Konfirmasi ketersediaan dan quotation layanan oleh Admin resmi.'
      );
      return {
        reply: `${info.conceptExplanation}

${info.availabilityNote} Jika ${call} ingin mengecek ketersediaannya secara langsung, silakan hubungi Admin resmi JOKI.IN (${JOKIIN_CORPORATE_INFO.adminActiveHours}).`,
        escalation: esc,
        followUps: ['Hubungi admin resmi', 'Lihat katalog layanan yang tersedia'],
      };
    }

    if (activeService) {
      const urgentNote = entities.isUrgentDeadline
        ? '\n\n*Catatan Deadline Mendesak:* AETHER tidak dapat menjanjikan pengerjaan ekspres tanpa verifikasi kapasitas tim terlebih dahulu. Silakan konfirmasi ketersediaan slot ke Admin resmi sebelum checkout.'
        : '';
      return {
        reply: `**${activeService.title}** (${activeService.businessCategory} - ${activeService.catalogGroup}):
${activeService.summary}

- **Harga Resmi:** ${activeService.priceLabel}
- **Estimasi Pengerjaan:** ${activeService.estimatedTime}
- **Ketentuan Revisi/Garansi:** ${activeService.revisionTerms}
- **Tidak Termasuk:** ${activeService.notIncluded.length > 0 ? activeService.notIncluded.join(', ') : 'Mengikuti deskripsi produk'}${urgentNote}`,
        escalation: entities.isUrgentDeadline
          ? buildEscalationSummary(
              'Verifikasi kapasitas slot untuk deadline mendesak.',
              rawInput,
              memory,
              'Konfirmasi kapasitas pengerjaan cepat oleh Admin resmi.'
            )
          : null,
        followUps: ['Cara checkout layanan ini', 'Hubungi admin untuk konfirmasi slot'],
      };
    }
  }

  // --- 14. Availability Inquiry (Contextual: "bisa ga kak" during skripsi/service chat!) ---
  if (intent === 'availability_inquiry') {
    if (activeUnlisted && activeUnlisted in UNLISTED_ACADEMIC_SERVICES) {
      const info = UNLISTED_ACADEMIC_SERVICES[activeUnlisted];
      const esc = buildEscalationSummary(
        `Pengecekan ketersediaan ${info.label}.`,
        rawInput,
        memory,
        'Konfirmasi ketersediaan layanan dan slot pengerjaan oleh Admin resmi.'
      );
      return {
        reply: `Untuk **${info.label}**, ketersediaan slot dan estimasinya belum tercantum langsung di katalog publik sehingga perlu dikonfirmasi bersama Admin resmi JOKI.IN (${JOKIIN_CORPORATE_INFO.adminActiveHours}) sesuai detail kebutuhan dan deadlinenya.`,
        escalation: esc,
        followUps: ['Hubungi admin resmi', 'Lihat layanan reguler aktif'],
      };
    }

    if (activeService) {
      if (activeService.availabilityStatus === 'DYNAMIC_CHECK_REQUIRED') {
        return {
          reply: `Untuk **${activeService.title}** (kategori **SPESIAL / DIGITAL**), ketersediaan stok dan status promonya bersifat dinamis mengikuti banner live di ${JOKIIN_CORPORATE_INFO.officialWebsite}. Silakan cek langsung di halaman utama website atau konfirmasi ke Admin resmi sebelum memesan.`,
          escalation: null,
          followUps: ['Cara checkout produk spesial', 'Hubungi admin'],
        };
      }
      const urgentNote =
        entities.isUrgentDeadline || memory.session.deadlineText
          ? ` Untuk deadline **${entities.deadlineText ?? memory.session.deadlineText}**, pastikan konfirmasi kapasitas antrean dengan Admin resmi dulu ya agar tidak terburu-buru.`
          : '';
      return {
        reply: `Layanan **${activeService.title}** termasuk kategori **${activeService.businessCategory}** yang aktif di katalog resmi ${JOKIIN_CORPORATE_INFO.officialWebsite} (estimasi standar: **${activeService.estimatedTime}**).${urgentNote} ${
          activeService.id === 'skripsi'
            ? 'Sebagai catatan, Bantuan Skripsi fokus pada konsultasi, formatting, struktur, daftar isi, dan sitasi (bukan mengerjakan skripsi penuh atau SPSS).'
            : ''
        }`,
        escalation: null,
        followUps: ['Berapa harga resminya?', 'Cara checkout'],
      };
    }

    return {
      reply: `Layanan mana yang sedang ${call} cek ketersediaannya? JOKI.IN memiliki kategori **REGULER** (aktif di katalog utama), **SPESIAL** (stok & promo dinamis di banner live), dan **DIGITAL** (cek setelah login di portal produk digital).`,
      escalation: null,
      followUps: ['Lihat layanan reguler', 'Cek Penawaran Spesial'],
    };
  }

  // --- 15. Service Discovery (Categories REGULER / SPESIAL / DIGITAL) ---
  if (intent === 'service_discovery') {
    if (entities.businessCategory === 'DIGITAL') {
      return {
        reply: `Portal **Produk Digital** JOKI.IN berada di \`${JOKIIN_CORPORATE_INFO.officialWebsite}produk-digital/home/\` dan memerlukan login akun untuk melihat daftar item aktif terbaru. Pada katalog publik utama, produk digital yang pernah tampil di banner **Penawaran Spesial** adalah **Gemini Pro 18 Bulan** (status promo & stok dinamis, garansi akses 7 hari).`,
        escalation: null,
        followUps: ['Info garansi Gemini', 'Lihat layanan REGULER'],
      };
    }
    if (entities.businessCategory === 'SPESIAL') {
      return {
        reply: `Kategori **SPESIAL** (kode order awalan \`SPCL...\`) berisi penawaran edisi terbatas seperti **Gemini Pro 18 Bulan** dengan batas pembelian tertentu dan stok dinamis. Ketersediaannya mengikuti banner live di ${JOKIIN_CORPORATE_INFO.officialWebsite} dan dibayar terpisah dari keranjang REGULER.`,
        escalation: null,
        followUps: ['Cara checkout', 'Lihat layanan REGULER'],
      };
    }

    return {
      reply: `JOKI.IN memiliki tiga kategori layanan di ${JOKIIN_CORPORATE_INFO.officialWebsite}:
- **REGULER** (aktif di katalog utama): Jasa Makalah, Desain PPT, Desain Poster, Pembuatan CV, Edit & Revisi Karya Ilmiah (Proofreading), Bantuan Skripsi, Cek Turnitin, Jasa Artikel, dan Bantuan Jurnal.
- **SPESIAL** (dinamis): Penawaran terbatas seperti Gemini Pro 18 Bulan (cek banner live di website).
- **DIGITAL**: Portal produk digital di \`/produk-digital/home/\` (perlu login untuk melihat katalog aktif).

Kebutuhan apa yang sedang ${call} cari saat ini?`,
      escalation: null,
      followUps: ['Lihat daftar harga reguler', 'Cara order tanpa login', 'Cek Turnitin'],
    };
  }

  // --- 16. Checkout Guidance ---
  if (intent === 'checkout_guidance') {
    return {
      reply: `Pemesanan di ${JOKIIN_CORPORATE_INFO.officialWebsite} bisa dilakukan **tanpa login (Checkout sebagai Tamu)** maupun login Email/Google:
1. Pilih layanan -> klik **Checkout** atau **Tambah ke Keranjang** (keranjang **REGULER** dan **SPESIAL** dibayar terpisah).
2. Isi **Detail Tugas**: Judul Tugas, Deadline (minimal tanggal WIB berjalan), dan Catatan pengerjaan.
3. Lampirkan file (opsional): unggah langsung maksimal **10 file** (total maks. **50 MB**, format PDF/DOC/DOCX/ZIP/JPG/PNG) atau tempel tautan **Google Drive** dengan izin *"Anyone with the link"*.
4. Masukkan Kode Promo (jika tersedia) -> pilih metode pembayaran **Mayar** (E-Wallet, QRIS, VA, Retail, Agen).
5. Lengkapi kontak: Nama Lengkap, NIM (opsional), WhatsApp aktif (\`+62\`/\`+60\` tanpa angka 0 di depan), dan Gmail aktif.`,
      escalation: null,
      followUps: ['Metode pembayaran Mayar', 'Cara cek status pesanan'],
    };
  }

  // --- 17. Security / Trust / Privacy ---
  if (intent === 'security_trust_privacy') {
    return {
      reply: `Komitmen keamanan dan privasi **JOKI.IN** sesuai Kebijakan Privasi resmi (${JOKIIN_CORPORATE_INFO.officialWebsite}privacy):
- **Lampiran Privat:** File tugas yang diunggah disimpan di penyimpanan privat **Cloudflare R2** dan hanya dapat diakses admin terautentikasi untuk pengerjaan tugas.
- **Data Terlindungi:** Data pesanan di Supabase dibatasi sesuai kepemilikan akun dan hak akses admin. Login Google tidak mengakses kotak masuk Gmail maupun Google Drive pribadi.
- **Pembayaran Resmi:** Diproses via **Mayar** tanpa menyimpan nomor kartu, CVV, atau PIN.
- **Penghapusan Data:** Bisa diajukan melalui Admin resmi (05.00 - 22.00 WIB) dengan menyertakan kode pesanan dan Gmail terdaftar.`,
      escalation: null,
      followUps: ['Cara checkout aman', 'Hubungi admin resmi'],
    };
  }

  // --- 18. Operating Hours ---
  if (intent === 'operating_hours') {
    return {
      reply: `Website ${JOKIIN_CORPORATE_INFO.officialWebsite} menerima pemesanan **24 jam**. Jam aktif Admin manusia adalah **${JOKIIN_CORPORATE_INFO.adminActiveHours}** (Asia/Jakarta). ${JOKIIN_CORPORATE_INFO.afterHoursNote}`,
      escalation: null,
      followUps: ['Hubungi admin via WhatsApp', 'Cara order sekarang'],
    };
  }

  // --- 19. Requirement Detail (mid-consultation with deadline/volume/notes) ---
  if (intent === 'requirement_detail') {
    const parts: string[] = [];
    if (activeService) parts.push(`Layanan: **${activeService.title}** (${activeService.priceLabel})`);
    else if (activeUnlisted && activeUnlisted in UNLISTED_ACADEMIC_SERVICES) {
      parts.push(`Topik: **${UNLISTED_ACADEMIC_SERVICES[activeUnlisted].label}** (perlu konfirmasi tarif admin)`);
    }
    if (memory.session.volumeText) parts.push(`Volume: **${memory.session.volumeText}**`);
    if (memory.session.deadlineText) parts.push(`Deadline: **${memory.session.deadlineText}**`);
    if (memory.session.budgetIdr !== null) {
      parts.push(`Budget: **Rp${memory.session.budgetIdr.toLocaleString('id-ID')}**`);
    }

    if (parts.length > 0) {
      const urgentCheck = entities.isUrgentDeadline
        ? ' Karena tenggat waktunya cukup mendesak, sebaiknya konfirmasi kapasitas pengerjaan terlebih dahulu dengan Admin resmi sebelum checkout.'
        : ' Jika sudah sesuai, Kakak bisa langsung lanjut melalui formulir checkout di website resmi atau tanyakan detail lain yang masih belum jelas.';
      const needEsc = entities.isUrgentDeadline || Boolean(activeUnlisted && !activeService);
      return {
        reply: `Ringkasan kebutuhan sementara: ${parts.join(' | ')}.${urgentCheck}`,
        escalation: needEsc
          ? buildEscalationSummary(
              'Konfirmasi kapasitas deadline mendesak atau quotation khusus.',
              rawInput,
              memory,
              'Verifikasi slot pengerjaan dan estimasi oleh Admin resmi.'
            )
          : null,
        followUps: ['Cara checkout di website', 'Hubungi admin untuk konfirmasi'],
      };
    }
  }

  // --- 20. Gratitude / Closing ---
  if (intent === 'gratitude_closing') {
    return {
      reply: formal
        ? 'Sama-sama. Jika ada hal lain yang ingin ditanyakan terkait layanan JOKI.IN, silakan hubungi kembali kapan saja.'
        : 'Sama-sama, Kak! Kalau nanti ada yang mau ditanyakan lagi seputar layanan JOKI.IN, langsung chat saja ya.',
      escalation: null,
      followUps: ['Lihat layanan JOKI.IN', 'Cek status pesanan'],
    };
  }

  // --- 21. Small Talk ---
  if (intent === 'small_talk') {
    const sal = pickToneSalutation(tone, memory.session.customerName, greeted);
    if (/capek|stres|pusing|ngantuk|tidur/.test(normalized)) {
      return {
        reply: `${sal}Kedengarannya lagi lumayan lelah ya, Kak. Istirahat sebentar dulu supaya pikiran lebih segar. Nanti kalau butuh bantuan merapikan dokumen, cek Turnitin, atau konsultasi tugas di JOKI.IN, AETHER siap bantu di sini.`,
        escalation: null,
        followUps: ['Info Edit & Revisi Dokumen', 'Info Cek Turnitin'],
      };
    }
    if (/makan|lapar/.test(normalized)) {
      return {
        reply: `${sal}Selamat makan ya, Kak! Jangan lupa minum air putih yang cukup. Nanti kalau sudah santai dan butuh info layanan JOKI.IN, tinggal chat lagi saja.`,
        escalation: null,
        followUps: ['Lihat layanan JOKI.IN'],
      };
    }
    return {
      reply: `${sal}Kabar baik, Kak! AETHER selalu siap membantu kalau ada pertanyaan tentang layanan, harga resmi, atau pesanan di JOKI.IN.`,
      escalation: null,
      followUps: ['Lihat layanan JOKI.IN', 'Cara order'],
    };
  }

  // --- 22. Out of Domain ---
  if (intent === 'out_of_domain') {
    return {
      reply:
        'Pertanyaan tersebut berada di luar cakupan layanan Customer Service JOKI.IN. AETHER fokus membantu informasi layanan akademik/desain/digital, harga katalog resmi, panduan checkout, pengecekan pesanan, serta kebijakan revisi dan garansi di JOKI.IN. Ada kebutuhan terkait JOKI.IN yang bisa AETHER bantu?',
      escalation: null,
      followUps: ['Lihat layanan resmi JOKI.IN', 'Hubungi admin manusia'],
    };
  }

  // --- Fallback using retrieved official knowledge if available ---
  if (hits.length > 0 && hits[0].score >= 1.2) {
    return {
      reply: `Berdasarkan informasi resmi **${hits[0].doc.title}**: ${hits[0].doc.content}`,
      escalation: null,
      followUps: ['Cara checkout', 'Hubungi admin'],
    };
  }

  // Low-confidence clarification (1 concise question, no hallucination)
  const secondaryHint = secondaryIntents.length > 0 ? ` (${secondaryIntents[0]})` : '';
  void secondaryHint;
  return {
    reply: `Supaya AETHER tidak salah paham, boleh jelaskan sedikit apakah ${call} sedang menanyakan layanan tertentu, estimasi harga, atau kendala pesanan di JOKI.IN?`,
    escalation: null,
    followUps: ['Lihat daftar layanan resmi', 'Cek status pesanan', 'Hubungi admin manusia'],
  };
}

/**
 * Full 11-Stage AETHER AI V4 Intelligent Response Pipeline for JOKI.IN Customer Service.
 * Strictly isolated per sessionId; read-only; zero fabricated prices/policies.
 */
export function processJokiinMessage(
  rawUserMessage: string,
  sessionId: string,
  store: IsolatedSessionStore = defaultJokiinSessionStore
): AetherV4Response {
  const startMs = performance.now();

  // Stage 1: Input normalization
  const { raw, normalized, tokens } = normalizeCustomerInput(rawUserMessage);

  // Stage 2: Context retrieval (isolated per-customer session)
  const prevMemory = store.getOrCreate(sessionId);

  // Stage 3: Threat, Entity, Sentiment/Tone, and Intent detection
  const threat = detectSecurityThreats(raw, normalized, tokens);
  const entities = extractEntities(raw, normalized, tokens);
  const { sentiment, tone } = detectSentimentAndTone(raw, normalized, tokens, entities);
  const classification = classifyIntent(raw, normalized, tokens, entities, prevMemory, threat);

  // Stage 4: Conversation memory & state update
  const updatedMemory = updateMemoryBeforeGeneration(prevMemory, raw, classification.primary, entities);

  // Stage 5: Relevant knowledge retrieval (Hybrid BM25 + Semantic 3-gram + Metadata + Context)
  const categoryFilter = getCategoryFilterForIntent(classification.primary);
  const retrievalQuery = [
    normalized,
    updatedMemory.session.interestedServiceId ?? '',
    updatedMemory.session.unlistedServiceTopic ?? '',
    updatedMemory.shortTerm.activeTopic ?? '',
  ]
    .filter(Boolean)
    .join(' ');
  const hits = jokiinRetriever.retrieve(retrievalQuery, updatedMemory, {
    topK: 4,
    categories: categoryFilter,
    serviceIdHint: updatedMemory.session.interestedServiceId,
  });

  // Stage 6 & 7 & 8: Policy-aware Response Planning & Natural Language Generation
  const planned = generateNaturalResponse(
    raw,
    normalized,
    classification.primary,
    classification.secondary,
    classification.confidence,
    tone,
    entities,
    updatedMemory,
    hits
  );

  // Stage 9: Factual consistency & business policy validation
  const policyValidation = validateResponseAgainstPolicy(
    planned.reply,
    updatedMemory,
    hits.map((h) => h.doc)
  );

  // Stage 10 & 11: Confidence assessment & Escalation trigger
  let escalation = planned.escalation;
  if (!escalation && (policyValidation.policyConflictDetected || (!policyValidation.passed && !threat.blocked))) {
    escalation = buildEscalationSummary(
      policyValidation.policyConflictDetected
        ? 'Terdeteksi konflik versi kebijakan di knowledge base.'
        : 'Respons membutuhkan verifikasi langsung oleh Admin manusia.',
      raw,
      updatedMemory,
      'Verifikasi kebijakan resmi dan tindak lanjut langsung oleh Admin JOKI.IN.'
    );
  }

  const nextState = transitionConversationState(
    updatedMemory.state,
    classification.primary,
    entities,
    Boolean(escalation)
  );

  const finalMemory = recordAssistantTurn(
    updatedMemory,
    policyValidation.sanitizedReply,
    nextState,
    Boolean(escalation),
    escalation?.reason ?? null
  );
  store.save(finalMemory);

  const latencyMs = Number(Math.max(0.05, performance.now() - startMs).toFixed(2));

  return {
    reply: policyValidation.sanitizedReply,
    intent: classification.primary,
    secondaryIntents: classification.secondary,
    confidence: classification.confidence,
    state: nextState,
    sentiment,
    tone,
    entities,
    retrievedDocIds: hits.map((h) => h.doc.id),
    policyValidation,
    escalation,
    followUps: planned.followUps,
    latencyMs,
    memorySnapshot: finalMemory,
  };
}
