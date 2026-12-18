# CLAUDE.md — Concat

@AGENTS.md

## Binding summary (full detail in AGENTS.md — read it)

- The Cargo workspace root is `src/`, **not** the repo root. Run every cargo command from `src/`.
- One Rust engine, two apps: **Windows/macOS/Linux** (Slint, `src/crates/concat`) and **Android** (Kotlin/Compose, `android-native/`). **Every change must cover both platforms.** Engine-level work exposed through `concat-api` is the preferred layer; UI work must be implemented in both UIs (Slint + Compose).
- **Audit before you build:** this is a full professional video editor — the requested feature very likely already exists (see the inventory in AGENTS.md §6). Search first, extend what exists, never duplicate.
- **Never damage the UI:** no deleting or gutting an existing pane, screen, dialog, tool or setting; no parallel/duplicate UI for something that already exists — extend the existing screen in place, surgically, in the existing design language (dark theme, lime accent, Inter; tokens in `ui/theme/*.slint` mirrored in Android `ui/theme/Theme.kt`; `ConcatIcons.kt` is generated — never hand-edit).
- **Performance is a hard requirement (Windows AND phones):** no unmeasured speed or memory regressions; keep the performance architecture (GPU compositor, out-of-process `concat-worker`, one scheduler `concat-sched`, ONNX accelerators DirectML/NNAPI, `MediaCache`/fact stores); measure speed claims on the shipping build (`--profile app`) only; no new dependencies without owner approval.
- Checks before you report done: `cd src && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`; `cargo check -p concat` if any `.slint` wiring changed; `python3 scripts/locales.py` from the repo root if UI strings changed; Android must still build if engine or Android code changed.
- Local-first, always: nothing uploads anywhere; exact `Rational` time, arena handles, threads not async, `log` facade, SPDX headers on new files.
- Owner's vision: one-click automated production of shorts and long-form video, with auto-generated title, description and keywords, identical on Windows and Android.
- **Push EVERY finished change to GitHub immediately** (`origin` = `saraturned-boop/Concat`); with no git credentials in the sandbox, use the GitHub plugin tools (`push_files` / `create_or_update_file`). Until it is pushed, the task is not done.
