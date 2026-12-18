# VidPilot — instructions for GitHub Copilot

Binding rules for any change in this repository. Full context, codebase map and the existing-feature inventory live in `AGENTS.md` at the repo root — read it before writing code.

## The project

This repository (`saraturned-boop/Concat`) is **VidPilot**: an automated studio for shorts and long-form video — a fork of `jub0t/Concat` (the free, open-source AGPL-3.0, local-first video editor), shipped under its own name and mark. One Rust engine (workspace under `src/`), two apps: Windows/macOS/Linux (Slint UI in `src/crates/concat`) and Android (Kotlin/Compose in `android-native/`, same engine via UniFFI). Everything runs offline; nothing uploads. The Cargo workspace root is `src/` — run cargo there, not at the repo root.

## The mission

One-click automated content production: shorts (all formats) and long-form video, produced automatically with a single button, with auto-generated title, description and keywords — working identically on Windows and Android, with no measurable cost to speed on phones or desktop.

## Rules for every change

1. **Both platforms, always.** A change is done only when it applies to both the Windows app and the Android app. Prefer engine-level changes exposed through `concat-api` (both UIs and agents get them); UI features must be implemented twice (Slint + Compose). If one side is missing, say so explicitly.
2. **Audit before you build.** The feature probably already exists — this is a full professional editor with an automated shorts engine (`src/crates/concat-footage`: transcript, moments, people, reframe, beats, pauses, fillers). Search first, extend, never duplicate.
3. **Never damage the UI.** No deleting or gutting an existing pane/screen/dialog/tool/setting; no parallel duplicate UI for what already exists — extend the existing screen in place, surgically, in the existing design language (dark theme, lime accent, Inter; tokens in `ui/theme/*.slint` mirrored in Android `ui/theme/Theme.kt`; `ConcatIcons.kt` is generated — never hand-edit).
4. **Performance is a hard requirement (Windows AND phones).** No unmeasured speed or memory regressions; keep the GPU compositor, out-of-process workers (`concat-worker`), the one scheduler (`concat-sched`), ONNX accelerators (DirectML/NNAPI) and caches; measure speed claims on the shipping build (`--profile app`) only; no new dependencies without the owner's approval.
5. **Safety.** Studied, minimal, non-breaking. Never break project-file compatibility (`concat-doc`), the API contract (`concat-api`), or local-first privacy. Conventions: exact `Rational` time (never f64), arena handles, threads not async, `log` facade (no stdout), SPDX header (`AGPL-3.0-or-later`) on new files.
6. **Checks before done.** From `src/`: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`; `cargo check -p concat` when Slint wiring changed; from the repo root `python3 scripts/locales.py` when UI strings changed; the Android app must still build.
7. **Push EVERY change to GitHub's `main` branch, immediately and always.** Every finished change lands on `main` on `saraturned-boop/Concat` (origin) as soon as it verifies — finished work is never parked on a side branch. With no git credentials, use the GitHub plugin tools (`push_files` / `create_or_update_file`), which write to `main`. Never push to upstream `jub0t/Concat`.
8. **Report honestly.** Say what existed, what you changed, how you verified it, and what you did not do.
9. **Builds go through the tool, and only when asked.** `python3 scripts/vidpilot_build.py` is the one entry point for builds (`build android` / `build pc`); `doctor`, `verify`, `smoke` and `signing verify` are always safe, cheap and compile nothing — run those freely for checking the app. The tool carries VidPilot's fixed identity (application id `app.vidpilot.studio`; the release keystore committed to the repository and pinned by SHA-256 in `scripts/vidpilot_identity.py`) which never changes — never regenerate or replace that key. **Never run a build unless the owner explicitly asks for one in that message.**
