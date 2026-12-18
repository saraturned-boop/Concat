<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">Shorts və uzun videolar üçün avtomatlaşdırılmış studiya.</h3>

<p align="center">VidPilot materialı özbaşına yayıma hazır bitmiş videoya çevirir: təhlil edir, anları seçir, kəsir, subtitrlar yazır, üslublaşdırır, eksport edir — dərc olunacaq başlıq, təsvir və açar sözlərlə birlikdə. Bir Rust mühərriki, iki tətbiq: <b>Windows</b> və <b>Android</b>.</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Qurulma&labelColor=000000" alt="Qurulma statusu" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/Lisenziya-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="Lisenziya: AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/Platformalar-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="Platformalar: Windows və Android" />
</p>

> **Digər dillər:** 27 dilin tam siyahısı [ingilis versiyasında](../README.md).

## VidPilot nə üçündür

- **Shorts, Reels, TikTok — uzun materialınızdan.** Mühərrik materiala özü baxır: deyilənləri transkript edir, ən güclü anları tapır, avtomatik yenidən çərçivələmə ilə hər üzü kadrda saxlayır, fasilələri və doldurucu sözləri kəsir və montajı mahnının ritminə uyğunlaşdıra bilər.
- **Uzun video, avtomatik bitmiş.** Eyni bir axın tam videonu verir: kəsim, subtitrlar, görünüş, eksport — 4K 60-a qədər.
- **Hər videonun yanında yayıma hazır paket.** Yaradılmış başlıq, təsvir və açar sözlər hazır faylla birlikdə çıxır.

> [!NOTE]
> **Layihənin məqamı:** bütün bunların altındakı mühərrik və təhlil xətti artıq yerindədir (bax *Status*); bir klikli orkestrasiya və avtomatik yaradılan dərc üstməlumatları fəal inkişafla — bu layihənin yol xəritəsidir və buradakı hər dəyişiklik bu istiqamətə xidmət edir.

## Əsas xüsusiyyətlər

- 🚫 **Su nişanı yoxdur. Hesab yoxdur. Yükləmə yoxdur.** Materialınız heç vaxt diskinizdən çıxmır: hər şey sizin maşınınızda, oflayn, süni intellekt daxil olmaqla işləyir.
- 🤖 **Özü montaj edən mühərrik.** Anlar tapıldı, insanlar izlənib çərçivələndi, fasilələr və doldurucular kəsildi, ritm izləndi — bir klik hamısını bitmiş videoya bağlayır (hər iki tətbiqdə inkişaf mərhələsində).
- 💬 **Avtomatik subtitrlar** danışdığınız dildə, üslublaşdırılmış və vaxt xəttində, söz-söz vurğulamayla.
- 🗣️ **Mətndən nitq və səs klonu** lokalda; ya da səs izolyasiyası və təmizliyi ilə gürültüsündən ayrılmış səs.
- 🧍 **Fonun silinməsi, xroma açarı, maskalar** — insanlar və obyektlər sizin yerinizə ayıklanır, cihazda.
- ✨ **100-dən çox effekt, filtr və keçid, 25 səs effekti**, əyri redaktorlu açar kadrlar, sürət rampaları və sürət əyriləri.
- ✂️ **Kadr dəqiqliyi ilə kəsim:** çoxkanallı, çoxlu vaxt xətti, ripple, maqnit vaxt xətti, hər redaktada geri qaytarma.
- 📤 **Eksport:** H.264, HEVC, AV1 — maşınınızın öz kodlayıcıları ilə, 4K 60 10 bitə qədər.
- 🤝 **Ucdan uca skriptlənəbilir:** daxil edilmiş MCP serveri (`concat --mcp`, [docs/MCP.md](MCP.md)) Claude və digər süni intellekt agentlərinə layihələri birbaşa redaktə etməyə imkan verir; əlavə JSON-RPC API və CLI.

## Status

| Hazır | Üzərində işlənir |
| --- | --- |
| Bir Rust mühərriki, iki buraxılmış tətbiq (Windows, Android) — tam redaktor + avtomatlaşdırılmış təhlil xətti (transkript, anlar, insanlar/yenidən çərçivələmə, ritm, fasilələr, doldurucular) | Hər iki interfeysdə bir klikli istehsal axını |
| Avtomatlaşdırma səthləri: MCP serveri, JSON-RPC API, CLI, layihə şablonları | Avtomatik yaradılan başlıq, təsvir və açar sözlər |
| 27 dil, əvvəl yerli, oflayn süni intellekt modelləri | Dərc paketi / yükləmə yardımı |

## Mənbədən qurma

Rust 1.95 və ya daha yenisi lazımdır (`src/Cargo.toml` içindəki `rust-version`a baxın), FFmpeg 7+ inkişaf kitabxanaları, cmake və C++ kompilyatoru.

```sh
cd src
cargo run -p concat          # tətbiq pəncərəsi
cargo test                    # test dəsti
```

Android üçün: mühərrik `scripts/ffmpeg-mobile.sh`, `scripts/sherpa-mobile.sh` və `scripts/android-libs.sh` ilə kross-kompilyasiya olunur, sonra `android-native/build-rust.sh` və `./gradlew assembleRelease` — bax `android-native/README.md`.

İnterfeysin göstərdiyi mətni dəyişsəniz, repo kökündən `python3 scripts/locales.py` işlədin. Ətraflı: [CONTRIBUTING.md](../CONTRIBUTING.md).

## Süni intellekt agentləri və skriptlər üçün

VidPilot agentlərin idarə etməsi üçün qurulub: daxil edilmiş MCP serveri (`concat --mcp` — qurmaq üçün bir sətir, [docs/MCP.md](MCP.md)), eyni API JSON-RPC kimi və `concat-cli` mühərriki interfeyssiz sürür. Repo kökündəki `AGENTS.md` bu repoda işləyən hər agent üçün bağlayıcı kontekstdir.

## Minnətdarlıq və lisenziya

- VidPilot **[AGPL-3.0-or-later](../LICENSE)** altında azad proqramdır.
- **[Concat](https://github.com/jub0t/Concat)** üzərində qurulub — [jub0t](https://github.com/jub0t) tərəfindən hazırlanmış azad, açıq mənbəli video redaktoru; VidPilot onun forkudur, öz adı və öz nişanı ilə paylanır (bax [TRADEMARK.md](../TRADEMARK.md)). Concat adı və loqosu Concat layihəsinə məxsusdur.
- VidPilot adı və nişanı bu layihəyə məxsusdur: pilot şevronunun üstündə uçan oxutma üçbucağı — `assets/brand/vidpilot-mark.svg` içində.
