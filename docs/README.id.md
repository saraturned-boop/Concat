<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">Studio otomatis untuk Shorts dan video panjang.</h3>

<p align="center">VidPilot mengubah rekaman menjadi video jadi yang siap terbit dengan sendirinya: menganalisis, memilih momen, memotong, menambahkan takarir, menata gaya, mengekspor — dengan judul, deskripsi, dan kata kunci untuk publikasinya. Satu mesin Rust, dua aplikasi: <b>Windows</b> dan <b>Android</b>.</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Build&labelColor=000000" alt="Status build" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/Lisensi-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="Lisensi: AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/Platform-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="Platform: Windows dan Android" />
</p>

> **Bahasa lain:** daftar 27 bahasa ada di [versi Inggris](../README.md).

## Untuk apa VidPilot

- **Shorts, Reels, TikTok — dari rekaman panjang Anda.** Mesinnya sendiri yang menonton materinya: mentranskripsi apa yang diucapkan, menemukan momen-momen terkuat, menjaga setiap wajah tetap di dalam bingkai dengan pembingkaian ulang otomatis, memotong jeda dan kata pengisi, dan bisa menyelaraskan penyuntingan dengan irama lagu.
- **Video panjang, selesai otomatis.** Alur yang sama menghasilkan video lengkap: potongan, takarir, tampilan, ekspor — hingga 4K 60.
- **Paket siap terbit bersama setiap video.** Judul, deskripsi, dan kata kunci hasil generasi yang keluar bersama berkas jadi.

> [!NOTE]
> **Di mana proyek ini berada:** mesin dan alur analisis di balik semua ini sudah berdiri (lihat *Status*); orkestrasi sekali klik dan metadata publikasi yang dihasilkan otomatis sedang dalam pengembangan aktif — itulah peta jalan proyek ini, dan arah yang dilayani setiap perubahan di sini.

## Sorotan

- 🚫 **Tanpa watermark. Tanpa akun. Tanpa unggahan.** Rekaman Anda tidak pernah meninggalkan diska Anda: semuanya berjalan di mesin Anda, luring, termasuk AI-nya.
- 🤖 **Mesin yang menyunting sendiri.** Momen ditemukan, orang dilacak dan dibingkai, jeda dan pengisi dipotong, irama diikuti — satu klik merangkai semuanya menjadi video jadi (sedang dikembangkan di kedua aplikasi).
- 💬 **Takarir otomatis** dalam bahasa yang Anda ucapkan, bergaya dan berada di lini masa, dengan penyorotan kata per kata.
- 🗣️ **Teks-ke-suara dan kloning suara** secara lokal, atau suara yang ditarik keluar dari deruannya dengan isolasi dan pembersihan suara.
- 🧍 **Penghapus latar belakang, kroma kunci, topeng** — orang dan objek dipotongkan untuk Anda, di perangkat.
- ✨ **100+ efek, filter, dan transisi, 25 efek suara**, keyframe dengan penyunting kurva, ramp kecepatan dan kurva kecepatan.
- ✂️ **Pemotongan presisi per bingkai:** multitrack, banyak lini masa, ripple, lini masa magnetik, undo pada setiap penyuntingan.
- 📤 **Ekspor:** H.264, HEVC, AV1 pada penyandi milik mesin Anda sendiri, hingga 4K 60 10-bit.
- 🤝 **Dapat diskripkan dari hulu ke hilir:** server MCP bawaan (`concat --mcp`, [docs/MCP.md](MCP.md)) memungkinkan Claude dan agen AI lain menyunting proyek langsung, plus API JSON-RPC dan CLI.

## Status

| Selesai | Sedang dikerjakan |
| --- | --- |
| Satu mesin Rust, dua aplikasi yang sudah dirilis (Windows, Android) — penyunting lengkap + alur analisis otomatis (transkripsi, momen, orang/pembingkaian ulang, irama, jeda, kata pengisi) | Alur produksi sekali klik di kedua antarmuka |
| Permukaan otomatisasi: server MCP, API JSON-RPC, CLI, templat proyek | Judul, deskripsi, dan kata kunci yang dihasilkan otomatis |
| 27 bahasa, lokal dulu, model AI luring | Paket publikasi / bantuan pengunggahan |

## Membangun dari sumber

Anda perlu Rust 1.95 atau lebih baru (lihat `rust-version` di `src/Cargo.toml`), pustaka pengembangan FFmpeg 7+, cmake, dan kompiler C++.

```sh
cd src
cargo run -p concat          # jendela aplikasi
cargo test                    # rangkaian pengujian
```

Untuk Android: mesin di-cross-build dengan `scripts/ffmpeg-mobile.sh`, `scripts/sherpa-mobile.sh`, dan `scripts/android-libs.sh`, lalu `android-native/build-rust.sh` dan `./gradlew assembleRelease` — lihat `android-native/README.md`.

Jika Anda mengubah teks yang ditampilkan antarmuka, jalankan `python3 scripts/locales.py` dari akar repositori. Detail lengkap: [CONTRIBUTING.md](../CONTRIBUTING.md).

## Untuk agen AI dan skrip

VidPilot dibangun untuk dikendalikan oleh agen: server MCP bawaan (`concat --mcp` — satu baris untuk menyiapkan, [docs/MCP.md](MCP.md)), API yang sama disajikan sebagai JSON-RPC, dan `concat-cli` menggerakkan mesin tanpa antarmuka. `AGENTS.md` di akar repositori adalah konteks mengikat bagi setiap agen yang bekerja di repositori ini.

## Kredit dan lisensi

- VidPilot adalah perangkat lunak bebas di bawah **[AGPL-3.0-or-later](../LICENSE)**.
- Dibangun di atas **[Concat](https://github.com/jub0t/Concat)**, penyunting video bebas sumber terbuka dari [jub0t](https://github.com/jub0t) — VidPilot adalah fork darinya, didistribusikan dengan nama dan tanda miliknya sendiri (lihat [TRADEMARK.md](../TRADEMARK.md)). Nama Concat dan logonya milik proyek Concat.
- Nama dan tanda VidPilot milik proyek ini sendiri: segitiga putar yang terbang di atas chevron juru pilot, di `assets/brand/vidpilot-mark.svg`.
