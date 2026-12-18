<p align="center">
  <img src="assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">The automated studio for Shorts and long-form video.</h3>

<p align="center">VidPilot turns footage into finished, publish-ready video on its own: analyze, pick the moments, cut, caption, style, export — with the title, description and keywords to publish it with. One Rust engine, two apps: <b>Windows</b> and <b>Android</b>.</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Build&labelColor=000000" alt="Build status" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="License: AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/Platforms-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="Platforms: Windows and Android" />
</p>

**🇬🇧 English** · [🇸🇦 العربية](docs/README.ar.md) · [🇩🇪 Deutsch](docs/README.de.md) · [🇪🇸 Español](docs/README.es.md) · [🇫🇷 Français](docs/README.fr.md) · [🇮🇹 Italiano](docs/README.it.md) · [🇳🇱 Nederlands](docs/README.nl.md) · [🇵🇱 Polski](docs/README.pl.md) · [🇧🇷 Português (Brasil)](docs/README.pt-BR.md) · [🇷🇺 Русский](docs/README.ru.md) · [🇺🇦 Українська](docs/README.uk.md) · [🇹🇷 Türkçe](docs/README.tr.md) · [🇦🇿 Azərbaycanca](docs/README.az.md) · [🇭🇷 Hrvatski](docs/README.hr.md) · [🇭🇺 Magyar](docs/README.hu.md) · [🇮🇩 Bahasa Indonesia](docs/README.id.md) · [🇻🇳 Tiếng Việt](docs/README.vi.md) · [🇹🇭 ไทย](docs/README.th.md) · [🇯🇵 日本語](docs/README.ja.md) · [🇰🇷 한국어](docs/README.ko.md) · [🇨🇳 简体中文](docs/README.zh-Hans.md) · [🇹🇼 繁體中文](docs/README.zh-TW.md) · [🇮🇱 עברית](docs/README.he.md) · [🇮🇷 فارسی](docs/README.fa.md) · [🇮🇳 हिन्दी](docs/README.hi.md) · [🇵🇰 اردو](docs/README.ur.md) · [🇧🇩 বাংলা](docs/README.bn.md)

## What VidPilot is for

- **Shorts, Reels, TikTok — made from your long footage.** The engine watches the material itself: it transcribes what was said, finds the strongest moments, keeps every face in frame with automatic reframing, cuts the pauses and filler words, and can lay the edit to the beat of a song.
- **Long-form video, finished automatically.** The same one flow produces a complete video: cut, captions, looks, export — up to 4K 60.
- **A publish-ready package with every video.** A generated title, description and keywords to go out with the finished file.

> [!NOTE]
> **Where the project stands:** the engine and the analysis pipeline beneath all of this are in place (see *Status*); the one-button orchestration and auto-generated publish metadata are in active development — that is this project's roadmap, and the direction every change here serves.

## Highlights

- 🚫 **No watermarks. No account. No upload.** Your footage never leaves your disk: everything runs on your machine, offline, AI included.
- 🤖 **An engine that edits on its own.** Moments found, people tracked and framed, pauses and fillers cut, beats followed — one click chains it into a finished video (in development across both apps).
- 💬 **Auto-captions** in the language you speak, styled and on the timeline, with per-word highlighting.
- 🗣️ **Text-to-speech and voice cloning** locally, or a voice pulled out of its noise with voice isolation and cleanup.
- 🧍 **Background removal, chroma key, masks** — people and objects cut out for you, on-device.
- ✨ **100+ effects, filters and transitions, 25 sound effects**, keyframes with a curve editor, speed ramps and curves.
- ✂️ **Frame-exact cutting**: multi-track, multi-timeline, ripple, magnetic timeline, undo on every edit.
- 📤 **Export:** H.264, HEVC, AV1 on your machine's own encoders, up to 4K 60 10-bit.
- 🤝 **Scriptable end to end:** a built-in MCP server (`concat --mcp`, [docs/MCP.md](docs/MCP.md)) lets Claude and other AI agents edit projects directly, plus a JSON-RPC API and a CLI.

## Status

| Done | In progress |
| --- | --- |
| One Rust engine, two shipped apps (Windows, Android) — full editor + the automated analysis pipeline (transcript, moments, people/reframe, beats, pauses, fillers) | The one-click production flow on both UIs |
| The automation surfaces: MCP server, JSON-RPC API, CLI, project templates | Auto-generated title, description and keywords |
| 27 languages, local-first, offline AI models | The publish package / upload assistance |

## Build from source

You need Rust 1.95 or newer (see `rust-version` in `src/Cargo.toml`), the FFmpeg 7+ development libraries, cmake and a C++ compiler.

- **Windows:** from [FFmpeg's Windows downloads](https://ffmpeg.org/download.html#build-windows), take BtbN's `win64-gpl-shared` build, unpack it and point `FFMPEG_DIR` at it.
- **Linux:** your distro's FFmpeg if it is version 7 or newer, otherwise a BtbN `shared` build with `FFMPEG_DIR` as on Windows.
- **macOS:** `brew install ffmpeg`.

Then:

```sh
cd src
cargo run -p concat          # the app window
cargo test                    # the test suite
```

For Android: the engine is cross-built with `scripts/ffmpeg-mobile.sh`, `scripts/sherpa-mobile.sh` and `scripts/android-libs.sh`, then `android-native/build-rust.sh` and `./gradlew assembleRelease` — see `android-native/README.md`.

If you change text the interface shows, run `python3 scripts/locales.py` from the repo root. Full details: [CONTRIBUTING.md](CONTRIBUTING.md).

## For AI agents and scripts

VidPilot is built to be driven by agents: an MCP server is built in (`concat --mcp` — one line to set up, [docs/MCP.md](docs/MCP.md)), the same API is served as JSON-RPC, and `concat-cli` drives the engine headless. `AGENTS.md` at the repo root is the binding context for any agent working in this repository.

## Credits and licence

- VidPilot is free software under **[AGPL-3.0-or-later](LICENSE)**.
- It is built on **[Concat](https://github.com/jub0t/Concat)**, the free, open-source video editor by [jub0t](https://github.com/jub0t) — VidPilot is a fork of it, distributed under its own name and mark (see [TRADEMARK.md](TRADEMARK.md)). The Concat name and logo belong to the Concat project.
- The VidPilot name and mark are this project's own: a play triangle flying over a pilot's chevron, in `assets/brand/vidpilot-mark.svg`.
