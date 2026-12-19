# AGENTS.md — VidPilot: context every AI agent must read before touching anything

> **Binding for every AI agent (Claude, GPT, Gemini, Copilot, Cursor, Codex, or any other): read this whole file before planning any change.**
> **هذا الملف ملزم لكل وكيل ذكاء اصطناعي قبل أي تعديل. النسخة العربية الكاملة في القسم الأخير من هذا الملف.**

## 1. Repository identity

- This repository, **`saraturned-boop/Concat`**, is **VidPilot**: the owner's own product — an automated studio for shorts and long-form video — built on **`jub0t/Concat`** (https://github.com/jub0t/Concat), the open-source video editor whose engine it runs. Push all work here (origin), never to upstream.
- VidPilot is free, open-source (AGPL-3.0-or-later), local-first and cross-platform. **One Rust engine, two apps:**
  - **Windows / macOS / Linux**: Slint UI, in crate `src/crates/concat`.
  - **Android**: Kotlin + Jetpack Compose under `android-native/`, running the *same* engine through a UniFFI bridge (crate `src/crates/concat-mobile`). The Android app edits only through the editor's JSON API (`concat-api`).
- The product ships under its own name and mark — **VidPilot** (`assets/brand/vidpilot-mark.svg`, `TRADEMARK.md`); the Concat name and logo belong to the upstream project and are not ours to use.
- Everything runs on-device and offline; the user's footage never leaves their disk. **Never break this** (see R3).
- The editor is already drivable by agents and scripts: a built-in **MCP server** (`concat --mcp`, `docs/MCP.md`), a JSON-RPC API (Settings > Automation / `concat-cli serve`), and a CLI (`concat-cli probe|render|api|serve`).
- **The single most common mistake: the Cargo workspace root is `src/`, not the repo root.** Every `cargo` command must run from `src/`.

## 2. The owner's vision — what all work serves

**VidPilot is the professional, automated content-creation studio.** The vision every change serves:

1. Produce **all types and formats of short-form video (Shorts, Reels, TikTok) and long-form video**, at professional quality.
2. **One click**: a single button that produces a finished, publish-ready video automatically (analyze, pick the best moments, cut, caption, style, export).
3. Auto-generated **title, description and keywords/hashtags** for the produced video.
4. All of it working identically on **both Windows and Android**.

The owner cares **intensely about performance and app speed** on phones and on Windows — see R7; a slow change is a broken change.

Much of the machinery for this vision **already exists** (see section 6). The work ahead is orchestration and completion — **not** building an editor from scratch.

## 3. The seven golden rules

### R1 — Both platforms, always: Windows AND Android

- Every change (feature, fix, UI, setting) must apply to **both** apps. A change that only works on Windows, or only on Android, is not done.
- The architecture decides how:
  - **Engine-level work (Rust crates under `src/crates/`)** is shared automatically by both apps. Prefer this layer, and expose new capability through `concat-api` so the desktop, the phone, the CLI and MCP agents all get it at once.
  - **UI-level work must be implemented twice**: once in Slint (`src/crates/concat/`) and once in Compose (`android-native/app/src/main/java/app/concat/editor/ui/`). If you cannot finish both sides in one session, say so explicitly in your report and in the commit message, and leave a clear note of what is missing on the other platform.
- Never silently skip a platform. Never mark a task complete while one platform is broken or unbuilt.
- Keep the Android app buildable: `./gradlew :app:assembleDebug` (works even without the engine via `FakeEngineBridge`); engine changes additionally need `android-native/build-rust.sh` to keep building.

### R2 — Audit before you build

- **First action for any feature request: search the codebase.** The feature very likely already exists — this is a full professional video editor.
- Read section 6 below (the inventory), `src/README.md`, `docs/MCP.md`, then `grep`/`ripgrep` the `src/crates/` and `android-native/` trees before writing any code.
- Example from the owner: "make the program cut clips automatically." The engine already has: frame-accurate multi-track cutting (split/trim/ripple/magnetic timeline), **and** automated analysis in `concat-footage` (moments = auto-found highlights, people = face tracking, reframe, beats, pauses and filler removal, transcript editing). The correct behaviour is to *find and extend* that system, never to create a parallel "auto-cut" from scratch.
- Report the audit result before implementing: "exists: yes/no, where, what exactly is missing."
- If a feature exists but lacks something, extend it. Do not duplicate it.

### R3 — Safety: every change studied, minimal, non-breaking

- Read the code around your change first. This codebase documents its design decisions in comments (often saying what is deliberately *not* done and why) — read them before changing them.
- Hard constraints that must never be violated:
  - **Local-first and private**: nothing uploads anywhere; no network calls that the owner did not ask for; AI models run on-device.
  - **Project file compatibility** (`concat-doc`): old projects must keep opening.
  - **API contract** (`concat-api`, `concat-mcp`): the window, the phone, the CLI and agents all speak it; do not break it.
  - **Performance and stability**: risky work stays in its own process (`concat-worker`), background jobs go through the one scheduler (`concat-sched`).
- No new dependencies without the owner's explicit approval. Follow the codebase conventions: time is exact `Rational` (never `f64`), arena handles (not pointers), threads (not async), shallow generics, logging through the `log` facade (never stdout/stderr), and an SPDX header on every new source file (section 10).
- Run the checks in section 8 before reporting anything. A change that fails fmt/clippy/tests is not a change, it is a problem.

### R4 — Push EVERY change to GitHub's `main` branch, immediately and always

- **Every change, no matter how small, must land on GitHub on the `main` branch of `origin` (`saraturned-boop/Concat`) as soon as it is finished and verified.** Never batch finished work, never leave it only on the local disk, never end a session with verified work unpushed.
- **Always push to `main` directly.** A finished, verified change is never parked on a side branch: it is committed to `main` and pushed now. Side branches are for the owner's own experiments only — never for delivering finished work.
- "Finished" means: the checks of section 8 pass, **and** the change is on GitHub on `main`. Until it is pushed, the task is not done.
- One coherent change = one commit with a conventional message (`feat(shorts): ...`, `fix(export): ...`, `docs: ...`).
- If `git push` is not available in your environment (no credentials in the sandbox), use the GitHub tooling available to you — the GitHub MCP plugin's `push_files` / `create_or_update_file` tools, which write to `main` directly. The rule is the same: the work lands on GitHub **now**, not later.
- `upstream` = `jub0t/Concat` is read-only. Never push there, never force-push `main`, never commit secrets.

### R5 — Honest reporting

- Report: what already existed, what you changed, how you verified it, what you assumed, and what you did *not* do.
- Distinguish "verified by tests/build" from "should work". Never claim a platform you did not build/test is working.

### R6 — UI preservation: modify what exists, precisely — never delete, never duplicate

The owner's explicit rule: **a catastrophic UI change — deleting an existing interface, or building a new parallel interface for something the app already has — is forbidden.**

