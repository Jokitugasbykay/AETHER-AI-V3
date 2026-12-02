# AETHER V5.8 - INDEPENDENT RECOVERY AUDIT (HYDROGEN)

- **Auditor**: Hydrogen (Principal AI Research Auditor, Senior ML Systems Engineer, Independent Code Auditor)
- **Audit Date**: 2026-12-03
- **Repository**: `AETHER-AI-V3` (`D:\Codex\2026-12-02\ha\work\AETHER-AI-V3`)
- **Active Branch**: `aether-v5.8` (HEAD at `decf6bc`, inherited from `origin/aether-v5.7`)
- **Preserved Checkpoints**: V5.4 (`2a20190`), V5.5 (`a75c117`), V5.6 Neon (`fe2095c`), V5.7 Sol (`decf6bc`), plus Sol V5.6 recovery (`f02d9b0`)

---

## 1. Executive Summary

Sol (Codex) lost model access mid-way through AETHER V5.8 after completing initial contextual/pragmatic code edits, running four quick training experiments (`5m`, `10m`, `20m`, `compatible`), compiling `aether.wasm` (`851,959` bytes), and executing native/WASM/browser probes into `D:\Codex\2026-12-02\ha\work\v58\`.

**Key Audit Conclusions**:
1. **Uncommitted Work Is Intact**: All of Sol's V5.8 code edits (`contextual.rs`, `lib.rs`, `aether-linguistics/src/lib.rs`, `v56_train.py`, `v53Bridge.ts`, `v58_prepare.py`, `v58_dialogue.py`, `v58_browser.mjs`) and `public/wasm/research-v58/` binaries are present on disk, uncommitted on branch `aether-v5.8`.
2. **All 3 Scaling Experiments (`5m`, `10m`, `20m`) Are Severely Undertrained & Non-Viable**: Trained for only `60` LM steps (`20,617` pretrain tokens) + `200` SFT steps (`48,537` instruction tokens) after vocabulary-piece embedding transfer from V5.5 (`1536` -> `2048`, `1,135` piece matches). Validation dialogue PPL remained `62.32` (`5m`), `50.53` (`10m`), and `39.16` (`20m`), and `20m` INT8 (`19.90 MB`) exceeds the `< 15 MB` active payload limit.
3. **`v58-compatible` (`5.49M`, `110` SFT steps) Shows Regression vs V5.6**: While native dialogue PPL is `2.188` (`v58-compatible-q8.gen`), WASM alignment acceptance dropped from `10/11` (V5.6 `5m-v56-expC-notchr-q8`) to `6/11`, diagnostics SLM acceptance dropped from `3/6` to `1/6` (e.g. `decimal` drifted into `"Biaya resmi CAP adalah AMT..."`), multi-domain SLM acceptance dropped from `8/18` to `4/18`, and `611/2,217` SFT rows (`27.6%`) plus `11/90` validation dialogue rows were silently skipped due to `context=160` overflow.
4. **No V5.8 Documentation, Manifest, or Commit Exists Yet**: No V5.8 report, SHA-256 manifest, or local V5.8 commit was created before Sol's disconnection.

---

## 2. Kondisi Git dan Workspace

- **Branch Aktif**: `aether-v5.8` (lokal, belum di-push ke `origin`), menunjuk ke `decf6bc` (`origin/aether-v5.7`).
- **Riwayat Commit Terkait**:
  - `decf6bc` (`HEAD -> aether-v5.8, origin/aether-v5.7, aether-v5.7`): V5.7 Sol compositional research
  - `fe2095c` (`origin/aether-v5.6, aether-v5.6`): V5.6 Neon candidate freeze & manifest
  - `f02d9b0`: Sol V5.6 recovery checkpoint
  - `a75c117` (`aether-v5.5`): V5.5 Genesis
  - `2a20190` (`origin/aether-v5.4, aether-v5.4`): V5.4 Phase 2
- **Perubahan Tracked (Uncommitted)**:
  - `rust/aether-v5/crates/aether-cognition/src/lib.rs` (`+19/-2`): `ENGINE_VERSION = "5.8.0"`, memanggil `contextual::refine(...)`, menambah `genesis_rejection_reason`.
  - `rust/aether-v5/crates/aether-linguistics/src/lib.rs` (`+15/-0`): deteksi sapaan satu kata (`shalom` dan `assalamualaikum` dengan pengulangan huruf).
  - `rust/aether-v5/research/genesis/v56_train.py` (`+5/-0`): logging `optimizationTokens` (`pretrain`, `instruction`, `replay`).
  - `src/aether/v53Bridge.ts` (`+18/-2`): mode dev `?aetherResearch=v58` memuat `public/wasm/research-v58/{aether.wasm, encoder.aeth, genesis.gen}`.
  - `package-lock.json` (`+2302/-2302` diff): perubahan lokal dari `npm install` (bukan bagian riset V5.8).
- **File Untracked di Repo**:
  - `rust/aether-v5/crates/aether-cognition/src/contextual.rs` (97 baris): `R58_ACCEPT_OFFER`, `R58_MISSING_SERVICE`, `R58_METHOD_SCOPE`, `R58_UNRESOLVED_MENTION`.
  - `rust/aether-v5/research/genesis/v58_prepare.py` (39 baris): transfer bobot V5.5 (`1536` vocab) ke `2048` vocab.
  - `rust/aether-v5/research/genesis/v58_dialogue.py` (61 baris): menambah 15 baris authored SFT (5 famili x 3 contoh).
  - `rust/aether-v5/research/genesis/v58_browser.mjs` (56 baris): harness Playwright uji 10 percakapan x 3 budget (`fast`, `standard`, `deep`) = 60 baris per run.
  - `public/wasm/research-v58/{aether.wasm (851,959 B), encoder.aeth (2,359,944 B), genesis.gen (5,571,281 B)}`.
  - `rust/aether-v5/docs/CS_JOKIIN_50_CUSTOMER_TEST.md`: artefak uji CS non-V5.8 sebelumnya.

---

## 3. Rekonstruksi Timeline Pengerjaan Sol (2026-12-02)

Berdasarkan timestamp file di `D:\Codex\2026-12-02\ha\work\v58\` dan `public\wasm\research-v58\`:
1. **18:56 - 18:59**: `v58_prepare.py` mentransfer bobot historis V5.5 (`5m`, `10m`, `20m`) ke tokenizer 2048 (`seed: 5801`), menghasilkan `dataset/{5m,10m,20m}-transferred.pt` dan base checkpoint.
2. **18:58 - 19:09**: Training paralel singkat 3 skala (`pre=60`, `sft=200`): `5m` selesai `19:01`, `10m` selesai `19:04`, `20m` selesai `19:09`.
3. **19:05**: `baseline-browser.json` dijalankan pada `http://localhost:5173/` (`aether_v53.wasm`, `0` SLM).
4. **19:08**: `v58_dialogue.py` membuat dataset `dialogue/` (+15 baris authored).
5. **19:08 - 19:09**: `v58-compatible` (`5.49M`, `pre=0`, `sft=110`, `seed: 5802`) dilatih 64,6 detik dan diekspor ke `q8.gen` / `q4.gen`.
6. **19:09 - 19:10**: `verifier.json` (76 kasus) dan `runtime-control-browser.json` (`genesis.gen` Q4 `2,826,961` B) dijalankan.
7. **19:12 - 19:16**: `aether.wasm` (`851,959` B) dan `genesis.gen` (`5,571,281` B Q8) disalin ke `public/wasm/research-v58/`, lalu dijalankan `native-{5m,10m,20m}-q4.json`, `native-compatible-q8.json`, `candidate-browser.json`, dan `candidate-wasm.json`. Sesi Sol terputus tepat setelah `native-20m-q4.json` selesai (`19:16:54`).

