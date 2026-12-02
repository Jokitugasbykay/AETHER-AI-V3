# AETHER V5.7 — Compositional Language Intelligence

Status **kandidat penelitian lokal**. Baseline Neon tetap menjadi referensi kualitas bahasa umum. Kandidat V5.7 dibekukan untuk reproduksi dan investigasi. Hydrogen blind evaluation dan uji Android fisik belum dijalankan.

## Checkpoint dan akar masalah

Semua 42 artefak pada manifest Neon diverifikasi berdasarkan ukuran dan SHA-256 sebelum perubahan. Branch lokal `aether-v5.7` berangkat dari `fe2095c`, yang memuat checkpoint Sol `f02d9b0`.

- Pengujian delapan prompt baru menemukan enam kasus dengan kurang dari dua kesimpulan. Contohnya, permintaan harga CV dan cara bayar hanya menghasilkan kesimpulan harga. Permintaan menghitung risiko sekaligus memeriksa drawdown masuk ke cabang perhitungan risiko yang eksklusif terhadap cabang statistik. Komposisi jawaban belum bisa melengkapi klaim yang tidak dirumuskan oleh mesin penalaran.
- Dua kasus yang sudah punya dua kesimpulan sama-sama membandingkan sesi dan pair. Draf model kerap berhenti setelah satu bagian atau mencampur peran dari kedua bagian. Verifier menolak draf dan fallback menyajikan kedua fakta.
- Sampel bahasa umum masih menunjukkan peralihan bahasa dan kesulitan menyalin entitas. Jalur peran mewarisi pengisian nilai dan nama dari bukti V5.6. Kemampuan salin bebas untuk nama baru belum terbukti. Tingkat token byte pada validasi campuran meningkat dari catatan 30,73% Neon menjadi 34,55%, dengan distribusi prompt yang berbeda. Angka itu menghitung pemakaian token satu-byte, termasuk digit atomik, sehingga bukan persentase karakter yang tidak dikenali.

## Implementasi dan training

Output penalaran yang sudah terverifikasi dapat menjadi rencana berurutan berisi dua atau tiga klaim berbeda. Rencana ini dirender dengan nama peran yang digunakan Neon. Model menghasilkan segmen berurutan dan verifier memeriksa jumlah, posisi, binding peran, batas domain, serta setiap segmen dengan verifier klaim V5.6. Nilai dinamis dikembalikan dari bukti komputasi atau pengetahuan yang diizinkan. GENESIS3 mengaktifkan jalur ini dan mempertahankan prompt terstruktur dalam jendela 160 token. GENESIS1 dan GENESIS2 mempertahankan jalur lama. Mode FAST, STANDARD, DEEP, EXTENDED, serta ADAPTIVE tetap memakai mesin penalaran sebelumnya.

Eksperimen CPU 220 langkah melanjutkan model Neon 5.491.520 parameter dengan tokenizer 2.048 token yang hash-nya identik. Korpus menambahkan 1.032 komposisi dari baris training Neon. Empat pasangan tugas disisihkan pada 40 prompt validasi, dengan 29 muat setelah tokenisasi. Audit memeriksa prompt normalisasi dan pasangan tugas. Klausa individual diwarisi dari training dan dapat muncul kembali pada pasangan baru. Lisensi dan sumber diwarisi dari manifest Neon. Data replay Hydrogen dipakai sebagai regresi saja. Manifest provenance dan log training mencatat cakupan aktual dan sumbernya.

Percobaan 400 langkah dihentikan sebagai dasar pemilihan setelah pencocokan hash menemukan tokenizer dilatih ulang karena jalur tokenizer tidak ada. PPL teks 312,85 dibanding 139,90 pada run dengan tokenizer yang tepat. Trainer sekarang menghentikan resume jika tokenizer tidak tersedia. Eksperimen rata-rata bobot 50:50 mencapai 28/50 pada 50 prompt lama dan 0/40 kecocokan persis pasangan baru di FP32. Distilasi tidak diulang karena ablation terkontrol Neon sebelumnya menurunkan skor.

## Hasil development

