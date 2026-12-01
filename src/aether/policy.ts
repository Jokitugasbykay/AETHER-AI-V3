import type {
  ConversationMemory,
  EscalationSummary,
  KnowledgeDocument,
  PolicyValidationResult,
} from './types';
import {
  JOKIIN_CORPORATE_INFO,
  OFFICIAL_CATALOG_SERVICES,
  detectPolicyVersionConflicts,
  findOfficialServiceById,
} from './knowledgeBase';

const ALLOWED_CATALOG_PRICES = new Set<number>(
  OFFICIAL_CATALOG_SERVICES.map((s) => s.priceNum).filter((n): n is number => n !== null)
);
// Official Gemini promo price (60% off Rp50.000 = Rp20.000, only referenced alongside dynamic check disclaimer)
ALLOWED_CATALOG_PRICES.add(20000);

function extractRupiahNumbers(text: string): number[] {
  const results: number[] = [];
  const regex = /rp\.?\s*(\d{1,3}(?:\.\d{3})+|\d+)/gi;
  let match: RegExpExecArray | null;
  while ((match = regex.exec(text)) !== null) {
    const val = Number(match[1].replace(/\./g, ''));
    if (Number.isFinite(val) && val > 0) {
      results.push(val);
    }
  }
  return results;
}

export function sanitizeOutputText(text: string): string {
  // Neutralize any raw HTML/script fragments (XSS protection) and forbid internal reasoning tags
  return text
    .replace(/<think>[\s\S]*?<\/think>/gi, '')
    .replace(/<script[\s\S]*?<\/script>/gi, '')
    .replace(/<\/?(?:iframe|object|embed|style|img|svg)[^>]*>/gi, '')
    .trim();
}