---

## 4. Klasifikasi Status Fase V5.8

| Fase / Komponen V5.8 | Status | Bukti & Catatan Audit |
| --- | --- | --- |
| Runtime integrity & browser bridge (`v53Bridge.ts`) | **COMPLETE** | `?aetherResearch=v58` memuat `aether.wasm`, `encoder.aeth`, `genesis.gen` dengan status HTTP 200 di `candidate-browser.json`. |
| Contextual & Pragmatic Intelligence (`contextual.rs`, `aether-linguistics`) | **PARTIAL** | Menambah 4 aturan (`R58_ACCEPT_OFFER`, `R58_MISSING_SERVICE`, `R58_METHOD_SCOPE`, `R58_UNRESOLVED_MENTION`) dan sapaan `shalom`/`assalamualaikum`, tetapi belum memakai generasi neural untuk klarifikasi/referensi umum. |
| Cognitive root cause analysis & Thinking Engine V6 | **NOT STARTED** | Tidak ada dokumen RCA V5.8 maupun perubahan pada `aether-reasoning` (Thinking Engine masih versi V5.7). |
| Scaling experiments `5m`, `10m`, `20m` | **FAILED** | Hanya dilatih `60` LM + `200` SFT steps; dialogue PPL `62.32`, `50.53`, `39.16` (native Q4 PPL `59.25`, `47.83`, `37.27`); `20m` Q8 `19.90 MB` melanggar batas `< 15 MB`. |
| Language training (`v58-compatible`) | **PARTIAL** | `110` SFT steps mencapai PPL `2.21` (`dialogue_all`), tetapi `611` baris SFT dan `11` baris validasi terbuang (`context=160`) dan mengalami regresi pada diagnostik serta alignment. |
| Generative reasoning integration (`GENESIS3` / compositional) | **UNVERIFIED** | `aether-cognition/src/lib.rs` menambah `genesis_rejection_reason`, tetapi `candidate-wasm.json` dan `candidate-browser.json` belum memisahkan angka komposisi multi-klausa secara tuntas. |
| Semantic verifier (`verifier.json`) | **COMPLETE** | `eval_v56_verifier` lolos `76/76` (`32` positif, `44` negatif, FAR `0%`, FRR `0%`). Tetap terbatas pada 76 kasus protokol dev, bukan jaminan parafrasa bebas. |
| Development evaluation (Native + WASM + Browser) | **PARTIAL** | File JSON tersedia lengkap, tetapi belum dianalisis/dirangkum, serta belum ada uji ablasi decoding atau Hydrogen blind evaluation (memang tidak boleh diklaim). |
| Rust/WASM runtime & Resource profiling | **COMPLETE (Desktop)** | `candidate-wasm.json` mencatat payload aktif INT8 `8.546 MB` (`8,961,555` B), linear memory delta `+10.75 MB` (`< 100 MB`). Belum ada uji fisik Android 2-4 GB. |
| V5.8 Report, Manifest, & Local Commit | **NOT STARTED** | Belum ada laporan V5.8, manifest SHA-256, maupun commit pada `aether-v5.8`. |

