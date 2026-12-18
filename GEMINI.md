# GEMINI.md — VidPilot

**Read `AGENTS.md` at the repository root before doing anything. It is binding.**

The rules in short (the full version, codebase map and feature inventory are in `AGENTS.md`):

1. **Both platforms, always.** One Rust engine, two apps: Windows/macOS/Linux (Slint, `src/crates/concat`) and Android (Kotlin/Compose, `android-native/`). Every change must apply to both; prefer engine-level changes exposed through `concat-api`; UI changes must be implemented in both UIs.
2. **Audit before you build.** The feature probably already exists — this is a complete professional video editor with an automated shorts engine (`concat-footage`: moments, people, reframe, beats, pauses, fillers). Search the codebase first; extend, never duplicate.
3. **Never damage the UI.** No deleting or gutting an existing pane/screen/dialog/tool/setting; no parallel duplicate UI for what already exists — extend the existing screen in place, surgically, in the existing design language (dark theme, lime accent, Inter). `ConcatIcons.kt` is generated; never hand-edit it.
4. **Performance is a hard requirement (Windows AND phones).** No unmeasured speed or memory regressions; keep the GPU compositor, out-of-process workers (`concat-worker`), the one scheduler (`concat-sched`), ONNX accelerators (DirectML/NNAPI) and caches; measure speed claims on the shipping build (`--profile app`) only; no new dependencies without owner approval.
5. **Safety.** Studied, minimal, non-breaking changes. Local-first: nothing uploads. Conventions: exact `Rational` time, arena handles, threads not async, `log` facade. Run the checks: from `src/`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; `python3 scripts/locales.py` for UI strings; keep the Android app building.
6. **Push EVERY change to GitHub's `main` branch, immediately and always.** Every finished change is committed to `main` on `saraturned-boop/Concat` (origin) as soon as it verifies — finished work is never parked on a side branch. With no git credentials, use the GitHub plugin tools (`push_files` / `create_or_update_file`), which write to `main`. Never push to `jub0t/Concat` (upstream).
7. **Report honestly.** What existed, what changed, how verified, what remains.
8. **The VidPilot Build Tool** (`python3 scripts/vidpilot_build.py`): the one entry point for both apps (`build android` / `build pc`), plus the always-cheap checks `doctor`/`verify`/`signing verify` that are always safe to run. The fixed identity — the Android application id `app.vidpilot.studio` and the release keystore committed to the repository and pinned by SHA-256 in `scripts/vidpilot_identity.py` — never changes; never regenerate it. **Never build unless the owner explicitly asks for a build in that message.**

This repository is **VidPilot** — the owner's automated studio for shorts and long-form video, built on the Concat engine (fork of `jub0t/Concat`, AGPL-3.0), shipped under its own name and mark. Cargo runs from `src/`, not the repo root. The mission: one-click automated shorts and long-form video production with auto title/description/keywords, on both Windows and Android.
