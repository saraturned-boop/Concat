# Concat — instructions for GitHub Copilot

Binding rules for any change in this repository. Full context, codebase map and the existing-feature inventory live in `AGENTS.md` at the repo root — read it before writing code.

## The project

This is `saraturned-boop/Concat`, a fork of `jub0t/Concat`: a free, open-source (AGPL-3.0), local-first video editor. One Rust engine (workspace under `src/`), two apps: Windows/macOS/Linux (Slint UI in `src/crates/concat`) and Android (Kotlin/Compose in `android-native/`, same engine via UniFFI). Everything runs offline; nothing uploads. The Cargo workspace root is `src/` — run cargo there, not at the repo root.

## The owner's goal

Turn it into a one-click, professional, automated content studio: shorts (all formats) and long-form video, produced automatically with a single button, with auto-generated title, description and keywords — working identically on Windows and Android, with no measurable cost to speed on phones or desktop.

## Rules for every change

1. **Both platforms, always.** A change is done only when it applies to both the Windows app and the Android app. Prefer engine-level changes exposed through `concat-api` (both UIs and agents get them); UI features must be implemented twice (Slint + Compose). If one side is missing, say so explicitly.
2. **Audit before you build.** The feature probably already exists — this is a full professional editor with an automated shorts engine (`src/crates/concat-footage`: transcript, moments, people, reframe, beats, pauses, fillers). Search first, extend, never duplicate.
3. **Never damage the UI.** No deleting or gutting an existing pane/screen/dialog/tool/setting; no parallel duplicate UI for what already exists — extend the existing screen in place, surgically, in the existing design language (dark theme, lime accent, Inter; tokens in `ui/theme/*.slint` mirrored in Android `ui/theme/Theme.kt`; `ConcatIcons.kt` is generated — never hand-edit).
4. **Performance is a hard requirement (Windows AND phones).** No unmeasured speed or memory regressions; keep the GPU compositor, out-of-process workers (`concat-worker`), the one scheduler (`concat-sched`), ONNX accelerators (DirectML/NNAPI) and caches; measure speed claims on the shipping build (`--profile app`) only; no new dependencies without the owner's approval.
5. **Safety.** Studied, minimal, non-breaking. Never break project-file compatibility (`concat-doc`), the API contract (`concat-api`), or local-first privacy. Conventions: exact `Rational` time (never f64), arena handles, threads not async, `log` facade (no stdout), SPDX header (`AGPL-3.0-or-later`) on new files.
6. **Checks before done.** From `src/`: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`; `cargo check -p concat` when Slint wiring changed; from the repo root `python3 scripts/locales.py` when UI strings changed; the Android app must still build.
7. **Push EVERY change to GitHub immediately.** Every finished change lands on `saraturned-boop/Concat` (origin) as soon as it verifies — with no git credentials, use the GitHub plugin tools (`push_files` / `create_or_update_file`). Never push to upstream `jub0t/Concat`.
8. **Report honestly.** Say what existed, what you changed, how you verified it, and what you did not do.