FP32 V5.7 mencapai 26/50 dengan greedy maupun decoding penalti pengulangan. Pada 14 dialog umum, hasilnya 4/14, dibanding 5/14 Neon. Penalti menurunkan pengulangan trigram dari 1/424 menjadi 0/403 dan mengurangi draf dengan angka di luar rujukan dari 7 menjadi 6 pada suite tersebut. Penilaian ini menggunakan rubrik otomatis, tanpa penilai naturalness manusia.

Native Rust memakai prompt dan strategi decoding yang sama untuk ketiga artefak. Dari 40 kasus pasangan, 30 muat untuk penilaian native. Trainer menyisakan satu slot token tambahan sehingga menerima 29. Kecocokan persis pada pasangan mengukur hasil string, sehingga parafrasa bisa terhitung salah.

| Native Rust | V5.6 INT8 | V5.7 INT4 | V5.7 INT8 |
| --- | ---: | ---: | ---: |
| Raw 50 prompt lama | 27/50 | 23/50 | 24/50 |
| Raw dialog umum | 5/14 | 3/14 | 3/14 |
| PPL pada pasangan baru | 5,76 | 1,59 | 1,57 |
| Draf dengan dua bagian | 0/30 | 12/30 | 12/30 |
| Klausa cocok persis | 0/60 | 3/60 | 4/60 |
| Kedua klausa cocok persis | 0/30 | 0/30 | 0/30 |
| Draf dengan angka tak didukung pada pasangan, proksi | 5/30 | 1/30 | 2/30 |
| Median token pertama, pasangan | 615 ms | 550 ms | 606 ms |
| Median token per detik, pasangan | 31,1 | 47,3 | 38,8 |
| Tambahan peak working set | 14,44 MB | 10,89 MB | 14,44 MB |

Proses native dibandingkan pada mesin dan kondisi beban bersamaan. Waktu di tabel bersifat indikatif. V5.7 INT8 dibekukan sebagai kandidat utama eksperimen karena memberi kecocokan klausanya sedikit lebih tinggi. INT4 dibekukan sebagai profil hemat.

WASM untuk setiap presisi mempertahankan 7 diagnostik, 60 regresi internal dan 3 probe keamanan/isolasi. Pada suite multi-domain, 19/24 lolos cek fakta dan 7/18 draf diterima untuk masing-masing presisi, dari 8/18 Neon INT8. Acceptance pada rangkaian alignment turun dari 10/11 ke 6/11. Pada delapan prompt komposisi baru, 0 draf multiklausa diterima, dan 2/8 jawaban akhir mencakup kedua sasaran melalui fallback. Transkrip mencatat draf SLM, keputusan, jawaban akhir, pembanding tanpa SLM, dan klaim penalaran. Cakupan dua sasaran menggunakan pemeriksaan deterministik terhadap keluaran fixture.

Kalibrasi development menjalankan 68 kasus lama dan 8 kasus komposisi baru. FAR 0/44 dan FRR 0/32 pada suite protokol ini. Dua contoh positif komposisi memakai pemisah yang disyaratkan. Cakupan itu belum mengukur penerimaan parafrasa bebas, seluruh jenis klaim tambahan, atau atribusi sumber tunggal secara semantik. Hasil ini tidak cukup untuk mengesahkan verifier di luar suite.

| Presisi V5.7 | Payload aktif | Penambahan memori linear WASM |
| --- | ---: | ---: |
| INT4 | 6.208.079 byte | 6,75 MiB |
| INT8 | 8.952.399 byte | 10,75 MiB |

Ukuran aktif mencakup encoder, GRU, model Genesis, dan WASM. Memori linear WASM dan peak working set native adalah pengukuran berbeda. Waktu inferensi desktop tidak mengukur performa, termal, atau supported footprint Android.

## Batas dan rollback

Perubahan ini belum memenuhi target raw 56%, kenaikan bahasa umum, atau kenaikan acceptance multiklausa. Negasi, koreksi referensi, kondisi, urutan aksi, dan peralihan topik masih bergantung pada representasi penalaran awal. Belum ada skor independen untuk target 85% per domain, grounding, reference resolution, atau multi-intent F1.

Kembali ke Neon dengan `git switch aether-v5.6`, atau buka checkpoint Sol dengan `git switch --detach f02d9b0`. Pakai kembali bundel GENESIS2 Neon bila yang ingin ditukar hanya model dan runtime. Kedua checkpoint dipertahankan secara lokal.