- **Never delete or gut an existing UI.** Every pane, dialog, screen, panel, tool, button and setting that exists today must keep existing and working. Removing user-facing functionality is a breaking change, not a refactor.
- **Never build a parallel/duplicate UI** for something the app already has. This is the UI twin of R2: before adding any screen, search for the existing one and **extend it in place**. (The app already has a projects screen, an editor screen, a timeline, captions/speech/voiceover/export/transcript/settings pages on both platforms — see section 4.)
- **Edit surgically.** Change the smallest possible surface: the right file, the right component, the right property. Keep the existing layout, navigation shell, design tokens and wording. Do not restructure, rename or "modernise" working UI as a side effect.
- **New UI is allowed only for genuinely missing things** (e.g. the owner's one-click production flow), and must be integrated into the existing shell and visual language — not a separate window, app or style.
- Concretely, how the UIs are built (know this before touching them):
  - **Desktop (Slint)**: UI in `src/crates/concat/ui/` — `app.slint` (shell), `start.slint`, `dock.slint`, `editor.slint`, `title-bar.slint`, plus `dialogs/`, `inspector/`, `primitives/`, `timeline/`, `workspace/`, and the theme in `ui/theme/` (`theme.slint`, `accent.slint`, `dark.slint`, `light.slint`). Page logic lives in Rust: `src/crates/concat/src/panes/*.rs` (one per page: `start.rs`, `timeline.rs`, `transcript.rs`, `captions.rs`, `speech.rs`, `voiceover.rs`, `export.rs`, `monitor.rs`, `settings.rs`, `project.rs`, `media_bin.rs`, `sounds.rs`, `pace.rs`, `relink.rs`, `server_edit.rs`, `account.rs`). Shared state is published into Slint by `src/crates/concat/src/studio/` (`publish.rs` and friends) — the flow is one-way: engine state → publish → UI. Callbacks are wired in `lib.rs` (`on_window!`). **Every change to a `.slint` property/callback must be mirrored in its Rust wiring — check with `cargo check -p concat`.**
  - **Android (Compose)**: screens in `android-native/app/src/main/java/app/concat/editor/` — `ui/ProjectsScreen.kt`, `ui/editor/EditorScreen.kt` with `ui/editor/` (Timeline, Sheets, SheetParts, Panels, Captions, Speech, Voiceover, Stickers, Catalogue, ClipLook, Cover, PreviewOverlay, EditorViewModel), `ui/settings/SettingsScreen.kt`, `ui/components/`, engine access only through `engine/EngineBridge.kt` (`NativeEngineBridge` = UniFFI; `FakeEngineBridge` = in-memory stand-in), export via `export/`. **`ui/icons/ConcatIcons.kt` is generated — never hand-edit it**; after changing `ui/icons.slint` run `python android-native/scripts/icons_from_slint.py`.
- All user-visible strings go through the locale system (never hardcode); run `python3 scripts/locales.py` after any string change. The app speaks 27 languages including Arabic — keep RTL-safe layouts.
- After any UI change, both apps must still build, and the change must look native to the existing design (section 4).

### R7 — Performance is a hard requirement: Windows AND phones

The owner judges the product largely on **speed**. A change that measurably slows startup, playback, preview scrubbing, export, transcription, or raises memory, is a **broken change even when all tests pass**.

- **Never regress the performance architecture — use it, do not work around it:**
  - Decoding and compositing stay in FFmpeg's optimised code and on the GPU (wgpu compositor shares one device with the window's renderer; a preview frame never leaves the GPU).
  - Heavy/risky work runs out-of-process (`concat-worker`) and through the one scheduler (`concat-sched`); media facts are computed once and cached per file (`concat-footage` store) — never re-analyze what is already stored.
  - ONNX models run through `concat-infer` with the platform accelerator (DirectML on Windows, NNAPI on Android, CoreML on macOS) and a CPU fallback; threads are sized to the machine with two hardware threads left to the window/playback/decoders.
  - Engine style exists for speed: threads, not async; exact `Rational` time; arena handles; shallow generics; no cleverness.
- **Measure on the shipping build, never on the dev build.** Iterate with `cargo run --profile quick -p concat`, but any performance claim comes from `cargo build --profile app -p concat` — the `quick` profile is deliberately unoptimised and proves nothing about speed.
- Keep hot paths (render loop, decode, per-frame effects, export) allocation-light; do not block the UI thread on either platform; long work goes to workers/jobs, not to the window.
- No new dependencies without approval — every dependency costs startup time, binary size and APK size, which matters most on phones.
- On Android, memory is scarce: keep models/jniLibs small, use the existing caches (`MediaCache` LRU), and when export/engine paths change, run the smoke check (`scripts/ci/smoke-android.sh --export ...`).
- If your change could plausibly affect performance, **measure before and after** (export a fixture project, note startup time / export time / memory) and report the numbers honestly in R5.

## 4. The style of the program — know how VidPilot is built and looks

- **Visual language**: dark theme with a lime accent, Inter font (bundled on Android under `res/font`), tokens (surfaces, text, accent, status and clip-kind colours, spacing, radii, motion) defined once in `ui/theme/*.slint` on desktop and mirrored in `android-native/.../ui/theme/Theme.kt` on Android. Keep both in sync when you change a token.
- **Phone layout convention**: preview on top, timeline below, tools along the bottom; editor tools appear as bottom sheets/panels (`Sheets.kt`, `Panels.kt`).
- **Desktop architecture style**: Slint owns the look; Rust `panes/` own page logic; `studio/` owns shared state and publishes it one-way into Slint globals; every edit is a `concat-doc` command (checked, undoable) — the UI never mutates the document directly.
- **Android architecture style**: the app talks only to `EngineBridge`; every request is one `EditorApi.call(json)` plus an events callback; filmstrips/waveforms come through `MediaCache` (LRU); nothing bypasses the API layer.
- **Code style**: comments explain the *why* (and often what is deliberately *not* done and why) — read them, respect them, and write new comments in the same voice. Commit messages are telegraphic and conventional: `feat(shorts): a short keeps the people in its picture`. `missing_docs` is warned and CI runs clippy with `-D warnings`: document public items, keep lints clean.
- **Effects/transitions are data, not code**: each is a folder `src/crates/concat-effects/packages/concat.<name>/` (`effect.toml` + `effect.wgsl`), auto-discovered at compile time — a new effect needs no Rust registration.

## 5. Map of the codebase

