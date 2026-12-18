<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">Lo studio automatizzato per gli Shorts e il video lungo.</h3>

<p align="center">VidPilot trasforma da solo il materiale in video finito e pronto da pubblicare: analizza, sceglie i momenti, taglia, sottotitola, cura lo stile ed esporta — con titolo, descrizione e parole chiave per pubblicarlo. Un motore Rust, due app: <b>Windows</b> e <b>Android</b>.</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Compilazione&labelColor=000000" alt="Stato della compilazione" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/Licenza-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="Licenza: AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/Piattaforme-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="Piattaforme: Windows e Android" />
</p>

> **Altre lingue:** l'elenco delle 27 lingue si trova nella [versione inglese](../README.md).

## A cosa serve VidPilot

- **Shorts, Reels, TikTok — ricavati dai tuoi filmati lunghi.** Il motore guarda il materiale da sé: trascrive ciò che è stato detto, trova i momenti più forti, tiene ogni volto inquadrato con la ricadratura automatica, taglia pause e parole di riempimento, e può montare al ritmo di un brano.
- **Video lungo, finito automaticamente.** Lo stesso flusso produce un video completo: taglio, sottotitoli, look, esportazione — fino a 4K 60.
- **Un pacchetto pronto da pubblicare con ogni video.** Un titolo, una descrizione e parole chiave generati, che escono insieme al file finito.

> [!NOTE]
> **Dove si trova il progetto:** il motore e la pipeline di analisi sotto tutto questo sono al loro posto (vedi *Stato*); l'orchestrazione a un clic e i metadati di pubblicazione generati automaticamente sono in sviluppo attivo — questa è la roadmap del progetto, e la direzione che ogni modifica qui serve.

## In evidenza

- 🚫 **Niente watermark. Niente account. Niente upload.** Il tuo materiale non lascia mai il tuo disco: tutto gira sulla tua macchina, offline, IA inclusa.
- 🤖 **Un motore che monta da solo.** Momenti trovati, persone seguite e incorniciate, pause e riempimenti tagliati, beat seguiti — un clic li incatena nel video finito (in sviluppo su entrambe le app).
- 💬 **Sottotitoli automatici** nella lingua che parli, stilizzati e sulla timeline, con evidenziazione parola per parola.
- 🗣️ **Sintesi vocale e clonazione della voce** in locale, o una voce tolta dal suo rumore con isolamento e pulizia vocale.
- 🧍 **Rimozione dello sfondo, chroma key, maschere** — persone e oggetti ritagliati per te, sul dispositivo.
- ✨ **Oltre 100 effetti, filtri e transizioni, 25 effetti sonori**, keyframe con editor di curve, speed ramp e curve di velocità.
- ✂️ **Taglio al frame esatto:** multitraccia, timeline multiple, ripple, timeline magnetica, annullamento a ogni modifica.
- 📤 **Esportazione:** H.264, HEVC, AV1 sugli encoder della tua stessa macchina, fino a 4K 60 10-bit.
- 🤝 **Scriptabile da cima a fondo:** un server MCP integrato (`concat --mcp`, [docs/MCP.md](MCP.md)) permette a Claude e ad altri agenti IA di montare i progetti direttamente, più un'API JSON-RPC e una CLI.

## Stato

| Fatto | In corso |
| --- | --- |
| Un motore Rust, due app pubblicate (Windows, Android) — editor completo + la pipeline di analisi automatizzata (trascrizione, momenti, persone/ricadratura, beat, pause, riempimenti) | Il flusso di produzione a un clic su entrambe le interfacce |
| Le superfici di automazione: server MCP, API JSON-RPC, CLI, modelli di progetto | Titolo, descrizione e parole chiave generati automaticamente |
| 27 lingue, prima in locale, modelli IA offline | Il pacchetto di pubblicazione / aiuto con l'upload |

## Compilare dai sorgenti

Serve Rust 1.95 o più recente (vedi `rust-version` in `src/Cargo.toml`), le librerie di sviluppo di FFmpeg 7+, cmake e un compilatore C++.

```sh
cd src
cargo run -p concat          # la finestra dell'app
cargo test                    # la suite di test
```

Per Android: il motore è cross-compilato con `scripts/ffmpeg-mobile.sh`, `scripts/sherpa-mobile.sh` e `scripts/android-libs.sh`, poi `android-native/build-rust.sh` e `./gradlew assembleRelease` — vedi `android-native/README.md`.

Se cambi testo mostrato dall'interfaccia, esegui `python3 scripts/locales.py` dalla radice del repository. Dettagli completi: [CONTRIBUTING.md](../CONTRIBUTING.md).

## Per agenti IA e script

VidPilot è costruito per essere pilotato da agenti: un server MCP integrato (`concat --mcp` — una riga per impostarlo, [docs/MCP.md](MCP.md)), la stessa API servita come JSON-RPC, e `concat-cli` guida il motore senza interfaccia. `AGENTS.md` alla radice del repository è il contesto vincolante per qualunque agente che lavori in questo repository.

## Crediti e licenza

- VidPilot è software libero sotto **[AGPL-3.0-or-later](../LICENSE)**.
- È costruito su **[Concat](https://github.com/jub0t/Concat)**, l'editor video libero e open source di [jub0t](https://github.com/jub0t) — VidPilot è un fork di esso, distribuito con nome e marchio propri (vedi [TRADEMARK.md](../TRADEMARK.md)). Il nome Concat e il suo logo appartengono al progetto Concat.
- Il nome e il marchio VidPilot sono di questo progetto: un triangolo di riproduzione che vola sopra un chevron da pilota, in `assets/brand/vidpilot-mark.svg`.
