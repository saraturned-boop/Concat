<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">Automatizirani studio za Shorts i dugometražne videe.</h3>

<p align="center">VidPilot sam pretvara materijal u gotov video spreman za objavu: analizira, bira trenutke, reže, stavlja titlove, stilizira, izvozi — s naslovom, opisom i ključnim riječima za objavu. Jedan Rustov motor, dvije aplikacije: <b>Windows</b> i <b>Android</b>.</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Kompilacija&labelColor=000000" alt="Status kompilacije" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/Licenca-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="Licenca: AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/Platforme-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="Platforme: Windows i Android" />
</p>

> **Ostali jezici:** popis svih 27 jezika je u [engleskoj verziji](../README.md).

## Čemu VidPilot služi

- **Shortsovi, Reelsovi, TikTokovi — od vašeg dugog materijala.** Motor sam gleda materijal: transkribira što je rečeno, nalazi najjače trenutke, drži svako lice u kadru automatskim ponovnim kadriranjem, reže pauze i parazitske riječi i može montirati uz ritam pjesme.
- **Dugometražni video, gotov automatski.** Isti taj tok daje potpuni video: rez, titlovi, izgledi, izvoz — do 4K 60.
- **Paket spreman za objavu uz svaki video.** Generirani naslov, opis i ključne riječi idu s gotovom datotekom.

> [!NOTE]
> **Gdje je projekt:** motor i analitički proces ispod svega toga su na mjestu (vidi *Status*); orkestracija jednim klikom i automatski generirani metapodaci objave u su aktivnom razvoju — to je plan puta ovog projekta i smjer kojem svaka promjena ovdje služi.

## Istaknuto

- 🚫 **Bez vodenih žigova. Bez računa. Bez slanja.** Vaš materijal nikad ne napušta vaš disk: sve radi na vašem stroju, izvan mreže, uključujući AI.
- 🤖 **Motor koji sam montira.** Trenutci pronađeni, osobe praćene i ukadrire, pauze i paraziti izrezani, ritam praćen — jedan klik sve to povezuje u gotov video (u razvoju u obje aplikacije).
- 💬 **Automatski titlovi** na jeziku kojim govorite, stilizirani i na vremenskoj crti, s isticanjem riječ po riječ.
- 🗣️ **Tekst u govor i kloniranje glasa** lokalno; ili glas izvučen iz šuma izolacijom i čišćenjem glasa.
- 🧍 **Uklanjanje pozadine, kroma ključ, maske** — osobe i objekti izrezani umjesto vas, na uređaju.
- ✨ **Više od 100 efekata, filtara i prijelaza te 25 zvučnih efekata**, ključne slike s uređivačem krivulja, rampe i krivulje brzine.
- ✂️ **Rez točan na kadar:** više kanala, više vremenskih crta, ripple, magnetička vremenska crta, poništavanje svake izmjene.
- 📤 **Izvoz:** H.264, HEVC, AV1 na vlastitim koderima vašeg stroja, do 4K 60 10 bita.
- 🤝 **Skriptabilno od početka do kraja:** ugrađeni MCP poslužitelj (`concat --mcp`, [docs/MCP.md](MCP.md)) daje Claudeu i drugim AI agentima da izravno uređuju projekte, uz JSON-RPC API i CLI.

## Status

| Gotovo | U tijeku |
| --- | --- |
| Jedan Rustov motor, dvije objavljene aplikacije (Windows, Android) — potpuni uređivač + proces automatske analize (transkript, trenutci, osobe/ponovno kadriranje, ritam, pauze, paraziti) | Tok proizvodnje jednim klikom u oba sučelja |
| Površine automatizacije: MCP poslužitelj, JSON-RPC API, CLI, predlošci projekata | Automatski generirani naslov, opis i ključne riječi |
| 27 jezika, najprije lokalno, AI modeli izvan mreže | Paket objave / pomoć pri slanju |

## Kompilacija iz izvora

Treba vam Rust 1.95 ili noviji (vidi `rust-version` u `src/Cargo.toml`), razvojne biblioteke FFmpeg 7+, cmake i C++ kompajler.

```sh
cd src
cargo run -p concat          # prozor aplikacije
cargo test                    # skup testova
```

Za Android: motor se unakrsno kompilira skriptama `scripts/ffmpeg-mobile.sh`, `scripts/sherpa-mobile.sh` i `scripts/android-libs.sh`, zatim `android-native/build-rust.sh` i `./gradlew assembleRelease` — vidi `android-native/README.md`.

Ako mijenjate tekst koji sučelje prikazuje, pokrenite `python3 scripts/locales.py` iz korijena repozitorija. Detalji: [CONTRIBUTING.md](../CONTRIBUTING.md).

## Za AI agente i skripte

VidPilot je sagrađen da njime upravljaju agenti: ugrađeni MCP poslužitelj (`concat --mcp` — jedan redak za postavljanje, [docs/MCP.md](MCP.md)), isti API kao JSON-RPC, a `concat-cli` pokreće motor bez sučelja. `AGENTS.md` u korijenu repozitorija obvezni je kontekst za svakog agenta koji radi u ovom repozitoriju.

## Zasluge i licenca

- VidPilot je slobodan softver pod **[AGPL-3.0-or-later](../LICENSE)**.
- Sagrađen je na **[Concat](https://github.com/jub0t/Concat)**, slobodnom video uređivaču otvorenog koda od [jub0t](https://github.com/jub0t) — VidPilot je njegov fork, distribuiran pod vlastitim imenom i vlastitim znakom (vidi [TRADEMARK.md](../TRADEMARK.md)). Ime Concat i njegov logo pripadaju projektu Concat.
- Ime i znak VidPilota pripadaju ovom projektu: trokut reprodukcije koji leti iznad pilotova ševrona, u `assets/brand/vidpilot-mark.svg`.
