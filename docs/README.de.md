<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">Das automatisierte Studio für Shorts und lange Videos.</h3>

<p align="center">VidPilot macht aus Rohmaterial eigenständig fertiges, veröffentlichungsbereites Video: analysieren, die Momente wählen, schneiden, untertiteln, stylen, exportieren — mit Titel, Beschreibung und Schlüsselwörtern für die Veröffentlichung. Eine Rust-Engine, zwei Apps: <b>Windows</b> und <b>Android</b>.</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Bau&labelColor=000000" alt="Baustatus" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/Lizenz-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="Lizenz: AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/Plattformen-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="Plattformen: Windows und Android" />
</p>

> **Weitere Sprachen:** die Liste aller 27 Sprachen steht in [der englischen Version](../README.md).

## Wofür VidPilot gedacht ist

- **Shorts, Reels, TikTok — aus deinem langen Material.** Die Engine sieht sich das Material selbst an: sie transkribiert Gesagtes, findet die stärksten Momente, hält jedes Gesicht durch automatisches Reframing im Bild, schneidet Pausen und Füllwörter heraus und kann den Schnitt auf den Takt eines Songs legen.
- **Langes Video, automatisch fertig.** Derselbe Ablauf liefert das vollständige Video: Schnitt, Untertitel, Looks, Export — bis 4K 60.
- **Ein veröffentlichungsbereites Paket mit jedem Video.** Ein generierter Titel, eine Beschreibung und Schlüsselwörter, die mit der fertigen Datei herausgehen.

> [!NOTE]
> **Wo das Projekt steht:** die Engine und die Analyse-Pipeline unter all dem stehen schon (siehe *Status*); die Orchestrierung mit einem Klick und die automatisch generierten Veröffentlichungs-Metadaten sind in aktiver Entwicklung — das ist die Roadmap dieses Projekts, und jede Änderung hier dient dieser Richtung.

## Highlights

- 🚫 **Keine Wasserzeichen. Kein Konto. Kein Upload.** Dein Material verlässt deine Festplatte nie: alles läuft auf deinem Rechner, offline, KI eingeschlossen.
- 🤖 **Eine Engine, die selbst schneidet.** Momente gefunden, Personen verfolgt und eingerahmt, Pausen und Füllwörter entfernt, Beats getroffen — ein Klick verkettet alles zum fertigen Video (in Entwicklung in beiden Apps).
- 💬 **Automatische Untertitel** in der Sprache, die du sprichst, gestylt und auf der Timeline, mit Hervorhebung Wort für Wort.
- 🗣️ **Sprachausgabe und Stimmenklon** lokal, oder eine Stimme, die per Isolation und Sprachreinigung aus ihrem Rauschen gezogen wird.
- 🧍 **Hintergrund entfernen, Chroma-Key, Masken** — Personen und Objekte werden für dich freigestellt, auf dem Gerät.
- ✨ **Über 100 Effekte, Filter und Übergänge, 25 Soundeffekte**, Keyframes mit Kurveneditor, Speed-Ramps und Geschwindigkeitskurven.
- ✂️ **Schneiden auf das Frame genau:** mehrspurig, mehrere Timelines, Ripple, magnetische Timeline, Undo bei jedem Schnitt.
- 📤 **Export:** H.264, HEVC, AV1 auf den eigenen Encodern deines Rechners, bis 4K 60 10-Bit.
- 🤝 **Durchgängig skriptbar:** ein eingebauter MCP-Server (`concat --mcp`, [docs/MCP.md](MCP.md)) lässt Claude und andere KI-Agenten Projekte direkt bearbeiten, dazu eine JSON-RPC-API und ein CLI.

## Status

| Erledigt | In Arbeit |
| --- | --- |
| Eine Rust-Engine, zwei ausgelieferte Apps (Windows, Android) — voller Editor + die automatisierte Analyse-Pipeline (Transkript, Momente, Personen/Reframe, Beats, Pausen, Füllwörter) | Der Ein-Klick-Produktionsablauf auf beiden Oberflächen |
| Die Automatisierungsflächen: MCP-Server, JSON-RPC-API, CLI, Projektvorlagen | Automatisch generierter Titel, Beschreibung und Schlüsselwörter |
| 27 Sprachen, lokal zuerst, KI-Modelle offline | Das Veröffentlichungspaket / Hilfe beim Hochladen |

## Aus dem Quelltext bauen

Du brauchst Rust 1.95 oder neuer (siehe `rust-version` in `src/Cargo.toml`), die FFmpeg-7+-Entwicklungsbibliotheken, cmake und einen C++-Compiler.

```sh
cd src
cargo run -p concat          # das App-Fenster
cargo test                    # die Testsuite
```

Für Android: die Engine wird mit `scripts/ffmpeg-mobile.sh`, `scripts/sherpa-mobile.sh` und `scripts/android-libs.sh` kreuzkompiliert, dann `android-native/build-rust.sh` und `./gradlew assembleRelease` — siehe `android-native/README.md`.

Änderst du Text, den die Oberfläche zeigt, führe `python3 scripts/locales.py` aus dem Repo-Wurzelverzeichnis aus. Alles Weitere: [CONTRIBUTING.md](../CONTRIBUTING.md).

## Für KI-Agenten und Skripte

VidPilot ist gebaut, um von Agenten gesteuert zu werden: ein MCP-Server ist eingebaut (`concat --mcp` — eine Zeile zum Einrichten, [docs/MCP.md](MCP.md)), dieselbe API wird als JSON-RPC angeboten, und `concat-cli` treibt die Engine ohne Oberfläche an. `AGENTS.md` im Repo-Wurzelverzeichnis ist der verbindliche Kontext für jeden Agenten, der in diesem Repository arbeitet.

## Danksagung und Lizenz

- VidPilot ist freie Software unter **[AGPL-3.0-or-later](../LICENSE)**.
- Es baut auf **[Concat](https://github.com/jub0t/Concat)** auf, dem freien, quelloffenen Videoeditor von [jub0t](https://github.com/jub0t) — VidPilot ist ein Fork davon, vertrieben unter eigenem Namen und eigenem Zeichen (siehe [TRADEMARK.md](../TRADEMARK.md)). Der Name Concat und sein Logo gehören dem Concat-Projekt.
- Name und Zeichen von VidPilot sind Eigentum dieses Projekts: ein Abspiel-Dreieck, das über einer Piloten-Schwinge fliegt, in `assets/brand/vidpilot-mark.svg`.
