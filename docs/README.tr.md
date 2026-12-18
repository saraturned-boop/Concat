<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">Shorts ve uzun videolar için otomatikleştirilmiş stüdyo.</h3>

<p align="center">VidPilot ham malzemeyi kendi başına yayına hazır bitmiş videoya dönüştürür: analiz eder, anları seçer, keser, altyazılar, biçimlendirir, dışa aktarır — yayınlanacağı başlık, açıklama ve anahtar kelimelerle birlikte. Tek bir Rust motoru, iki uygulama: <b>Windows</b> ve <b>Android</b>.</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Derleme&labelColor=000000" alt="Derleme durumu" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/Lisans-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="Lisans: AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/Platformlar-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="Platformlar: Windows ve Android" />
</p>

> **Diğer diller:** 27 dilin tam listesi [İngilizce sürümde](../README.md).

## VidPilot ne işe yarar

- **Shorts, Reels, TikTok — uzun malzemenizden.** Motor malzemeye kendisi bakar: söylenenleri transkript eder, en güçlü anları bulur, otomatik yeniden çerçevelemeyle her yüzü karede tutar, boşlukları ve dolgu kelimeleri keser ve montajı bir şarkının ritmine oturtabilir.
- **Uzun video, otomatik bitmiş.** Aynı tek akış eksiksiz videoyu üretir: kesim, altyazı, görünüm, dışa aktarma — 4K 60'a kadar.
- **Her videonun yanında yayına hazır paket.** Üretilmiş başlık, açıklama ve anahtar kelimeler bitmiş dosyayla birlikte çıkar.

> [!NOTE]
> **Projenin bulunduğu nokta:** tüm bunların altındaki motor ve analiz hattı yerli yerinde (bkz. *Durum*); tek tıklamayla yönetim ve otomatik üretilen yayın üst verisi etkin geliştirmede — bu bu projenin yol haritası ve buradaki her değişikliğin hizmet ettiği yöndür.

## Öne çıkanlar

- 🚫 **Filigran yok. Hesap yok. Yükleme yok.** Malzemeniz diskinizden asla çıkmaz: her şey sizin makinenizde, çevrimdışı, yapay zekâ dâhil çalışır.
- 🤖 **Kendiliğinden kurgulayan bir motor.** Anlar bulundu, kişiler izlenip çerçevelendi, boşluklar ve dolgular kesildi, ritim takip edildi — tek tık hepsini bitmiş videoya bağlar (her iki uygulamada da geliştirme aşamasında).
- 💬 **Otomatik altyazılar** konuştuğunuz dilde, stilli ve zaman çizelgesinde, kelime kelime vurgulamayla.
- 🗣️ **Metinden konuşma ve ses klonlama** yerel olarak; ya da ses yalıtımı ve temizlikle gürültüsünden arındırılmış bir ses.
- 🧍 **Arka plan kaldırma, kroma tuşu, maskeler** — kişiler ve nesneler sizin yerinize ayıklanır, cihaz üzerinde.
- ✨ **100'den fazla efekt, filtre ve geçiş, 25 ses efekti**, eğri düzenleyicili anahtar kareler, hız rampaları ve hız eğrileri.
- ✂️ **Kare hassasiyetinde kesim:** çok kanallı, çoklu zaman çizelgesi, ripple, manyetik zaman çizelgesi, her düzenlemede geri al.
- 📤 **Dışa aktarma:** H.264, HEVC, AV1 — makinenizin kendi kodlayıcılarıyla, 4K 60 10 bit'e kadar.
- 🤝 **Uçtan uca betiklenebilir:** gömülü MCP sunucusu (`concat --mcp`, [docs/MCP.md](MCP.md)) Claude'un ve diğer yapay zekâ ajanlarının projeleri doğrudan düzenlemesini sağlar; ayrıca JSON-RPC API ve bir CLI.

## Durum

| Tamamlandı | Üzerinde çalışılıyor |
| --- | --- |
| Tek Rust motoru, iki yayımlanmış uygulama (Windows, Android) — tam kapsamlı düzenleyici + otomatikleştirilmiş analiz hattı (transkript, anlar, kişiler/yeniden çerçeveleme, ritim, boşluklar, dolgular) | Her iki arayüzde tek tıklamalık üretim akışı |
| Otomasyon yüzeyleri: MCP sunucusu, JSON-RPC API, CLI, proje şablonları | Otomatik üretilen başlık, açıklama ve anahtar kelimeler |
| 27 dil, önce yerel, çevrimdışı yapay zekâ modelleri | Yayın paketi / yükleme yardımı |

## Kaynaktan derleme

Rust 1.95 veya daha yenisi (`src/Cargo.toml` içindeki `rust-version`a bakın), FFmpeg 7+ geliştirme kitaplıkları, cmake ve bir C++ derleyicisi gerekir.

```sh
cd src
cargo run -p concat          # uygulama penceresi
cargo test                    # test paketi
```

Android için: motor `scripts/ffmpeg-mobile.sh`, `scripts/sherpa-mobile.sh` ve `scripts/android-libs.sh` ile çapraz derlenir, sonra `android-native/build-rust.sh` ve `./gradlew assembleRelease` — bkz. `android-native/README.md`.

Arayüzün gösterdiği metni değiştirirseniz depo kökünden `python3 scripts/locales.py` çalıştırın. Ayrıntılar: [CONTRIBUTING.md](../CONTRIBUTING.md).

## Yapay zekâ ajanları ve betikler için

VidPilot, ajanlar tarafından kullanılmak üzere tasarlandı: gömülü MCP sunucusu (`concat --mcp` — kurmak için tek satır, [docs/MCP.md](MCP.md)), aynı API'nin JSON-RPC olarak sunulması ve `concat-cli`'nin motoru arayüzsüz sürmesi. Depo kökündeki `AGENTS.md`, bu depoda çalışan her ajan için bağlayıcı bağlamdır.

## Hakkında ve lisans

- VidPilot, **[AGPL-3.0-or-later](../LICENSE)** altında özgür yazılımdır.
- **[Concat](https://github.com/jub0t/Concat)** üzerine kuruludur — [jub0t](https://github.com/jub0t) tarafından geliştirilen özgür ve açık kaynaklı video düzenleyici; VidPilot onun bir çatallasıdır (fork), kendi adı ve kendi işaretiyle dağıtılır (bkz. [TRADEMARK.md](../TRADEMARK.md)). Concat adı ve logosu Concat projesine aittir.
- VidPilot adı ve işareti bu projenindir: bir pilot şevronunun üzerinde uçan oynatma üçgeni — `assets/brand/vidpilot-mark.svg` içinde.