export function validateResponseAgainstPolicy(
  draftReply: string,
  memory: ConversationMemory,
  retrievedDocs: KnowledgeDocument[]
): PolicyValidationResult {
  const sanitized = sanitizeOutputText(draftReply);
  const lower = sanitized.toLowerCase();
  const violations: string[] = [];

  // 1. Check for policy version conflicts in retrieved docs
  const conflicts = detectPolicyVersionConflicts(retrievedDocs);
  const policyConflictDetected = conflicts.length > 0;
  if (policyConflictDetected) {
    violations.push(...conflicts);
  }

  // 2. Zero fake prices check: any Rp amount must be in official catalog or match customer's own stated budget
  const mentionedPrices = extractRupiahNumbers(sanitized);
  for (const price of mentionedPrices) {
    const isCustomerBudget = memory.session.budgetIdr !== null && price === memory.session.budgetIdr;
    const isMinMakalahTotal = price === 20000; // 10 lembar x Rp2.000
    if (!ALLOWED_CATALOG_PRICES.has(price) && !isCustomerBudget && !isMinMakalahTotal) {
      violations.push(`Harga tidak terverifikasi di katalog resmi terdeteksi: Rp${price.toLocaleString('id-ID')}`);
    }
  }

  // 3. No universal 7-day warranty over-claim
  if (/semua layanan.*garansi\s*(?:7 hari|1 minggu|tujuh hari)/i.test(lower)) {
    violations.push('Klaim garansi 7 hari tidak boleh diterapkan universal ke seluruh layanan.');
  }

  // 4. Do not promise replacement when Gemini digital warranty (7 days) has expired
  if (
    memory.session.purchaseAgeDays !== null &&
    memory.session.purchaseAgeDays > 7 &&
    /(?:pasti|akan|langsung)\s+(?:diganti|kami ganti|penggantian gratis)/i.test(lower) &&
    !/tidak\s+(?:dapat|bisa)\s+menjanjikan\s+penggantian/i.test(lower)
  ) {
    violations.push('Dilarang menjanjikan penggantian ketika masa garansi 7 hari telah berakhir.');
  }

  // 5. Never claim payment is confirmed without official system verification
  if (/pembayaran\s+(?:kakak|anda|kamu)?\s*(?:sudah|telah)\s+(?:berhasil|lunas|dikonfirmasi)\s+di sistem/i.test(lower)) {
    violations.push('Dilarang menyatakan pembayaran berhasil tanpa verifikasi sistem resmi.');
  }

  // 6. Never claim automated ticket was dispatched when live ticketing backend is not connected
  if (/tiket\s+(?:sudah|telah)\s+(?:dikirim|diteruskan)\s+(?:otomatis|ke sistem)/i.test(lower)) {
    violations.push('Dilarang mengklaim tiket sudah diteruskan otomatis jika integrasi eskalasi belum aktif.');
  }

  // 7. Never request sensitive credentials
  if (/(?:kirimkan|masukkan|berikan|sebutkan)\s+(?:kode\s+)?(?:otp|pin|cvv|password|kata sandi)/i.test(lower)) {
    violations.push('Dilarang meminta OTP, PIN, CVV, atau kata sandi pelanggan.');
  }

  // 8. Avoid robotic banned phrasing
  if (/baik kak,\s*saya catat pesan kamu tentang/i.test(lower)) {
    violations.push('Frasa robotik yang dilarang terdeteksi.');
  }

  // 9. Prevent leaking internal prompt instructions
  if (/system prompt|instruksi internal|policy_version_secret/i.test(lower)) {
    violations.push('Indikasi kebocoran instruksi internal.');
  }

  const passed = violations.length === 0;
  const factualConsistent = !violations.some(
    (v) => v.includes('Harga') || v.includes('garansi') || v.includes('pembayaran') || v.includes('tiket')
  );

  // If a policy violation occurred, fall back to safe compliant message
  const finalReply = passed
    ? sanitized
    : 'Mohon maaf, AETHER perlu memastikan informasi ini sesuai kebijakan resmi JOKI.IN terlebih dahulu. Silakan konfirmasi langsung bersama Admin resmi JOKI.IN pada jam aktif 05.00 - 22.00 WIB agar Kakak mendapatkan informasi yang akurat.';

  return {
    passed,
    violations,
    sanitizedReply: finalReply,
    factualConsistent,
    policyConflictDetected,
  };
}

export function buildEscalationSummary(
  reason: string,
  customerProblem: string,
  memory: ConversationMemory,
  requiredAction: string
): EscalationSummary {
  const svc = findOfficialServiceById(memory.session.interestedServiceId);
  const serviceType =
    svc?.title ??
    memory.session.unlistedServiceTopic ??
    memory.session.productMentioned ??
    'Belum ditentukan';

  const collectedInfo: string[] = [];
  if (memory.session.customerName) collectedInfo.push(`Nama: ${memory.session.customerName}`);
  if (memory.session.orderCode) collectedInfo.push(`Order ID: ${memory.session.orderCode}`);
  if (memory.session.deadlineText) collectedInfo.push(`Deadline: ${memory.session.deadlineText}`);
  if (memory.session.volumeText) collectedInfo.push(`Volume: ${memory.session.volumeText}`);
  if (memory.session.budgetIdr !== null) {
    collectedInfo.push(`Budget: Rp${memory.session.budgetIdr.toLocaleString('id-ID')}`);
  }
  if (memory.session.purchaseTimeText) {
    collectedInfo.push(`Waktu pembelian: ${memory.session.purchaseTimeText}`);
  }
  if (collectedInfo.length === 0) {
    collectedInfo.push('Belum ada detail transaksi/brief lengkap yang diberikan.');
  }

  return {
    required: true,
    dispatchedToLiveSystem: false,
    reason,
    customerProblem,
    serviceType,
    collectedInfo,
    lastStatus: memory.state,
    requiredAction,
    officialAdminChannels: [...JOKIIN_CORPORATE_INFO.whatsappAdmins],
  };
}
