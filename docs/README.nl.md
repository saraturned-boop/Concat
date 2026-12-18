<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">De geautomatiseerde studio voor Shorts en lange video.</h3>

<p align="center">VidPilot maakt van beeldmateriaal uit eigen beweging een kant-en-klare, publicatieklare video: analyseren, de momenten kiezen, knippen, ondertitelen, stylen, exporteren — met de titel, beschrijving en trefwoorden om mee te publiceren. Eén Rust-engine, twee apps: <b>Windows</b> en <b>Android</b>.</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Bouw&labelColor=000000" alt="Bouwstatus" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/Licentie-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="Licentie: AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/Platformen-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="Platformen: Windows en Android" />
</p>

> **Andere talen:** de lijst met alle 27 talen staat in [de Engelse versie](../README.md).

## Waar VidPilot voor is

- **Shorts, Reels, TikTok — gemaakt uit je lange beeldmateriaal.** De engine bekijkt het materiaal zelf: hij transcribeert wat er gezegd is, vindt de sterkste momenten, houdt elk gezicht in beeld met automatisch herkaderen, knipt pauzes en stopwoorden eruit en kan de montage op de beat van een nummer leggen.
- **Lange video, automatisch af.** Dezelfde ene flow levert de complete video: knip, ondertitels, looks, export — tot 4K 60.
- **Een publicatieklaar pakket bij elke video.** Een gegenereerde titel, beschrijving en trefwoorden die met het afbestand meegaan.

> [!NOTE]
> **Waar het project staat:** de engine en de analysepijplijn eronder staan al (zie *Status*); de één-klik-orkestratie en de automatisch gegenereerde publicatiemetadata zijn in actieve ontwikkeling — dat is de roadmap van dit project, en de richting die elke wijziging hier dient.

## Highlights

- 🚫 **Geen watermerken. Geen account. Geen upload.** Je beeldmateriaal verlaat je schijf nooit: alles draait op je eigen machine, offline, AI inbegrepen.
- 🤖 **Een engine die zelf monteert.** Momenten gevonden, mensen gevolgd en gekaderd, pauzes en stopwoorden weggeknipt, beats gevolgd — één klik ketent het samen tot de af video (in ontwikkeling in beide apps).
- 💬 **Automatische ondertitels** in de taal die je spreekt, gestyled en op de tijdlijn, met accentuering woord voor woord.
- 🗣️ **Tekst-naar-spraak en stemkloon** lokaal, of een stem die met stemisolatie en -opschoning uit zijn ruis wordt getild.
- 🧍 **Achtergrond verwijderen, chroma key, maskers** — mensen en objecten worden voor je vrijgesteld, op het toestel.
- ✨ **Meer dan 100 effecten, filters en overgangen, 25 geluidseffecten**, keyframes met curve-editor, speed ramps en snelheidscurves.
- ✂️ **Knippen op de frame nauwkeurig:** multi-track, meerdere tijdlijnen, ripple, magnetische tijdlijn, undo bij elke bewerking.
- 📤 **Export:** H.264, HEVC, AV1 op de eigen encoders van je machine, tot 4K 60 10-bit.
- 🤝 **Van begin tot eind scriptbaar:** een ingebouwde MCP-server (`concat --mcp`, [docs/MCP.md](MCP.md)) laat Claude en andere AI-agenten projecten direct bewerken, plus een JSON-RPC-API en een CLI.

## Status

| Af | Bezig |
| --- | --- |
| Eén Rust-engine, twee uitgebrachte apps (Windows, Android) — volledige editor + de geautomatiseerde analysepijplijn (transcript, momenten, mensen/herkaderen, beats, pauzes, stopwoorden) | De één-klik-productieflow op beide UI's |
| De automatiseringsoppervlakken: MCP-server, JSON-RPC-API, CLI, projectsjablonen | Automatisch gegenereerde titel, beschrijving en trefwoorden |
| 27 talen, lokaal eerst, AI-modellen offline | Het publicatiepakket / hulp bij het uploaden |

## Bouwen vanuit de broncode

Je hebt Rust 1.95 of nieuwer nodig (zie `rust-version` in `src/Cargo.toml`), de FFmpeg 7+-ontwikkelbibliotheken, cmake en een C++-compiler.

```sh
cd src
cargo run -p concat          # het app-venster
cargo test                    # de testsuite
```

Voor Android: de engine wordt cross-gecompileerd met `scripts/ffmpeg-mobile.sh`, `scripts/sherpa-mobile.sh` en `scripts/android-libs.sh`, daarna `android-native/build-rust.sh` en `./gradlew assembleRelease` — zie `android-native/README.md`.

Als je tekst verandert die de interface toont, voer je `python3 scripts/locales.py` uit vanuit de repo-wortel. Volledige details: [CONTRIBUTING.md](../CONTRIBUTING.md).

## Voor AI-agenten en scripts

VidPilot is gebouwd om door agenten bestuurd te worden: een ingebouwde MCP-server (`concat --mcp` — één regel om in te richten, [docs/MCP.md](MCP.md)), dezelfde API als JSON-RPC, en `concat-cli` stuurt de engine headless aan. `AGENTS.md` in de repo-wortel is de bindende context voor elke agent die in deze repository werkt.

## Credits en licentie

- VidPilot is vrije software onder **[AGPL-3.0-or-later](../LICENSE)**.
- Het is gebouwd op **[Concat](https://github.com/jub0t/Concat)**, de vrije, open-source video-editor van [jub0t](https://github.com/jub0t) — VidPilot is er een fork van, uitgegeven onder eigen naam en eigen merk (zie [TRADEMARK.md](../TRADEMARK.md)). De naam Concat en zijn logo behoren toe aan het Concat-project.
- De naam en het merk VidPilot zijn van dit project zelf: een afspeeldriehoek die vliegt boven een pilootchevron, in `assets/brand/vidpilot-mark.svg`.
