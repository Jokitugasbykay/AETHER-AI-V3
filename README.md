# AETHER AI V5.9

**On-Device CS JOKI.IN + Quantitative Trading Intelligence Assistant (Rust/WASM + 110M Q4 Worker)**

AETHER AI V5.9 adalah asisten cerdas berbasis peramban (web) mandiri dengan dua mode terisolasi (`CS JOKI.IN` dan `Jurnal Trading`). Mode CS JOKI.IN menggabungkan L1-L2 jalur cepat deterministik (katalog resmi, security & OOD gate, memori percakapan 20-giliran), model Genesis 110M Q4 (`~53 MB`, dimuat di Web Worker agar UI tetap lancar), serta L4 Output Guard untuk mencegah halusinasi harga maupun kebocoran lintas domain.

---

## Arsitektur & Prinsip Desain

1. **Standalone & Terisolasi Penuh**
   - Tidak memiliki keterikatan atau ketergantungan pada repository Journaling Trade maupun proyek desktop AETHER Phase 2 lama.
   - Tidak memerlukan server Python, backend Flask/FastAPI, atau service Ollama lokal.

2. **Pemisahan Logika Kuantitatif vs Inferensi AI**
   - **Deterministic Engine (`src/analytics/engine.ts`)**: Menghitung metrik trading (Win Rate, Gross Profit/Loss, Net PnL, Profit Factor, Expectancy, Max Drawdown, Streaks, dan Sesi) dengan presisi matematis tanpa toleransi kesalahan pembulatan intermediate.
   - **AI Reasoning Engine (`src/llm/engine.ts`)**: Model WebLLM (misalnya Qwen 2.5 1.5B) hanya menerima metrik precomputed yang disuntikkan ke dalam system prompt dengan guardrail ketat agar model tidak mengarang atau menghalusi angka baru.

3. **Privasi & Keamanan Maksimal**
   - **Zero Broker Connection**: Tidak ada API broker, token autentikasi, atau perintah eksekusi order live.
   - **Synthetic Dataset**: Menggunakan dataset simulasi fiktif (20 transaksi standar) untuk benchmarking dan kalibrasi.
   - **Opt-in Model Download**: Bobot model AI (~390 MB - ~980 MB) **hanya** diunduh ke browser Cache API setelah konfirmasi eksplisit dari pengguna.
   - **Deterministic & Hybrid Runtime (`src/aether/v59Bridge.ts` + `src/aether/v59Worker.ts`)**: Jalur CS JOKI.IN deterministik L1-L4 (memori multi-turn, tarif katalog, dan aturan WASM V5.3) berjalan instan tanpa membebani UI, sementara model Genesis 110M Q4 disiapkan di Web Worker untuk pertanyaan terbuka/fallback dan perangkat tanpa WebGPU.

---

## Struktur Folder Proyek

```
AETHER-AI-V3/
├── .github/workflows/
│   └── deploy-gh-pages.yml     # Konfigurasi otomatisasi GitHub Pages (opsional)
├── public/
│   └── .nojekyll               # Kompatibilitas direktori statis GitHub Pages
├── src/
│   ├── analytics/
│   │   ├── engine.ts           # Mesin kalkulasi statistik deterministik
│   │   └── engine.test.ts      # Unit test Vitest untuk metrik trading
│   ├── components/
│   │   ├── AnalyticsOverview.tsx  # Dashboard visual metrik, kurva ekuitas SVG
│   │   ├── ChatInterface.tsx      # Antarmuka cockpit chat & streaming prompt
│   │   ├── Header.tsx             # Navigasi & indikator status hardware/model
│   │   ├── ModelConsentModal.tsx  # Modal izin unduh bobot WebLLM
│   │   ├── SettingsModal.tsx      # Manajemen model, storage, dan consent
│   │   ├── TradeListModal.tsx     # Tabel data simulasi 20 transaksi
│   │   └── WebGPUStatusBanner.tsx # Banner deteksi WebGPU hardware
│   ├── data/
│   │   ├── syntheticTrades.ts     # Dataset transaksi simulasi fiktif
│   │   └── syntheticTrades.test.ts # Verifikasi benchmark dataset
│   ├── llm/
│   │   ├── engine.ts           # Wrapper WebLLM, streaming & cancel handler
│   │   ├── engine.test.ts      # Pengujian guardrail & batasan privasi
│   │   ├── fallback.ts         # Mesin wawasan deterministik tanpa LLM
│   │   ├── models.ts           # Katalog model terverifikasi (Qwen, SmolLM, Llama)
│   │   └── webgpu.ts           # Modul deteksi kemampuan WebGPU browser
│   ├── storage/
│   │   └── localStorage.ts     # Wrapper persistensi lokal chat & konfigurasi
│   ├── types/
│   │   ├── llm.ts              # Interface status, progress, dan pesan LLM
│   │   └── trade.ts            # Schema domain trade, sesi, dan metrik
│   ├── App.tsx                 # Root dashboard state orchestrator
│   ├── index.css               # Tema cockpit trading gelap & modern
│   └── main.tsx                # Entrypoint aplikasi React 19
├── index.html                  # Dokumen root web
├── package.json                # Skrip build & dependensi
├── tsconfig.json               # Konfigurasi TypeScript
└── vite.config.ts              # Konfigurasi Vite & Vitest (base: './')
```

---

## Perintah Pengembangan & Pengujian

### 1. Menjalankan Server Pengembangan Lokal
```bash
npm run dev
```
Akses di `http://localhost:5173`.

### 2. Menjalankan Unit Tests (Vitest)
```bash
npm run test
```
Memvalidasi formula matematis, drawdown sequence, benchmarking dataset, dan batasan privasi.

### 3. Menjalankan Pemeriksaan Tipe (TypeScript)
```bash
npm run typecheck
```

### 4. Membangun Bundle Produksi Statis
```bash
npm run build
```
Hasil build berada di direktori `dist/` dengan konfigurasi jalur relatif (`base: './'`), siap dihosting di penyedia web statis seperti GitHub Pages tanpa memerlukan backend server.

---

## Catatan Mengenai GitHub Pages
- GitHub Pages adalah layanan hosting publik. Setiap kode atau berkas yang di-push ke repositori publik dapat diakses secara terbuka.
- Tidak ada data pribadi atau rekaman transaksi riil yang disertakan di repositori ini.
- Push atau deployment ke repositori remote **belum dilakukan** dan menunggu persetujuan eksplisit.
