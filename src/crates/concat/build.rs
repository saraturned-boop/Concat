// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! What the window's build script makes: the Slint tree compiled into Rust,
//! the built-in text presets and effect cards listed into tables, the fonts
//! and brand assets embedded, and - on Windows - the exe's name and icon.

fn main() {
    // The .slint tree: compiled here once, so the crate's lib includes the
    // result and the editor's UI is one build with the engine, not a
    // resource loaded at run time. The compiler reports the tree's own
    // diagnostics; a Slint error is this script's error.
    //
    // The config asks for callbacks with two flavours of property, so the
    // generated Rust takes `SharedString` rather than `slint::SharedString`,
    // which reads better where the window's own code says it.
    let config = slint_build::CompilerConfiguration::new()
        .with_style("cosmic-dark".into())
        .with_include_paths(
            [
                "crates/concat/ui",
                "crates/concat/ui/dialogs",
                "crates/concat/ui/primitives",
                "crates/concat/ui/inspector",
                "crates/concat/ui/timeline",
                "crates/concat/ui/workspace",
            ]
            .iter()
            .map(std::path::PathBuf::from)
            .collect(),
        )
        .embed_resources(
            slint_build::EmbedResourcesKind::EmbedForSoftwareRenderer,
        )
        .with_bundled_files(slint_build::BundledFiles:: {
            with_bundled_files: true,
            ..Default::default()
        });
    slint_build::compile_with_config("ui/app.slint".into(), config).expect("compile the UI");

    // The text presets that ship: a folder each under text-presets/, the
    // same preset.toml a user or a community preset is. Listed here into a
    // table of include_str!s, so adding a built-in preset is adding a
    // folder and nothing in Rust names it.
    {
        let root =
            std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("manifest dir"))
                .join("text-presets");
        println!("cargo:rerun-if-changed={}", root.display());
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&root)
            .expect("text-presets/ exists")
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path().join("preset.toml"))
            .filter(|file| file.is_file())
            .collect();
        files.sort();
        let mut table = String::from("pub static BUILTIN: &[&str] = &[\n");
        for file in &files {
            println!("cargo:rerun-if-changed={}", file.display());
            table.push_str(&format!(
                "    include_str!({:?}),\n",
                file.display().to_string()
            ));
        }
        table.push_str("];\n");
        let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("out dir"))
            .join("text_presets.rs");
        std::fs::write(out, table).expect("write text_presets.rs");
    }

    // The effect cards that ship: cards/<package id>.jpg, drawn on a real
    // GPU by scripts/bundle-cards.sh. A table of include_bytes!s, which a
    // shelf shows until the machine has drawn its own (#416).
    {
        let root =
            std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("manifest dir"))
                .join("cards");
        println!("cargo:rerun-if-changed={}", root.display());
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&root)
            .map(|entries| {
                entries
                    .filter_map(|entry| entry.ok())
                    .map(|entry| entry.path())
                    .filter(|path| path.extension().is_some_and(|ext| ext == "jpg"))
                    .collect()
            })
            .unwrap_or_default();
        files.sort();
        let mut table = String::from("pub static CARDS: &[(&str, &[u8])] = &[\n");
        for file in &files {
            println!("cargo:rerun-if-changed={}", file.display());
            let id = file
                .file_stem()
                .and_then(|stem| stem.to_str())
                .expect("a card's name");
            table.push_str(&format!(
                "    ({:?}, include_bytes!({:?})),\n",
                id,
                file.display().to_string()
            ));
        }
        table.push_str("];\n");
        let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("out dir"))
            .join("bundled_cards.rs");
        std::fs::write(out, table).expect("write bundled_cards.rs");
    }

    // The fonts the window can name: whatever scripts/fonts.sh unpacked
    // into target/fonts, listed into a table of include_bytes!s the
    // registry reads. Fonts the script did not fetch are the system's.
    {
        let fonts = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("out dir"))
            .join("fonts");
        println!("cargo:rerun-if-changed={}", fonts.display());
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&fonts)
            .map(|entries| {
                entries
                    .filter_map(|entry| entry.ok())
                    .map(|entry| entry.path())
                    .filter(|path| path.extension().is_some_and(|ext| ext == "ttf"))
                    .collect()
            })
            .unwrap_or_default();
        files.sort();
        let mut table = String::from("pub static BUNDLED: &[(&str, &[u8])] = &[\n");
        for file in &files {
            table.push_str(&format!(
                "    ({:?}, include_bytes!({:?})),\n",
                file.file_name().expect("a name").to_string_lossy(),
                file.display().to_string()
            ));
        }
        table.push_str("];\n");
        let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("out dir"))
            .join("bundled_fonts.rs");
        std::fs::write(out, table).expect("write bundled_fonts.rs");
    }

    // The brand: the mark and the wordmark, in the app's own assets rather
    // than the UI tree's, so the About page and the icon are the same
    // drawing wherever the window shows them.
    for asset in ["mark.svg", "wordmark.svg"] {
        let path = std::path::PathBuf::from("../../../assets/brand")
            .join(format!("vidpilot-{}", asset));
        println!("cargo:rerun-if-changed={}", path.display());
    }

    // What Windows shows for the exe: the mark as its icon, and the
    // product's name and description in its properties and to code
    // signing. What is deliberately not here is a version number: the
    // release pipeline writes that after the build, per channel.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let icon = "../../../assets/icons/concat.ico";
        println!("cargo:rerun-if-changed={icon}");
        // The file's name and description as Windows shows them in its
        // properties, and as code signing checks them: "VidPilot" in every
        // build, where the default would be the crate's lower-case name.
        winresource::WindowsResource::new()
            .set_icon(icon)
            .set("ProductName", "VidPilot")
            .set("FileDescription", "VidPilot")
            .set(
                "LegalCopyright",
                "Copyright 2026 Jareer Abdullah, AGPL-3.0-or-later",
            )
            .compile()
            .expect("write the exe's icon and properties");
    }
}