| Path | What lives there |
|---|---|
| `src/` | The whole Cargo workspace: the engine and the desktop app. **Run cargo here.** |
| `src/crates/concat-core` | Time (`Rational`), arena, frames, timeline model. The vocabulary; depends on nothing. |
| `src/crates/concat-media` | FFmpeg in/out; the only crate that links FFmpeg. |
| `src/crates/concat-doc` | The edit: document model, every edit as a checked command, undo, project file format. |
| `src/crates/concat-render` | Timeline + timestamp = one frame. Optional wgpu GPU compositor. |
| `src/crates/concat-effects` | Effect packages: manifests, WGSL shaders, FFmpeg audio chains, catalogue. Built-in effects are folders under `packages/concat.<name>/`, auto-discovered at compile time (a new package needs no Rust registration). |
| `src/crates/concat-export` | Timeline to file: flatten, frame-by-frame render loop. |
| `src/crates/concat-api` | The one API dispatcher: JSON requests in, responses and events out. Everything (window, CLI, server, MCP, Android) speaks it. |
| `src/crates/concat-server` | The API on a socket: JSON-RPC lines. |
| `src/crates/concat-cli` | Drive the engine: `probe`, `render`, `api`, `serve`. |
| `src/crates/concat-host` | What the window needs that is not the edit: sessions, project folders, previews, playback, templates, jobs. |
| `src/crates/concat-speech` | Transcription (whisper.cpp in-process), TTS (Kokoro), parakeet hearing, voice isolation, beats. |
| `src/crates/concat-vision` | ONNX models: faces, selfie-segmentation (background removal), stabilize, enhance. |
| `src/crates/concat-infer` | One place a model is opened: ONNX Runtime with DirectML (Windows), NNAPI (Android), CoreML (macOS), CPU fallback. |
| `src/crates/concat-footage` | **The auto-shorts engine**: facts about media (transcript, words, people, shots, beats, sound, pauses, fillers), the `store` that caches them per file, and `edits::Plan` that turns facts into one document command. |
| `src/crates/concat-host/src/recipe.rs` | **The segment recipe**: what the automation applies to every video made of the chosen content kind — the frame, the fill or fit, the background (the person's own still or video, kept inside the database), the text overlays, the music, the effect packages, the volumes. Data, not code: `config/production/<kind>/recipe.json` + its assets, additive across builds, one recipe per kind, new kinds need no change to it. |
| `src/crates/concat-host/src/channel.rs` | **The person's channels**: one channel per thing they make, each with its own recipe, its own pool of clips and its own made-list — registry `channels.json`, folder `channels/<id>/`, made content `segments/<id>/` (the fetched library, the projects, the written videos). A channel starts from the kind's own recipe when one is there; removal takes the channel and leaves the made videos. |
| `src/crates/concat-host/src/sources.rs` | **The clips a channel makes its videos of**: the pool of direct download links (`sources.json`), the no-repeat record (`history.json`), the random pick (uniform, entropy-seeded, per-user because the history is the person's own database), and the fetch into the channel's library with the models' own resume-capable download. |
| `src/crates/concat-host/src/automate.rs` | **The production core**: `produce(dirs, scope, clip, folder, name)` — a clip arrives and the recipe is applied whole, making and saving a finished project of it — and `generate(dirs, channel, cancel, progress)`, the one press: a clip picked at random from the channel's pool, fetched, made, written as a video beside the project, and the clip written down as made the moment its project exists. Every step a checked command through a session, the way every edit in this app is made. |
| `src/crates/concat-stretch` | Audio stretched without changing pitch (phase vocoder). |
| `src/crates/concat-text` | Text shaping, colour glyphs. |
| `src/crates/concat-sched` | The one scheduler for background jobs. |
| `src/crates/concat-worker` | Risky work (FFmpeg, whisper, ONNX, encoders) in a separate process. |
| `src/crates/concat-log` | The log file every run writes. |
| `src/crates/concat-mcp` | The MCP server (`concat --mcp`), tools + schemas generated from the API types. |
| `src/crates/concat-mobile` | The engine for Android via UniFFI (`EditorApi`, `Preview`, `ApiEvents`). |
| `src/crates/concat-import` | Opening projects saved by an earlier Concat. |
| `src/crates/concat-corpus` | The test corpus runner (golden-frame cases in `src/corpus/cases/`). |
| `src/crates/concat` | **The desktop app**: Slint UI (`ui/`), studio (`studio/`), pages (`panes/`). |
| `android-native/` | **The Android app**: Kotlin + Compose. UI in `app/src/main/java/app/concat/editor/ui/`, engine bridge in `engine/`, export in `export/`, fake bridge for UI-only dev in `FakeEngineBridge.kt`. |
| `docs/MCP.md` | How to point an MCP client at VidPilot; the tool list. |
| `models/manifest.toml` | Every downloadable model (checked by CI). |
| `scripts/locales.py`, `scripts/models.py` | String and model inventories (CI-checked). |
| `scripts/vidpilot_build.py`, `scripts/vidpilot_identity.py` | **The VidPilot Build Tool** (section 8a) and the fixed identity it stands on. |

Dependency arrows point one way (`src/README.md`): if you ever want `concat-core` to depend on `concat-media`, something is in the wrong crate.

## 6. What already exists — do NOT rebuild any of this

**Cutting and editing (professional, frame-accurate):** multi-track, multi-timeline; magnetic timeline; split, trim, ripple, merge; exact `Rational` time; every edit a checked command with undo/redo; keyframes (position, scale, rotation, opacity, volume, effect parameters) with a curve editor; speed ramps and curves, freeze frames, reverse; masks, chroma key, blend modes, crop, flips, picture-in-picture; titles and shapes with per-word styling; 27 languages including Arabic presets.

**The automated shorts pipeline (already in the code, engine side):**
- `concat-footage::transcript` — what was said, with word timestamps (whisper.cpp / parakeet, on-device).
- `concat-footage::moments` — automatically found highlight moments: "a long video is turned into shorts".
- `concat-footage::people` + `reframe` — faces found, a short keeps its people in frame (auto-reframe).
- `concat-footage::shots`, `beats` (clip layout synced to a song), `sound` (loudness facts).
- `concat-footage::pauses` + `fillers` — cut pauses and filler words; the Transcript page edits the video by editing its text.
- `concat-footage::store` — facts cached per media file; nothing is ever analyzed twice.
- `concat-footage::edits::Plan` — turns facts into one document command, so desktop, phone and agent make the same edit with one undo.
- Desktop UI for this: `src/crates/concat/src/panes/transcript.rs` (Transcript page). Android UI references it in `Timeline.kt`, `EditorScreen.kt`, `Sheets.kt`.

**The channels, the segment recipe and the production core (engine side, complete):** a channel is one thing the person makes — its own pool of direct download links, its own recipe, its own made-list (`concat-host::channel`, `concat-host::sources`). The recipe (`concat-host::recipe`) is the channel's own — what is applied to every video it makes: the frame (zero-and-zero is *the clip as it is*, the owner's own default), fill/fit, the person's background, text overlays, music, effects, volumes — saved in the database as it is changed. `concat-host::automate::produce` makes the project of a clip under a recipe, and `automate::generate` is the one press: pick a random *unmade* clip of the pool (the no-repeat record is the person's own database, so the pick is per-user), fetch it into the channel's library, make and save the project, write the video beside it, remember the project in the recents. Desktop UI: the channels row on the launch screen (cards with Generate and a stop, the add-a-channel sheet, the channel's own sheet — pool, link form, Tune, Remove with a confirm), and the Settings sheet's Production page, which edits the chosen channel's recipe through a chooser at its head (the launch screen's follow-up question — "tune each segment, or the defaults" — opens it after the first-run choice). The Android UI for all of this exists too, and the API surface as well: `concat-api` serves `channel.list`/`make`/`rename`/`remove`/`sources`/`source.add`/`source.remove`/`recipe.get`/`recipe.set`/`recipe.keep`/`generate`/`cancel` — the one press as a job, reported as `channel.progress` and ended by `channel.done` or `channel.failed`, one press at a time — the MCP server carries the same as its channel tools, and the phone's launch screen holds the channels row (cards with Generate and a stop, the add-a-channel sheet, the channel's own sheet with pool, link form, Tune and Remove-with-confirm) with its own first-run choice and follow-up question, and the Settings screen opens on the Production page, the channel chooser and the recipe editor — the same words, the same locale files. What the recipe deliberately does not hold: anything that depends on the clip rather than the channel — trims, speeds, per-knob effect values, captions (they follow what each clip *says*, made by the transcription side per project). That is the audit's answer, and the boundary it drew is the difference between a recipe and a project.

**Captions and speech:** auto-captions in the spoken language, styled caption looks, per-word "keyword" styling (note: "keyword" in this codebase means styled caption words — *not* SEO keywords), subtitle files in and out (SRT); voice isolation; voice cleanup (denoise, enhance, level); voiceover recording; TTS (Kokoro, local, many languages) and voice cloning; beats detection.

**Vision (on-device):** background removal (selfie-segmentation), face detection, stabilize, enhance (restore soft/old footage, upscale to 2K). Models: `src/crates/concat-vision/models/*.onnx` (faces, selfie-segmentation).

**Effects:** 100+ effects, filters and transitions, 25 sound effects — all as package folders under `src/crates/concat-effects/packages/concat.<name>/`, auto-discovered at compile time.

**Export:** H.264 / HEVC / AV1, hardware encoders, up to 4K 60, 10-bit colour; proxies for smooth 4K scrubbing; export as jobs with progress events.

**Automation surfaces:** MCP server (`concat --mcp`, `docs/MCP.md`: projects, timeline_read, media, clips, titles, keyframes, effects, `edit_apply`, templates, export, `preview_frame`...); JSON-RPC on a socket; CLI; project templates (`template_list` / `template_instantiate`).

**Robustness:** risky work in a separate process (`concat-worker`), one scheduler (`concat-sched`), full log files (`concat-log`), CPU rendering fallback when the GPU gives up.

## 7. What does NOT exist yet — the roadmap (the owner's vision)

1. **One-click production**: a single press that chains the existing pieces into one automatic flow. Engine-side it exists whole (`automate::generate`: the random no-repeat pick, the fetch, the recipe applied, the video written); the desktop's launch screen carries it on every channel's card and sheet. The phone carries it too, and the API serves it to agents: `channel.generate` over `concat-api` and the MCP tools, the phone's channels row on its launch screen.
2. **Auto title, description and keywords/hashtags** for publishing (SEO metadata generated from the video's transcript/content). This does **not** exist. Constraint: local-first — prefer on-device generation (the app already runs ONNX models and whisper); any cloud-based generation must be explicitly approved by the owner first.
3. **Publishing assistance**: preparing/uploading to platforms or producing a ready "publish package".
4. **Shorts format presets** (9:16, 1080x1920, etc.) as one-tap templates — the template system already supports arbitrary dimensions.

Before building any of these, audit again (R2): some pieces may have landed since this file was written.

## 8. Commands you will actually run

```sh
# Desktop (all cargo commands run from src/):
cd src
cargo run --profile quick -p concat   # the editor, fast iteration build (a first build takes minutes; that is normal)
cargo check -p concat                 # catches Slint UI <-> Rust wiring errors; run even for pure-Rust changes
cargo fmt --check                     # what CI checks
cargo clippy --all-targets -- -D warnings
cargo test
cargo test -p concat-effects -p concat-export -p concat-render -p concat-doc --features gpu   # shader/GPU changes; the only thing that catches real pipeline errors in .wgsl
cargo build --profile app -p concat   # the shipping binary — the only build any speed claim may be made on
cargo run -p concat-cli -- probe some-video.mp4      # headless engine
cargo run -p concat-cli -- serve                     # the JSON-RPC API on a socket
```

```sh
# Strings and models (run from the repo root):
python3 scripts/locales.py            # after adding/changing any UI string (CI checks the inventory)
python3 scripts/models.py --check     # after touching models/manifest.toml or an engine model table
```

```sh
# Android (one-time env: Android SDK + NDK, JDK 17, cargo-ndk):
cd src
scripts/ffmpeg-mobile.sh aarch64-linux-android
scripts/sherpa-mobile.sh aarch64-linux-android
scripts/android-libs.sh aarch64-linux-android
cd ../android-native
./build-rust.sh release              # the engine + UniFFI bindings (slow; CI does this)
./gradlew assembleRelease             # the APK
./gradlew :app:assembleDebug          # UI-only build, any machine, runs the in-memory FakeEngineBridge
python android-native/scripts/icons_from_slint.py   # after changing src/crates/concat/ui/icons.slint
```

Useful docs: `src/README.md` (engine map), `docs/MCP.md` (drive the app as an agent), `CONTRIBUTING.md` (checks and licence terms), `scripts/editor-preview-sop.md` (preview workflow).

## 8a. The VidPilot Build Tool — `scripts/vidpilot_build.py`

One entry point for building the product, on any machine or cloud sandbox that has Python 3 (standard library only, no dependencies):

```sh
python3 scripts/vidpilot_build.py doctor            # everything checked, nothing built (fast, safe)
python3 scripts/vidpilot_build.py build android     # the Android APK (engine + Compose app)
python3 scripts/vidpilot_build.py build pc          # the desktop app (cargo --profile app)
python3 scripts/vidpilot_build.py verify [artifact] # errors and problems in an APK / exe / bundle
python3 scripts/vidpilot_build.py smoke [bundle]    # the repo's own smoke scripts on a build
python3 scripts/vidpilot_build.py signing init|verify|show
```

**The rule: never build unless the owner asks.** The agent never runs `build`/`smoke` unless the owner's message explicitly asks for a build. `doctor`, `verify` and `signing verify` are always safe, cheap (nothing is compiled), and the right way to check the project and the environment before reporting. When a build is asked for, it goes through this tool — not raw commands — because the tool adds the pre-flight checks, the fixed signing and the resource limits.

**The fixed identity (never, ever change it).** `scripts/vidpilot_identity.py` is the single source of truth:

- the Android application id `app.vidpilot.studio`, invented once, never changed — doctor verifies `build.gradle.kts` says it and refuses to build on drift;
- the release keystore committed to the repository (`build/signing/vidpilot-release.keystore.b64`) and pinned by SHA-256 — every release APK is signed with this same key on every machine, so one build always installs over another. The password is a public constant, not a secret: the key travels with the code by design.

Never regenerate, never replace, never "fix" a fingerprint mismatch by making a new key — that orphans every installed VidPilot. A mismatch means something is wrong; investigate and report it.

Light on the machine: parallelism capped below the core count (`--jobs` overrides), children run nice'd, gradle runs `--no-daemon`, nothing is ever cleaned, every build logs to `build/logs/`, artifacts land in `dist/`.

## 9. Definition of Done — all boxes must be true

1. [ ] **Audited first (R2):** searched for an existing implementation; extended it instead of duplicating it.
2. [ ] **Both platforms (R1):** engine-level change, or implemented in both Slint and Compose; anything left unfinished is named.
3. [ ] **UI preserved (R6):** nothing deleted or gutted; no parallel/duplicate UI; existing screens extended in place; design tokens and locales respected; both apps build.
4. [ ] **Performance held (R7):** no unmeasured risk to speed or memory on Windows or phones; hot paths clean; measured on the `app` profile if relevant.
5. [ ] **Checks green (R3):** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (from `src/`); `cargo check -p concat` if any `.slint` wiring changed; `scripts/locales.py` if strings changed; `scripts/models.py --check` if models changed; the Android app still builds if engine or Android code changed.
6. [ ] **Conventions kept (R3):** exact `Rational` time, arena handles, threads not async, `log` facade, SPDX headers, no new dependencies without approval, nothing uploads anywhere.
7. [ ] **Pushed now (R4):** committed and pushed to `main` on `saraturned-boop/Concat` immediately after verification.
8. [ ] **Reported honestly (R5):** what existed, what changed, how verified, what remains.

## 10. Licence, trademark, upstream

- The code is **AGPL-3.0-or-later**. Every new source file starts with:
  ```
  // SPDX-License-Identifier: AGPL-3.0-or-later
  // SPDX-FileCopyrightText: 2026 Jareer Abdullah
  ```
  Use it exactly as it is; do not add your own copyright line.
- Third-party code brought in must be permissively licensed (MIT, BSD, Apache-2.0, zlib, ISC...). No GPL/AGPL/LGPL code can be merged.
- **Trademark:** the Concat name and logo are *not* covered by the AGPL grant (`TRADEMARK.md`) — which is why this fork ships as **VidPilot**, under its own name and mark. The VidPilot name and mark are the owner's own; see `TRADEMARK.md`.
- `CLA.md` / `CONTRIBUTING.md` terms apply to contributions sent *upstream* to `jub0t/Concat`. Work on this fork is the owner's own product under AGPL.

---

# النسخة العربية — سياق مشروع VidPilot لأي وكيل ذكاء اصطناعي (ملزمة أيضاً)

> **أيها الوكيل:** قبل أي تعديل أو تحسين في هذا البرنامج، اقرأ هذا الملف كاملاً. هذه قواعد المالك، وهي ملزمة.

## 1. هوية المستودع

- هذا المستودع (**`saraturned-boop/Concat`**) هو منتج المالك **VidPilot**: استوديو آلي للمقاطع القصيرة والفيديو الطويل، مبنيّ على **`jub0t/Concat`** (محرك المحرر مفتوح المصدر الذي يعمل عليه). كل العمل يُدفع إلى هنا (origin)، ولا يُدفع أبداً إلى المستودع الأصلي (upstream).
- VidPilot مجاني ومفتوح المصدر (AGPL-3.0)، محلي أولاً، وعبر المنصات. **محرك Rust واحد وتطبيقان:**
  - **ويندوز / ماك / لينكس**: واجهة Slint في الحزمة `src/crates/concat`.
  - **أندرويد**: Kotlin + Jetpack Compose في `android-native/`، وتشغيل نفس المحرك عبر جسر UniFFI (`src/crates/concat-mobile`)، والتطبيق يعدّل فقط عبر واجهة JSON API.
- المنتج يُوزَّع باسمه وعلامته الخاصة — **VidPilot** (`assets/brand/vidpilot-mark.svg`، `TRADEMARK.md`)؛ اسم Concat وشعاره ملك للمشروع الأصلي وليس لنا استخدامهما.
- كل شيء يعمل على الجهاز وبدون إنترنت؛ ملفات المستخدم لا تترك جهازه أبداً. **لا تكسر هذه القاعدة أبداً.**
- المحرر قابل للتشغيل بواسطة الوكلاء: خادم **MCP** مدمج (`concat --mcp`، الشرح في `docs/MCP.md`)، وواجهة JSON-RPC، وسطر أوامر (`concat-cli`).
- **الخطأ الأكثر شيوعاً: جذر مساحة عمل Cargo هو `src/` وليس جذر المستودع.** كل أوامر `cargo` تُنفَّذ من داخل `src/`.

## 2. رؤية المالك — كل العمل يخدمها

**VidPilot هو هذا الاستوديو الاحترافي الآلي لإنشاء المحتوى.** الرؤية التي يخدمها كل العمل:

1. إنتاج **كل أنواع وأشكال محتوى الشورتس (Shorts/Reels/TikTok) والفيديوهات الطويلة** بجودة احترافية.
2. **بضغطة زر واحدة**: زر واحد ينتج فيديو جاهزاً للنشر تلقائياً (تحليل، اختيار أفضل اللحظات، قص، ترجمات، تنسيق، تصدير).
3. توليد **العنوان والوصف والكلمات المفتاحية** للفيديو المنتَج تلقائياً.
4. كل ذلك يعمل بالتساوي على **ويندوز وأندرويد معاً**.

المالك يهتم **اهتماماً شديداً بالأداء وسرعة التطبيق** على الهواتف وعلى ويندوز — انظر القاعدة 7؛ التعديل الذي يُبطئ البرنامج يُعد تعديلاً مكسوراً.

معظم هذه القدرات **موجودة فعلاً** (القسم 6). العمل المطلوب هو التنسيق والإكمال — **وليس** بناء محرر من الصفر.

## 3. القواعد الذهبية السبع

### القاعدة 1 — المنصتان معاً دائماً: ويندوز وأندرويد

- كل تعديل (ميزة، إصلاح، واجهة، إعداد) يجب أن يطبق **على النسختين معاً**. التعديل الذي يعمل على ويندوز فقط أو أندرويد فقط يُعد غير منجز.
- المعمارية تحدد الطريقة:
  - **العمل على مستوى المحرك (حزم Rust في `src/crates/`)** تستفيده منه النسختان تلقائياً — هذه الطبقة المفضلة: أضف القدرة في المحرك واعرضها عبر `concat-api` فتحصل عليها واجه الحاسوب والهاتف وسطر الأوامر ووكلاء MCP دفعة واحدة.
  - **العمل على مستوى الواجهة يجب تنفيذه مرتين**: مرة في Slint (`src/crates/concat/`) ومرة في Compose (`android-native/app/src/main/java/app/concat/editor/ui/`). إن لم تستطع إكمال الجانبين في جلسة واحدة، فصرّح بذلك صراحةً في تقريرك وفي رسالة الالتزام، واترك ملاحظة واضحة عن الناقص في المنصة الأخرى.
- لا تتجاوز منصة بصمت أبداً، ولا تعلن إنجاز مهمة ومنصة واحدة معطلة أو غير مبنية.
- حافظ على قابلية بناء تطبيق أندرويد: `./gradlew :app:assembleDebug` (يعمل حتى بدون المحرك عبر `FakeEngineBridge`)، وتغييرات المحرك تحتاج إضافةً بناء `android-native/build-rust.sh`.

### القاعدة 2 — افحص قبل أن تبني

- **أول إجراء عند طلب أي ميزة: ابحث في الكود.** الميزة موجودة على الأرجح — هذا محرر فيديو احترافي كامل.
- اقرأ قائمة الموجود (القسم 6)، ثم `src/README.md` و`docs/MCP.md`، ثم ابحث (`grep`/ripgrep) في `src/crates/` و`android-native/` قبل كتابة أي سطر.
- مثال المالك: "اجعل البرنامج يقص المقاطع تلقائياً". المحرك يملك فعلاً: قصاً احترافياً دقيقاً بالإطار (تقسيم/تشذيب/ripple/خط زمني مغناطيسي متعدد المسارات)، **وكذلك** تحليلاً آلياً في `concat-footage` (لحظات = إبراز مقاطع تلقائياً، أشخاص = تتبع الوجوه، إعادة تأطير تلقائية، إيقاعات، إزالة السكتات وحشو الكلام، التحرير عبر النص). الصواب هو *العثور على هذا النظام وتوسيعه*، لا إنشاء "قص تلقائي" موازٍ من الصفر.
- أعلن نتيجة الفحص قبل التنفيذ: "موجود: نعم/لا، أين، وما الناقص بالتحديد".
- إن كانت الميزة موجودة لكنها ناقصة شيئاً، فوسّعها ولا تكرّرها.

### القاعدة 3 — الأمان: كل تعديل مدروس، محدود، دون كسر

- اقرأ الكود المحيط بتعديلك أولاً؛ هذا الكود يوثّق قرارات تصميمه في التعليقات (وغالباً يشرح ما هو *متعمد عدم* فعله وسببه) — اقرأها قبل تغييرها.
- قيود صارمة لا تُخترق:
  - **محلي وخاص**: لا شيء يُرفع إلى الإنترنت، ولا استدعاءات شبكية لم يطلبها المالك، ونماذج الذكاء الاصطناعي تعمل على الجهاز.
  - **توافق ملفات المشاريع** (`concat-doc`): المشاريع القديمة يجب أن تستمر في الفتح.
  - **عقد الواجهة البرمجية** (`concat-api`, `concat-mcp`): الحاسوب والهاتف وسطر الأوامر والوكلاء يتحدثون بها؛ لا تكسرها.
  - **الأداء والاستقرار**: الأعمال الخطرة تبقى في عملية منفصلة (`concat-worker`)، والأعمال الخلفية عبر المجدول الواحد (`concat-sched`).
- لا تبعيات جديدة دون موافقة المالك الصريحة. والتزم عادات الكود: الوقت `Rational` دقيق (وليس `f64` أبداً)، مقابض Arena (لا مؤشرات)، خيوط لا async، السجلات عبر واجهة `log` (ليس stdout)، وترويسة SPDX في كل ملف جديد (القسم 10).
- نفّذ فحوصات القسم 8 قبل الإبلاغ عن أي شيء. التعديل الذي يفشل في fmt/clippy/الاختبارات ليس تعديلاً، بل مشكلة.

### القاعدة 4 — ادفع كل تغيير إلى فرع `main` على GitHub فوراً ودائماً

- **كل تغيير، مهما كان صغيراً، يجب أن يصل إلى GitHub على فرع `main` في `origin` (`saraturned-boop/Concat`) فور انتهائه والتحقق منه.** لا تجميع للعمل المنجز، ولا تركه على القرص المحلي فقط، ولا إنهاء جلسة وعمل متحقق منه غير مدفوع.
- **ادفع دائماً إلى `main` مباشرة.** التغيير المنجز المتحقق منه لا يُركن على فرع جانبي أبداً: يُلتزم على `main` ويُدفع الآن. الفروع الجانبية لتجارب المالك الخاصة فقط — وليست أبداً لتسليم العمل المنجز.
- "منجز" يعني: فحوصات القسم 8 ناجحة **و**التغيير على GitHub على فرع `main`. قبل الدفع، المهمة ليست منتهية.
- تغيير مترابط واحد = دفعة واحدة برسالة تقليدية (`feat(...)`، `fix(...)`، `docs: ...`).
- إن لم يكن `git push` متاحاً في بيئتك (لا مفاتيح اعتماد في بيئة التنفيذ)، استخدم أدوات GitHub المتاحة لك — أدوات إضافة GitHub في الـ MCP (`push_files` / `create_or_update_file`) وهي تكتب على `main` مباشرة. القاعدة واحدة: العمل يصل إلى GitHub **الآن**، لا لاحقاً.
- `upstream` = `jub0t/Concat` للقراءة فقط. لا تدفع إليه أبداً، ولا تستخدم force-push على الفرع الرئيس، ولا تلتزم أسراراً أو مفاتيح.

### القاعدة 5 — تقرير صادق

- أبلغ: ما الذي كان موجوداً، ما الذي غيّرته، كيف تحققت، ما الذي افترضته، وما الذي *لم* تفعله.
- ميز بين "متحقق بالاختبارات/البناء" و"يفترض أن يعمل". لا تدّعِ أبداً أن منصة لم تبنها ولم تختبرها تعمل.

### القاعدة 6 — حماية الواجهات: عدّل الموجود بدقة — لا حذف، ولا تكرار

القاعدة الصريحة من المالك: **التغيير الكارثي على الواجهات — حذف واجهة موجودة، أو بناء واجهة جديدة موازية لشيء يملكه البرنامج أصلاً — ممنوع تماماً.**

- **لا تحذف واجهة موجودة ولا تفرغها أبداً.** كل لوحة وحوار وشاشة وأداة وزر وإعداد موجود اليوم يجب أن يبقى موجوداً وعاملاً. إزالة وظيفة يراها المستخدم كسرٌ للتغيير، لا "إعادة تنظيم".
- **لا تبني واجهة موازية مكررة** لشيء يملكه البرنامج أصلاً. هذا هو التوأم الواجهي للقاعدة 2: قبل إضافة أي شاشة، ابحث عن الموجودة و**وسّعها في مكانها**. (البرنامج يملك أصلاً: شاشة المشاريع، شاشة المحرر، الخط الزمني، صفحات الترجمات/الكلام/التعليق الصوتي/التصدير/النسخ/الإعدادات على المنصتين معاً — انظر القسم 4.)
- **عدّل جراحياً.** غيّر أصغر مساحة ممكنة: الملف الصحيح، المكوّن الصحيح، الخاصية الصحيحة. حافظ على التخطيط الحالي وهيكل التنقل ورموز التصميم وصياغة النصوص. لا تعيد الهيكلة ولا التسمية ولا "التحديث" للواجهات العاملة كأثر جانبي.
- **الواجهة الجديدة مسموحة فقط لما هو ناقص فعلاً** (مثل مسار الإنتاج بضغطة الزر الواحدة)، ويجب أن تندمج في الهيكل واللغة البصرية الموجودين — لا كنافذة أو تطبيق أو ستايل منفصل.
- عملياً، هكذا تُبنى الواجهتان (اعرف هذا قبل لمسهما):
  - **الحاسوب (Slint)**: الواجهة في `src/crates/concat/ui/` — `app.slint` (الهيكل)، `start.slint`، `dock.slint`، `editor.slint`، `title-bar.slint`، بالإضافة إلى `dialogs/` و`inspector/` و`primitives/` و`timeline/` و`workspace/`، والثيم في `ui/theme/` (`theme.slint`، `accent.slint`، `dark.slint`، `light.slint`). منطق الصفحات في Rust: `src/crates/concat/src/panes/*.rs` (ملف لكل صفحة). الحالة المشتركة تُنشر إلى Slint عبر `src/crates/concat/src/studio/` (`publish.rs` وأخواتها) — التدفق باتجاه واحد: حالة المحرك → نشر → واجهة. الربط في `lib.rs` عبر `on_window!`. **كل تغيير في خاصية/استدعاء `.slint` يجب أن ينعكس في ربط Rust — تحقق بـ `cargo check -p concat`.**
  - **أندرويد (Compose)**: الشاشات في `android-native/app/src/main/java/app/concat/editor/` — `ui/ProjectsScreen.kt`، `ui/editor/EditorScreen.kt` مع `ui/editor/` (Timeline، Sheets، SheetParts، Panels، Captions، Speech، Voiceover، Stickers، Catalogue، ClipLook، Cover، PreviewOverlay، EditorViewModel)، `ui/settings/SettingsScreen.kt`، `ui/components/`، والوصول للمحرك فقط عبر `engine/EngineBridge.kt` (`NativeEngineBridge` = UniFFI؛ `FakeEngineBridge` = بديل في الذاكرة)، والتصدير عبر `export/`. **ملف `ui/icons/ConcatIcons.kt` مولَّد آلياً — لا تعدّله يدوياً أبداً**؛ بعد تغيير `ui/icons.slint` نفّذ `python android-native/scripts/icons_from_slint.py`.
- كل نص يراه المستخدم يمر عبر نظام الترجمة (لا نصوص مضمّنة أبداً)؛ بعد أي تغيير نصي نفّذ `python3 scripts/locales.py`. التطبيق يتحدث 27 لغة منها العربية — حافظ على تخطيطات آمنة للاتجاه من اليمين لليسار.
- بعد أي تعديل واجهات، يجب أن يبقى التطبيقان قابلين للبناء، وأن يبدو التغيير جزءاً طبيعياً من التصميم الحالي (القسم 4).

### القاعدة 7 — الأداء شرط صارم: ويندوز والهواتف

المالك يحكم على المنتج إلى حد كبير بـ**السرعة**. التعديل الذي يُبطئ بشكل ملموس بدء التشغيل أو التشغيل أو التمرير في المعاينة أو التصدير أو النسخ، أو يرفع استهلاك الذاكرة، هو **تعديل مكسور حتى لو نجحت كل الاختبارات**.

- **لا تتراجع أبداً عن معمارية الأداء — استخدمها ولا تلتف حولها:**
  - فك الترميز والتركيب يبقيان في كود FFmpeg المحسّن وعلى الـ GPU (مُركِّب wgpu يتقاسم الجهاز نفسه مع عارض النافذة؛ إطار المعاينة لا يترك الـ GPU).
  - الأعمال الثقيلة/الخطرة تعمل خارج العملية (`concat-worker`) وعبر المجدول الواحد (`concat-sched`)؛ وقائع الوسائط تُحسب مرة واحدة وتُخزَّن لكل ملف (`concat-footage` store) — لا تعيد تحليل ما هو مخزّن أبداً.
  - نماذج ONNX تمر عبر `concat-infer` مع مُسرِّع المنصة (DirectML على ويندوز، NNAPI على أندرويد، CoreML على ماك) وبديل CPU؛ الخيوط مضبوطة على الجهاز مع ترك خيطين عتاديين للنافذة والتشغيل ووحدات فك الترميز.
  - أسلوب المحرك موجود من أجل السرعة: خيوط لا async، وقت `Rational` دقيق، مقابض Arena، أنماط عامة سطحية، لا ذكاء زائد.
- **قِس على نسخة الإصدار، لا على نسخة التطوير.** جرّب بـ `cargo run --profile quick -p concat`، لكن أي ادعاء أداء يأتي من `cargo build --profile app -p concat` — نسخة quick غير محسّنة عمداً ولا تثبت شيئاً عن السرعة.
- حافظ على المسارات الساخنة (حلقة العرض، فك الترميز، التأثيرات الإطارية، التصدير) خفيفة التخصيصات؛ لا تسدّ خيط الواجهة على أي منصة؛ العمل الطويل يذهب للعمال/المهام لا للنافذة.
- لا تبعيات جديدة دون موافقة — كل تبعية تكلّف وقت بدء وحجم ملف وحجم APK، وهذا أهم على الهواتف.
- على أندرويد الذاكرة محدودة: حافظ على صغر النماذج وjniLibs، استخدم التخزينات المؤقتة الموجودة (`MediaCache` LRU)، وعند تغيير مسارات التصدير/المحرك شغّل الفحص (`scripts/ci/smoke-android.sh --export ...`).
- إن كان تعديلك قد يؤثر على الأداء ولو افتراضياً، **قِس قبل وبعد** (صدّر مشروعاً تجريبياً، دوّن وقت البدء/وقت التصدير/الذاكرة) وأبلغ الأرقام بصدق (القاعدة 5).

## 4. ستايل البرنامج — اعرف كيف بُني VidPilot وكيف يبدو

- **اللغة البصرية**: ثيم داكن بلمسة لون لايم، خط Inter (مضمّن على أندرويد في `res/font`)، الرموز (الأسطح، النص، اللون المميز، ألوان الحالة وأنواع المقاطع، التباعد، الانحناءات، الحركة) معرّفة مرة واحدة في `ui/theme/*.slint` على الحاسوب ومقابلة في `android-native/.../ui/theme/Theme.kt` على أندرويد. أبقِ الاثنين متزامنين عند تغيير رمز.
- **اصطلاح تخطيط الهاتف**: المعاينة في الأعلى، الخط الزمني أسفلها، الأدوات أسفل الشاشة؛ أدوات المحرر تظهر كأوراق سفلية/لوحات (`Sheets.kt`، `Panels.kt`).
- **أسلوب معمارية الحاسوب**: Slint يملك المظهر؛ حزم Rust في `panes/` تملك منطق الصفحات؛ `studio/` تملك الحالة المشتركة وتنشرها باتجاه واحد إلى Slint؛ كل تعديل أمر `concat-doc` (مُتحقق منه وقابل للتراجع) — الواجهة لا تعدّل المستند مباشرة أبداً.
- **أسلوب معمارية أندرويد**: التطبيق يتحدث فقط مع `EngineBridge`؛ كل طلب استدعاء `EditorApi.call(json)` واحد مع استدعاء أحداث؛ شرائح الفيلم وموجات الصوت عبر `MediaCache` (LRU)؛ لا شيء يتجاوز طبقة الـ API.
- **أسلوب الكود**: التعليقات تشرح *السبب* (وكثيراً ما هي *متعمدة عدم* فعل شيء وسبب ذلك) — اقرأها واحترمها واكتب تعليقاتك الجديدة بنفس النبرة. رسائل الالتزام تلغرافية تقليدية: `feat(shorts): a short keeps the people in its picture`. التحقق من الوثائق مفعّل (`missing_docs`) وCI يشغّل clippy مع `-D warnings`: وثّق العناصر العامة وأبقِ التحذيرات نظيفة.
- **التأثيرات والانتقالات بيانات لا كود**: كل واحد مجلد `src/crates/concat-effects/packages/concat.<name>/` (`effect.toml` + `effect.wgsl`)، يُكتشف تلقائياً عند البناء — التأثير الجديد لا يحتاج تسجيلاً في Rust.

## 5. خريطة الكود

انظر الجدول في القسم الإنجليزي أعلاه — المسارات والوصف كما هي بالضبط. أهم ما في الخريطة:

- المحرك: حزم Rust في `src/crates/` (الأساس `concat-core`، الوسائط `concat-media`، المستند والأوامر `concat-doc`، العرض `concat-render`، التأثيرات `concat-effects`، التصدير `concat-export`، الواجهة الموحدة `concat-api`، خادم المقابس `concat-server`، سطر الأوامر `concat-cli`، الطبقة المضيفة `concat-host`، الكلام والنسخ `concat-speech`، الرؤية `concat-vision`، الاستدلال `concat-infer`، **محرك الشورتس `concat-footage`**، تمديد الصوت `concat-stretch`، النص `concat-text`، المجدول `concat-sched`، العمليات المنفصلة `concat-worker`، السجلات `concat-log`، خادم MCP `concat-mcp`، جسر أندرويد `concat-mobile`).
- **القنوات ووصفة المقطع ونواة الإنتاج (في الطبقة المضيفة):** القناة هي شيء واحد يصنعه المالك — قائمة مقاطعها بروابط التحميل المباشر، ووصفتها، وسجل ما صُنع منها (`concat-host::channel` و`concat-host::sources`)، والوصفة (`recipe.rs`) صارت ملك القناة نفسها، وافتراضها الجديد «المقطع كما هو» (إطار 0×0). `concat-host/src/automate.rs` يضم `produce` (مقطع + وصفته ← مشروع جاهز محفوظ) و`generate` (الضغطة الواحدة: اختيار عشوائي من غير المصنوع، جلب، إنتاج، كتابة الفيديو، تسجيل المقاطع المصنوعة). واجهة الحاسوب: صف القنوات في شاشة البدء ببطاقة لكل قناة وزر التوليد، وصفحة «الإنتاج» في الإعدادات تُحرِّر وصفة القناة المختارة. واجهة أندرويد لكل هذا موجودة كذلك، مع سطح الـAPI نفسه: يقدّم `concat-api` القنوات كلها (`channel.list`/`make`/`rename`/`remove`/`sources`/`source.add`/`source.remove`/`recipe.get`/`recipe.set`/`recipe.keep`/`generate`/`cancel` — الضغطة الواحدة وظيفة تُبلَّغ بتقدمها وتُختم بنجاحها أو فشلها، واحدة في كل مرة)، وخادم MCP يحمل الشيء نفسه كأدوات له، وشاشة بدء الهاتف تحمل صف القنوات (بطاقات تولّد وتوقف، ورقة القناة بمجموعتها ونموذج الرابط والضبط والإزالة بتأكيد) مع سؤال أول تشغيل وسؤاله التالي، وشاشة الإعدادات تفتح على صفحة «الإنتاج» بمُختار القناة ومحرر الوصفة — بالكلمات نفسها وملفات اللغات نفسها.
- تطبيق الحاسوب: `src/crates/concat` (واجهة Slint في `ui/`، الصفحات في `panes/`، الحالة المشتركة في `studio/`).
- تطبيق أندرويد: `android-native/` (واجهة Compose، جسر المحرك في `engine/`، التصدير في `export/`).
- أسهم الاعتماد تسير باتجاه واحد: إن احتجت `concat-core` أن يعتمد على `concat-media` فشيء ما موضوع في الحزمة الخطأ.

## 6. الموجود فعلاً — لا تبنِ أيًّا من هذا من جديد

- **القص والتحرير الاحترافي**: مسارات متعددة، خطوط زمنية متعددة، خط مغناطيسي، تقسيم/تشذيب/ripple/دمج، دقة إطارية تامة، تراجع/إعادة، مفاتيح حركة مع محرر منحنيات، منحدرات سرعة وتجميد وعكس، أقنعة وchroma key وأنماط دمج وتدوير، عناوين وأشكال بتنسيق كلمات مفرد، 27 لغة منها العربية.
- **خط إنتاج الشورتس الآلي (موجود في المحرك)**: نسخ صوتي بكلمات موقّتة (whisper/parakeet)، لحظات مميزة تُكتشف تلقائياً (تحويل فيديو طويل إلى شورتس)، وجوه وإعادة تأطير تحافظ على الأشخاص، لقطات وإيقاعات موسيقية وصوت، إزالة سكتات وحشو، تعديل الفيديو بتعديل نصه (صفحة Transcript في الحاسوب)، تخزين الوقائع لكل ملف مرة واحدة، وتحويل التحليل إلى أمر تحرير واحد قابل للتراجع — بحيث يصنع الحاسوب والهاتف والوكيل التحرير نفسه.
- **القنوات ووصفة المقطع ونواة الإنتاج (موجودة في المحرك بالكامل)**: القناة (مجموعة روابطها وسجل مصنوعاتها) هي وحدة الإنتاج؛ الوصفة ملك القناة (الإطار — و0×0 يعني «المقطع كما هو»، وهو الافتراض الجديد — والملاءمة/الملء والخلفية والنصوص والموسيقى والتأثيرات والمستويات، تُحفظ لحظة تغييرها)، و`generate` الضغطة الواحدة (اختيار عشوائي من غير المصنوع — سجل يخص كل مستخدم لأنه في قاعدة بياناته — ثم الجلب والإنتاج وكتابة الفيديو). واجهة الحاسوب: صف القنوات في شاشة البدء، وصفحة «الإنتاج» بمُختار القناة في رأسها. واجهة أندرويد لكل هذا موجودة كذلك، مع سطح الـAPI نفسه: يقدّم `concat-api` القنوات كلها (`channel.list`/`make`/`rename`/`remove`/`sources`/`source.add`/`source.remove`/`recipe.get`/`recipe.set`/`recipe.keep`/`generate`/`cancel` — الضغطة الواحدة وظيفة تُبلَّغ بتقدمها وتُختم بنجاحها أو فشلها، واحدة في كل مرة)، وخادم MCP يحمل الشيء نفسه كأدوات له، وشاشة بدء الهاتف تحمل صف القنوات (بطاقات تولّد وتوقف، ورقة القناة بمجموعتها ونموذج الرابط والضبط والإزالة بتأكيد) مع سؤال أول تشغيل وسؤاله التالي، وشاشة الإعدادات تفتح على صفحة «الإنتاج» بمُختار القناة ومحرر الوصفة — بالكلمات نفسها وملفات اللغات نفسها. **ما لا تحمله الوصفة عمداً** (خلاصة الفحص الهندسي): كل ما يعتمد على المقطع لا القناة — التشذيب والسرعات وقيم مفاتيح التأثير والترجمات؛ هذا الحدّ هو الفرق بين وصفة ومشروع.
- **الترجمات والكلام**: ترجمات تلقائية بأنماط جاهزة وتنسيق كلمات مفرد، ملفات ترجمة SRT دخولاً وخروجاً، عزل الصوت، تحسين وتسوية الصوت، تسجيل تعليق صوتي، نطق نصي (TTS) واستنساخ صوت محلي، كشف إيقاعات. (ملاحظة: "keyword" في الكود تعني تنسيق كلمات الترجمة — **وليست** الكلمات المفتاحية للنشر.)
- **الرؤية على الجهاز**: إزالة خلفية بتجزئة الصورة، كشف وجوه، تثبيت، تحسين ورفع دقة حتى 2K.
- **التأثيرات**: أكثر من 100 تأثير وفلتر وانتقال + 25 مؤثر صوتي، كلها حزم مجلدات تُكتشف تلقائياً في `src/crates/concat-effects/packages/`.
- **التصدير**: H.264/HEVC/AV1 عبر مرمّزات الجهاز، حتى 4K بدقة 10 بت، بروكسي للتمرير السلس، وظائف تصدير بأحداث تقدم.
- **واجهات الأتمتة**: خادم MCP كامل (مشاريع، قراءة/تعديل، عناوين، مفاتيح، تأثيرات، قوالب، تصدير، معاينة إطارات)، JSON-RPC على مقبس، سطر أوامر، وقوالب مشاريع.
- **المتانة**: أعمال خطرة في عملية منفصلة، مجدول واحد، ملفات سجلات، وتراجع إلى العرض البرمجي عند فشل الـ GPU.

## 7. غير الموجود بعد — خارطة الطريق (رؤية المالك)

1. **الإنتاج بضغطة زر واحدة**: زر واحد يسلسل القطع الموجودة (استيراد، تحليل، لحظات، قص، ترجمات، تنسيق، تأطير، تصدير) في مسار آلي واحد على الواجهتين. موجود كاملاً في المحرك (`automate::generate`: الاختيار العشوائي بلا تكرار، والجلب، وتطبيق الوصفة، وكتابة الفيديو)، وشاشة بدء الحاسوب تحمله على كل بطاقة قناة؛ والهاتف يحمله كذلك، والـAPI يقدّمه للوكلاء: `channel.generate` عبر `concat-api` وأدوات MCP، وصف القنوات في شاشة بدء الهاتف.
2. **توليد العنوان والوصف والكلمات المفتاحية/الهاشتاغات** للنشر تلقائياً من محتوى الفيديو ونسخه — **غير موجود**. القيد: التوليد محلي أولاً (البرنامج يشغّل نماذج ONNX وwhisper محلياً)؛ أي حل سحابي يتطلب موافقة المالك الصريحة أولاً.
3. **مساعدة النشر**: تجهيز/رفع إلى المنصات أو إنتاج "حزمة نشر" جاهزة.
4. **قوالب جاهزة لأشكال الشورتس** (9:16 وغيرها) بلمسة واحدة — نظام القوالب يدعم الأبعاد المخصصة أصلاً.

قبل بناء أيٍّ من هذه، افحص الكود مجدداً (القاعدة 2): قد تكون قطع جديدة هبطت بعد كتابة هذا الملف.

## 8. الأوامر التي ستنفذها فعلاً

(كل أوامر cargo من داخل `src/`)

- `cargo run --profile quick -p concat` — تشغيل المحرر للتجربة السريعة (البناء الأول يأخذ دقائق، وهذا طبيعي).
- `cargo check -p concat` — يمسك أخطاء ربط واجهة Slint بـ Rust؛ نفّذه حتى مع التغييرات البرمجية البحتة.
- `cargo fmt --check` ثم `cargo clippy --all-targets -- -D warnings` ثم `cargo test` — ما يفحصه CI.
- تعديل شيدرات WGSL: `cargo test -p concat-effects -p concat-export -p concat-render -p concat-doc --features gpu`.
- البناء النهائي: `cargo build --profile app -p concat` — **البناء الوحيد الذي يُقبل عنه أي ادعاء سرعة**.
- بعد أي نص في الواجهة (من جذر المستودع): `python3 scripts/locales.py`.
- بعد أي نموذج: `python3 scripts/models.py --check`.
- أندرويد (إعداد مرة واحدة: NDK وJDK 17 وcargo-ndk): من `src/`: `scripts/ffmpeg-mobile.sh aarch64-linux-android` ثم `scripts/sherpa-mobile.sh aarch64-linux-android` ثم `scripts/android-libs.sh aarch64-linux-android`، ثم من `android-native/`: `./build-rust.sh release` ثم `./gradlew assembleRelease`. ولبناء الواجهة فقط على أي جهاز: `./gradlew :app:assembleDebug`.
- بعد تعديل `icons.slint`: `python android-native/scripts/icons_from_slint.py`.
- مستندات مفيدة: `src/README.md`، `docs/MCP.md`، `CONTRIBUTING.md`، `scripts/editor-preview-sop.md`.

## 8a. أداة البناء VidPilot — `scripts/vidpilot_build.py`

نقطة دخول واحدة لبناء المنتج، على أي جهاز أو بيئة سحابية فيها Python 3 (المكتبة القياسية فقط، دون أي تبعيات):

```sh
python3 scripts/vidpilot_build.py doctor            # فحص كل شيء دون بناء أي شيء (سريع وآمن)
python3 scripts/vidpilot_build.py build android     # تطبيق أندرويد (المحرك + تطبيق Compose)
python3 scripts/vidpilot_build.py build pc          # تطبيق الحاسوب (cargo --profile app)
python3 scripts/vidpilot_build.py verify [artifact] # أخطاء ومشاكل ملف APK / exe / حزمة
python3 scripts/vidpilot_build.py smoke [bundle]    # سكربتات الفحص نفسها على بناء جاهز
python3 scripts/vidpilot_build.py signing init|verify|show
```

**القاعدة: لا بناء إلا بطلب المالك.** لا يشغّل الوكيل `build`/`smoke` إلا إذا طلب المالك البناء صراحةً في رسالته. أما `doctor` و`verify` و`signing verify` فآمنة ورخيصة دائماً (لا تجمّع شيئاً)، وهي الطريقة الصحيحة لفحص المشروع والبيئة قبل التقرير. وإذا طُلب البناء فيمرّ عبر هذه الأداة لا بالأوامر الخام، لأنها تضيف فحوصات ما قبل البناء والتوقيع الثابت وحدود الموارد.

**الهوية الثابتة (لا تتغير أبداً).** ملف `scripts/vidpilot_identity.py` هو المصدر الوحيد للحقيقة:

- معرّف تطبيق أندرويد `app.vidpilot.studio`، ابتُكر مرة واحدة ولا يتغير — تفحص الأداة أن `build.gradle.kts` يقوله وترفض البناء عند الاختلاف؛
- مفتاح التوقيع ملتزم داخل المستودع (`build/signing/vidpilot-release.keystore.b64`) مثبّت ببصمة SHA-256 — كل نسخة إصدار توقّع بالمفتاح نفسه على كل جهاز، فتثبّت أي نسخة فوق سابقتها. كلمة المرور ثابت معلَن وليست سراً: المفتاح يسافر مع الكود بتصميم.

لا تولّد المفتاح من جديد أبداً، ولا تستبدله، ولا "تصلح" اختلاف البصمة بإنشاء مفتاح جديد — ذلك يفقد كل نسخة مثبتة من VidPilot هويتها. الاختلاف يعني أن شيئاً ما خطأ: افحصه وبلّغ عنه.

خفيفة على الجهاز: التوازي مقيّد دون عدد الأنوية (`--jobs` للتجاوز)، والعمليات تعمل بأولوية منخفضة، وgradle يعمل `--no-daemon`، ولا يُنظَّف شيء أبداً، وكل بناء يسجل في `build/logs/`، والمنتجات في `dist/`.

## 9. تعريف الإنجاز — يجب أن تتحقق كلها قبل الإبلاغ

1. فحص الموجود أولاً (القاعدة 2) وتمديده بدل تكراره.
2. المنصتان معاً (القاعدة 1): إما على مستوى المحرك أو منفذة في Slint وCompose كليهما، مع تسمية أي ناقص.
3. الواجهات محفوظة (القاعدة 6): لا حذف ولا تفريغ، ولا واجهة موازية مكررة، التمديد في مكانها، احترام رموز التصميم والترجمات، والتطبيقان يُبنَان.
4. الأداء محفوظ (القاعدة 7): لا خطر غير مُقاس على السرعة أو الذاكرة على ويندوز أو الهواتف؛ المسارات الساخنة نظيفة؛ القياس على نسخة `app` عند اللزوم.
5. الفحوصات خضراء (القاعدة 3): fmt وclippy وtests من `src/`، و`cargo check -p concat` عند لمس `.slint`، و`locales.py` عند النصوص، و`models.py --check` عند النماذج، وبناء أندرويد عند تعديل المحرك أو أندرويد.
6. الالتزامات محفوظة (القاعدة 3): وقت `Rational`، مقابض Arena، خيوط لا async، واجهة `log`، ترويسات SPDX، لا تبعيات جديدة دون موافقة، لا شيء يُرفع للإنترنت.
7. مدفوع الآن (القاعدة 4): ملتزم ومدفوع إلى فرع `main` على `saraturned-boop/Concat` فور التحقق.
8. تقرير صادق (القاعدة 5): الموجود/المغيّر/كيف تم التحقق/المتبقي.

## 10. الترخيص والعلامة التجارية

- الكود مرخص **AGPL-3.0-or-later**؛ كل ملف مصدر جديد يبدأ بترويسة SPDX المذكورة في القسم الإنجليزي نصاً كما هي.
- الكود الخارجي المضاف يجب أن يكون برخصة متساهلة (MIT/BSD/Apache-2.0/zlib/ISC)؛ لا يُدمج كود GPL/AGPL/LGPL.
- **العلامة التجارية**: اسم Concat وشعاره خارجان عن رخصة AGPL (`TRADEMARK.md`) — ولهذا تُوزَّع هذه النسخة باسم **VidPilot** وبعلامتها الخاصة. اسم VidPilot وعلامته ملك المالك؛ انظر `TRADEMARK.md`.
- شروط `CLA.md`/`CONTRIBUTING.md` تخص المساهمات إلى المستودع الأصلي فقط؛ العمل هنا منتج المالك الخاص تحت AGPL.