---

## 5. Artefak Tersedia & Lokasinya

- **Kode Sumber & Skrip (Uncommitted di `D:\Codex\2026-12-02\ha\work\AETHER-AI-V3`)**:
  - `rust/aether-v5/crates/aether-cognition/src/contextual.rs`
  - `rust/aether-v5/crates/aether-cognition/src/lib.rs`
  - `rust/aether-v5/crates/aether-linguistics/src/lib.rs`
  - `rust/aether-v5/research/genesis/{v56_train.py, v58_prepare.py, v58_dialogue.py, v58_browser.mjs}`
  - `src/aether/v53Bridge.ts`
- **Bundel WASM Dev (`public/wasm/research-v58/`)**:
  - `aether.wasm` (`851,959` B), `encoder.aeth` (`2,359,944` B), `genesis.gen` (`5,571,281` B).
- **Dataset, Model, & Log (`D:\Codex\2026-12-02\ha\work\v58\`)**:
  - `dataset/` & `dialogue/` (`train.jsonl`, `validation.jsonl`, `text-holdout.jsonl`, `provenance.json`, `tokenizer.json`, `*-transferred.pt`)
  - `5m/`, `10m/`, `20m/`, `compatible/` (`*-final.pt`, `*-q4.gen`, `*-q8.gen`, `*-metrics.json`, `*-loss.jsonl`)
  - `verifier.json`, `candidate-wasm.json`, `native-{5m,10m,20m}-q4.json`, `native-compatible-q8.json`, `{baseline,runtime-control,candidate}-browser.json`.

---

## 6. Validasi Ilmiah: Eksperimen Valid vs Tidak Valid

- **Konsistensi Tokenizer**: **KONSISTEN** secara SHA-256 (`231531a7...`) di seluruh `dataset`, `5m`, `10m`, `20m`, dan `compatible` (`vocab=2048`). Namun `v58_prepare.py` mentransfer embedding dari V5.5 (`1536` vocab, hanya `1,135` kecocokan persis), dan `valByteFallbackRate` tercatat `0.3455`.
- **Data Leakage**: `dialogue/provenance.json` baru memeriksa `exactNormalizedUserOverlap: 0` untuk 15 baris tambahan dan secara jujur menyatakan `"Paraphrase overlap not exhaustively audited"`. Selain itu, `compatible` membuang `611` baris SFT dan `11` baris validasi karena melebihi `context=160` (`10` dari `90` kasus native juga dilewati).
- **Pemisahan Raw SLM vs Fallback**: **VALID** pada `candidate-wasm.json` dan `candidate-browser.json` (`genesis_accepted`, `genesis_raw_draft`, `genesis_rejection_reason`, `response_source`, serta `cognitiveReply` terpisah). Verifier **tidak** menyembunyikan kegagalan generasi; seluruh 48 penolakan di browser (`evidence_or_dialogue_contract`) dan penolakan WASM tercatat transparan.
- **Parameter Count & Payload**: **VALID** (`5m`: `5,491,520`, `10m`: `9,638,016`, `20m`: `19,732,992`). Payload aktif `v58-compatible-q8` (`8.546 MB`) valid `< 15 MB`.
- **Eksperimen Valid**:
  - `verifier.json` (`76/76`, FAR `0%`, FRR `0%`).
  - `candidate-wasm.json` & `native-compatible-q8.json` (sebagai pengukuran jujur atas `v58-compatible`, meskipun menunjukkan regresi).
  - `{baseline,runtime-control,candidate}-browser.json` (menunjukkan integrasi browser berjalan tanpa error runtime, `60/60` verified).
- **Eksperimen Tidak Valid / Tidak Layak Jadi Kandidat**:
  - `5m`, `10m`, `20m` (`60` LM + `200` SFT steps): undertrained parah (`PPL 37-62`), hanya membuktikan mekanisme transfer berjalan tanpa NaN, **bukan** evaluasi kapasitas skala.
  - `runtime-control-browser.json` vs `candidate-browser.json`: menggunakan ukuran `genesis.gen` berbeda (`2.83 MB` Q4 vs `5.57 MB` Q8) dan `aether.wasm` berbeda (`851,728` B vs `851,959` B), sehingga tidak sebanding langsung tanpa kontrol presisi yang sama.

---

## 7. Regression dan Risiko Teknis

1. **Regresi Alignment & Diagnostik (`v58-compatible-q8` vs V5.6 `5m-v56-expC-notchr-q8`)**:
   - `diagnosticsAccepted`: turun dari `3/6` (V5.6) menjadi **`1/6`** (V5.8). Draft SLM pada `decimal` dan `ambiguity` berhalusinasi frasa JOKI.IN (`"Biaya resmi CAP adalah AMT..."`).
   - `alignmentSummary`: turun dari `10/11` (V5.6) menjadi **`6/11`** (V5.8).
   - `multiDomain` SLM accepted: turun dari `8/18` (V5.6) menjadi **`4/18`** (V5.8).
   - **Artifak Generasi di Browser**: Pada `candidate-browser.json`, respons SLM untuk tarif makalah muncul sebagai `"BiayaUntuk layanan Jasa Makalah, biayanya Rp2.000 / lembar..."` (glitch spasi/konkatenasi).
2. **Pemotongan Konteks (`context=160`)**: `611` baris SFT dan `11` baris validasi pada `dialogue/` hilang senyap di `v58-compatible`.
3. **Risiko Git Working Tree**: Perubahan V5.8 masih uncommitted di `aether-v5.8` bersama modifikasi lokal `package-lock.json` dan `CS_JOKIIN_50_CUSTOMER_TEST.md`.

---

## 8. Pekerjaan yang Belum Selesai

1. Mengamankan perubahan kode V5.8 yang valid dalam commit checkpoint lokal di `aether-v5.8` (tanpa mengikutsertakan `package-lock.json` yang kotor).
2. Memperbaiki truncation `sftSkipped=611` pada dataset V5.8 agar tidak membuang data komposisi/kontekstual, serta menaikkan kualitas/durasi training skala `5m` dan `10m` (menghindari transfer acak `1536 -> 2048` dengan step mikro `60/200`).
3. Menjalankan ablasi terkontrol yang sebanding antara V5.6 (`5m-v56-expC-notchr`), V5.7, dan V5.8 pada presisi yang sama (INT4 & INT8).
4. Memulihkan performa alignment (`>= 10/11`) dan diagnostik (`>= 3/6`) sebelum menyentuh klaim rilis.
5. Menulis laporan akhir V5.8, manifest SHA-256, dan menyiapkan kandidat beku untuk blind benchmark Hydrogen.

---

## 9. Prioritas Pengerjaan Lanjutan (P0 - P3)

- **P0 (Keselamatan Checkpoint & Kebersihan Repo)**:
  1. Verifikasi `git status` dan jangan ubah `2a20190`, `a75c117`, `fe2095c`, `f02d9b0`, `decf6bc`.
  2. Kembalikan `package-lock.json` (`git checkout -- package-lock.json`) atau sisihkan dari commit riset, lalu buat commit recovery V5.8 lokal untuk memisahkan perubahan Sol (`contextual.rs`, `lib.rs`, `aether-linguistics/src/lib.rs`, `v58_*.py/mjs`, `v53Bridge.ts`) sebelum eksperimen baru.
- **P1 (Pekerjaan Inti Neon)**:
  1. Audit penyebab `sftSkipped=611` di `v58/dialogue/train.jsonl` dan perbaiki panjang prompt/window agar baris komposisi tidak terbuang.
  2. Pilih baseline bobot yang bersih (lanjutkan dari V5.6 `5m-v56-expC-notchr` atau latih ulang `5m`/`10m` dengan budget langkah memadai `>= 800` LM + `>= 2200` SFT, bukan `60/200`).
  3. Atasi regresi `v58-compatible` (`1/6` diagnostics, `6/11` alignment, `4/18` multi-domain, serta glitch `"BiayaUntuk"`).
  4. Jalankan ulang evaluasi WASM + Native + Browser pada presisi sebanding (INT4 dan INT8) dengan metrik `raw SLM` terpisah dari `fallback`.
- **P2 (Eksperimen Tambahan)**:
  1. Evaluasi skala `10m` (`4.93 MB` Q4 / `9.75 MB` Q8, masih masuk `< 15 MB` active payload bersama WASM/encoder/GRU `~3.39 MB` pada Q4) dengan training penuh jika `5m` mentok di kapasitas open-vocab.
  2. Perluas aturan kontekstual/pragmatik (`contextual.rs`) agar terintegrasi dengan prompt terstruktur Genesis, bukan hanya mengandalkan template deterministik `R58_*`.
- **P3 (Dokumentasi & Optimasi)**:
  1. Buat manifest SHA-256 final V5.8 dan laporan riset lengkap V5.8.
  2. Jalankan `cargo test --workspace` dan `npm run typecheck` setelah perubahan final, lalu bekukan kandidat untuk pengujian blind Hydrogen.

---

## 10. Instruksi Teknis untuk Neon

1. **Jangan mengulang yang sudah valid**: `contextual.rs`, deteksi sapaan di `aether-linguistics/src/lib.rs`, `genesis_rejection_reason` di `aether-cognition/src/lib.rs`, `v53Bridge.ts` (`?aetherResearch=v58`), serta `eval_v56_verifier` (`76/76`) sudah berfungsi dan terverifikasi.
2. **Jangan memakai `v58/{5m,10m,20m}` atau `v58-compatible-q8.gen` sebagai kandidat final**: Ketiga model scaling undertrained (`PPL 39-62`), dan `v58-compatible` mengalami regresi signifikan dibanding V5.6 (`fe2095c`).
3. **Target Cargo & Penyimpanan**: Gunakan `CARGO_TARGET_DIR` di drive `D:` (mis. `D:\Codex\2026-12-02\ha\work\v58\cargo-target`) karena sudah terkompilasi penuh dan menghemat ruang `C:`.
4. **Pastikan `public/wasm/research-v58/` sinkron** dengan kandidat yang sedang diuji sebelum menjalankan `v58_browser.mjs`.

---

## 11. Daftar Acceptance Criteria yang Belum Terpenuhi

1. **Generalisasi Bahasa Bebas & Multi-Domain**: Raw SLM acceptance masih rendah (`4/18` multi-domain, `1/6` diagnostics, `3/48` Dev-60, `2/54` H100, `3/102` H200 pada `v58-compatible-q8`).
2. **Zero Regression vs V5.6**: V5.8 saat ini masih kalah dari V5.6 pada diagnostics (`1/6` vs `3/6`), alignment (`6/11` vs `10/11`), dan multi-domain (`4/18` vs `8/18`).
3. **Evaluasi Scaling 10M yang Valid**: Belum ada hasil training penuh untuk `10m` (kandidat `20m` INT8 tidak memenuhi batas `< 15 MB`).
4. **Independent Blind Benchmark Hydrogen untuk V5.8**: Belum dijalankan.
5. **Pengujian Perangkat Fisik Android (RAM 2-4 GB)**: Belum dijalankan.
6. **Freeze Manifest & Dokumentasi Final V5.8**: Belum dibuat oleh Neon.
