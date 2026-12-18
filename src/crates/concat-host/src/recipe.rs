// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! The segment recipe: what the app does to every video it makes of the
//! kind of content it was told it makes.
//!
//! The automation is this: a clip arrives - fetched from the internet for
//! the content kind the person chose, or brought in by hand - and the
//! recipe is applied to it whole, with nothing asked at that moment,
//! because everything was answered here first. What the person tuned on
//! the production settings page is this structure, and
//! [`crate::automate::produce`] is the other half: the one that turns a
//! recipe and a clip into a finished project, as commands on a document,
//! the way every edit in this app is made.
//!
//! The recipe is data, not code, on the pattern the effects catalogue
//! set: a folder of JSON and assets, found and read, never registered or
//! compiled in. A new kind of content needs no change here - its recipe
//! is the same file with its name on it, and the defaults it opens on
//! are the generic ones until the person tunes them. Fields the file
//! carries that this build does not read are kept for the next build to
//! read, by serde's own rule of ignoring what it does not know; fields
//! this build reads that the file does not carry land as their
//! defaults, so a recipe written by an older build keeps opening.
//!
//! Where it lives: in the database, like everything the app remembers -
//! `<the database>/config/production/<kind>/recipe.json`, its assets
//! (the background, the music) beside it in the same folder, copied in
//! when they are chosen so the recipe never points at a file that moved.
//! A database that travels - taken to another machine, imported - holds
//! the whole of the recipe, because the assets travel inside it; on a
//! build without a database the platform's own config holds the same
//! folder, by `AppDirs`'s own split. The write is the one-motion write
//! the database itself uses: a file that lands whole or not at all, so a
//! crash mid-save cannot leave half a recipe.
//!
//! What is deliberately not in the recipe: anything that depends on the
//! clip rather than the kind. Trims, splits, speed ramps, keyframed
//! motion, the knobs of an effect - those belong to the project that is
//! made, on its timeline, and the app's editor already does them; a
//! recipe that carried them would have nothing to say about a clip it has
//! never seen. The recipe says what holds for every clip of the kind:
//! the shape, the framing, the background, the words, the music, the
//! effects at their defaults, the volumes. Captions are the same
//! decision said another way: they depend on what a clip says, so the
//! transcription side of the app makes them per project, on the existing
//! pages, and the recipe does not promise them.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::database::ContentType;
use crate::dirs::AppDirs;

/// The folder under the config that holds every recipe: `production/`.
/// One name, so `config/production/green-screen/` is a kind's whole
/// recipe - the file, and the assets the file names.
pub const FOLDER: &str = "production";

/// The recipe's own file, in the kind's folder.
pub const FILE: &str = "recipe.json";

/// The prefix every asset of a slot carries, so a slot's last file is
/// found and replaced whole: `background.mp4` takes `background.png`
/// with it when the person swaps a video for a still, and no stale
/// half-pair is left behind. The slot is one word - `background`,
/// `music` - used as the file's stem, never shown as a path.
fn slot_prefix(slot: &str) -> String {
    slot.to_owned()
}

/// The recipe for one kind of content: the settings that are applied,
/// automatically, to every video the app makes of that kind.
///
/// Every field has a default, and the file is read with those defaults
/// under any field it does not carry - see the module docs for why both
/// ends of that are deliberate.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Recipe {
    /// The frame every segment is drawn into, across. The Shorts
    /// width by default; a kind that ships another shape says so in its
    /// own default, and the person's file is the truth once it exists.
    /// Not offered as a control: the shape is what a kind *is*, and a
    /// control over it would be a project setting pretending to be a
    /// recipe.
    pub width: u32,
    /// The frame every segment is drawn into, down. The Shorts height
    /// by default; the width's own rules are this field's too, said
    /// once there and applying to both.
    pub height: u32,
    /// Whether the clip is made to cover the frame (cropping what does
    /// not fit) or to fit inside it (bars where it does not). The one
    /// placement decision that holds for a whole kind: a streamer's
    /// landscape wants the fill, green-screen material wants the fit.
    pub fill: bool,
    /// What shows behind the clip: the person's own picture or video,
    /// copied into the recipe's folder when it was chosen. `None` is the
    /// drawn default - the frame with its dimensions said on it, which
    /// is what the production page shows until a background is chosen,
    /// and what a segment is made on when none is.
    pub background: Option<Asset>,
    /// The words every segment carries, drawn at their place in the
    /// frame. A title, a watermark, a channel's name: what is the same
    /// on every video of the kind, as against captions, which follow
    /// what each clip says and so are not the recipe's.
    pub texts: Vec<Overlay>,
    /// The music every segment is made with, under the clip's own
    /// sound, at `music_volume`.
    pub music: Option<Asset>,
    /// How loud the music plays, 0 to 1 of itself. Half by default -
    /// music under speech is the shape the automation is for; the loud
    /// kinds are what the slider is.
    pub music_volume: f64,
    /// The effect packages every segment carries, by their catalogue
    /// ids, each at its package's own defaults. The chroma-key package
    /// is the green-screen kind's default; any package the catalogue
    /// holds can be named, and one this build's catalogue does not hold
    /// is kept in the file and simply not placed.
    pub effects: Vec<String>,
    /// How loud the clip itself plays, 0 to 1 of itself.
    pub clip_volume: f64,
}

impl Default for Recipe {
    /// The generic default a kind's own default starts from: the Shorts
    /// shape, filling, nothing behind, no words, no music, no effects,
    /// everything at its own full volume.
    fn default() -> Recipe {
        Recipe {
            width: 1080,
            height: 1920,
            fill: true,
            background: None,
            texts: Vec::new(),
            music: None,
            music_volume: 0.5,
            effects: Vec::new(),
            clip_volume: 1.0,
        }
    }
}

/// One file the recipe keeps, in the recipe's own folder.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Asset {
    /// The file's name in the recipe's folder - `background.png`,
    /// `music.mp3` - not a path anywhere else, so the recipe never
    /// points at a file that moved; the folder is resolved against the
    /// database the app runs on whenever the file is read.
    pub name: String,
    /// What the file is, as the probe found it when it was kept. Held
    /// rather than probed again, so the page can say what a slot holds
    /// and the automation can place it without opening it first.
    pub kind: AssetKind,
}

/// What an asset is: the three kinds a recipe can hold.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AssetKind {
    /// A still, shown behind everything, enlarged to cover.
    Image,
    /// Moving pictures, a clip of its own underneath the subject.
    Video,
    /// Sound, placed under everything at the recipe's own volume.
    Audio,
}

/// The words of one text overlay, and how they are drawn.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Overlay {
    /// The words themselves, newlines and all.
    pub content: String,
    /// Down from the centre of the frame, in shares of the frame's
    /// height: the same number `addTextClip` takes, so what the page
    /// placed is what the command places. Held to ±3, as that command
    /// holds it, so a value that wandered in from a hand-edited file
    /// does not place a title off the frame the preview cannot show.
    pub offset_y: f64,
    /// The cap height, in shares of the frame's height, as a title's
    /// `font_size` is measured: what was composed against one frame
    /// size lands the same at another.
    pub font_size: f64,
    /// The fill, `[r, g, b, a]`.
    pub color: [u8; 4],
}

impl Default for Overlay {
    /// One line of the person's words at the title size the app places,
    /// white, centred, a third down: the values a new overlay opens on,
    /// so adding one and typing is already a reasonable look.
    fn default() -> Overlay {
        Overlay {
            content: String::new(),
            offset_y: 0.0,
            font_size: 0.09,
            color: [255, 255, 255, 255],
        }
    }
}

impl Recipe {
    /// The default recipe a kind opens on. The green-screen kind keys
    /// its green out - that is the whole of what the kind is - and
    /// fits rather than fills, so the material stands whole inside the
    /// frame with whatever the person puts behind it; the Minecraft
    /// kind fills the frame, the landscape cropped into the Shorts
    /// shape, with no effect by default. A kind this build does not
    /// know has the generic default - the file's own name is the only
    /// thing that says which kind it is, and an unknown name is a
    /// future build's kind, kept and served, not refused.
    pub fn default_for(content: ContentType) -> Recipe {
        match content {
            ContentType::GreenScreen => Recipe {
                fill: false,
                effects: vec![CHROMA_KEY.to_owned()],
                ..Recipe::default()
            },
            ContentType::Minecraft => Recipe::default(),
        }
    }

    /// The default a kind *by name* opens on: the kind's own when the
    /// name is one this build knows, the generic default when it is
    /// not. The name is `ContentType::as_str`'s spelling, and the
    /// folder is named by it, so a new kind's recipes appear under
    /// their own name the moment a build names them.
    pub fn default_named(name: &str) -> Recipe {
        ContentType::from_name(name)
            .map(Recipe::default_for)
            .unwrap_or_default()
    }

    /// The folder the kind's whole recipe lives in, under the config
    /// the app runs on - the database's when one is in use. `dirs` is
    /// borrowed rather than the folder cached anywhere, the way the
    /// rest of the app's state reads its places: a database imported
    /// mid-run changes `dirs.config`, and the next read of the recipe
    /// lands in the new database's folder without a second word of it.
    pub fn folder_of(dirs: &AppDirs, name: &str) -> PathBuf {
        dirs.config.join(FOLDER).join(name)
    }

    /// Reads the kind's recipe: the file when it is there, the default
    /// when it is not. A file that is there and will not read is an
    /// error with its reason - the person tuned something and the app
    /// will not silently make segments off defaults they never chose;
    /// the caller shows the reason and works on the default until a
    /// save puts the file right.
    pub fn load(dirs: &AppDirs, name: &str) -> Result<Recipe, String> {
        let path = Self::folder_of(dirs, name).join(FILE);
        if !path.is_file() {
            return Ok(Self::default_named(name));
        }
        let bytes = std::fs::read_to_string(&path)
            .map_err(|error| format!("could not read {}: {error}", path.display()))?;
        serde_json::from_str(&bytes)
            .map_err(|error| format!("{} would not read as a recipe: {error}", path.display()))
    }

    /// Writes the recipe whole, one motion: a temporary file that
    /// renames over the real one, so a crash mid-save leaves the
    /// recipe as it was rather than half of the new one. The kind's
    /// folder is made if it is not there - the first save is the
    /// folder's making.
    pub fn save(&self, dirs: &AppDirs, name: &str) -> Result<(), String> {
        let folder = Self::folder_of(dirs, name);
        std::fs::create_dir_all(&folder)
            .map_err(|error| format!("could not make {}: {error}", folder.display()))?;
        let path = folder.join(FILE);
        let bytes = serde_json::to_vec_pretty(self).map_err(|error| error.to_string())?;
        write_whole(&path, &bytes)
    }

    /// Where an asset of the recipe is on the disk, resolved against
    /// the config the app runs on now. An asset that is not there is
    /// an offline file, the way a project's media is: said by the
    /// caller, never worked around here.
    pub fn asset_path(dirs: &AppDirs, name: &str, asset: &Asset) -> PathBuf {
        Self::folder_of(dirs, name).join(&asset.name)
    }

    /// Copies a chosen file into the recipe's folder as the `slot`'s
    /// asset, replacing whatever the slot held, and answers with the
    /// asset as it now stands. The slot's old file goes: a background
    /// swapped from a video to a still must not leave the video's
    /// stale bytes beside the still's, waiting to be found by a future
    /// build that guesses by extension. The name keeps the source's
    /// own extension, so what the folder holds is what was probed.
    ///
    /// The kind is the caller's to say, because the caller is the one
    /// that probed the file: the picker is put up by the window, the
    /// probe is the engine's, and this stays a data module that does
    /// not open media.
    pub fn keep(
        dirs: &AppDirs,
        name: &str,
        slot: &str,
        source: &Path,
        kind: AssetKind,
    ) -> Result<Asset, String> {
        let folder = Self::folder_of(dirs, name);
        std::fs::create_dir_all(&folder)
            .map_err(|error| format!("could not make {}: {error}", folder.display()))?;
        let extension = source
            .extension()
            .map(|spelled| spelled.to_string_lossy().into_owned())
            .unwrap_or_default();
        let held_name = if extension.is_empty() {
            slot_prefix(slot)
        } else {
            format!("{}.{}", slot_prefix(slot), extension)
        };
        // Whatever else this slot holds: gone, so the slot is one file,
        // whatever its extension this time.
        for entry in std::fs::read_dir(&folder)
            .map_err(|error| format!("could not read {}: {error}", folder.display()))?
            .filter_map(|entry| entry.ok())
        {
            let held = entry.file_name().to_string_lossy().into_owned();
            if held != FILE && held.starts_with(&slot_prefix(slot)) && held != held_name {
                let _ = std::fs::remove_file(entry.path());
            }
        }
        let into = folder.join(&held_name);
        std::fs::copy(source, &into)
            .map_err(|error| format!("could not keep {}: {error}", into.display()))?;
        Ok(Asset {
            name: held_name,
            kind,
        })
    }

    /// Takes the `slot`'s asset out of the folder: the recipe's field
    /// is the caller's to clear, the file is this one's to remove, and
    /// both halves of "no background" and "no music" are done between
    /// them.
    pub fn drop_asset(dirs: &AppDirs, name: &str, slot: &str) {
        let folder = Self::folder_of(dirs, name);
        if let Ok(entries) = std::fs::read_dir(&folder) {
            for entry in entries.filter_map(|entry| entry.ok()) {
                let held = entry.file_name().to_string_lossy().into_owned();
                if held != FILE && held.starts_with(&slot_prefix(slot)) {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
        }
    }
}

/// The chroma-key package's catalogue id, as the green-screen kind's
/// default effect: spelled here once, because it is named in the
/// green-screen default and tested against the real catalogue in the
/// automate tests, and a package id that wandered would fail there
/// before it failed anywhere a person could see it.
pub const CHROMA_KEY: &str = "concat.chroma-key";

/// One file written whole, in one motion: written beside where it
/// belongs and renamed over it, so the file at the path is always a
/// whole one - the same write the database's own state uses. Kept here
/// rather than shared with it, because a module's write of its own
/// state is not a dependency it should carry into another's.
fn write_whole(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(format!(
            "could not write {}: it names no file",
            path.display()
        ));
    };
    let mut spelled = name.to_os_string();
    spelled.push(format!(".saving.{}", std::process::id()));
    let temporary = dir.join(spelled);
    std::fs::write(&temporary, bytes)
        .map_err(|error| format!("could not write {}: {error}", temporary.display()))?;
    match std::fs::rename(&temporary, path) {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            Err(format!(
                "could not put the recipe at {}: {error}",
                path.display()
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch folder under the target's test directory, unique per
    /// test: the database module's own scratch, on its pattern.
    fn scratch(name: &str) -> PathBuf {
        let root = std::env::temp_dir()
            .join("concat-host-recipe-tests")
            .join(name);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    fn dirs_at(root: &Path) -> AppDirs {
        AppDirs {
            config: root.join("config"),
            data: root.join("data"),
        }
    }

    /// The round trip: a recipe saved is the recipe read back, fields
    /// and all, in the folder the kind owns, under the name it owns.
    #[test]
    fn a_recipe_round_trips_whole() {
        let root = scratch("round-trip");
        let dirs = dirs_at(&root);
        let recipe = Recipe {
            fill: false,
            music_volume: 0.3,
            effects: vec![CHROMA_KEY.to_owned(), "concat.film".to_owned()],
            texts: vec![
                Overlay {
                    content: "The words".to_owned(),
                    offset_y: -0.2,
                    font_size: 0.12,
                    color: [10, 20, 30, 255],
                },
                Overlay::default(),
            ],
            ..Recipe::default_for(ContentType::GreenScreen)
        };
        recipe.save(&dirs, "green-screen").unwrap();
        let back = Recipe::load(&dirs, "green-screen").unwrap();
        assert_eq!(back, recipe);
        // The folder is the kind's own, inside the config.
        assert!(
            root.join("config")
                .join(FOLDER)
                .join("green-screen")
                .join(FILE)
                .is_file()
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// No file: the default. A kind this build knows serves its own
    /// default - the green-screen kind keys its green - and a name this
    /// build does not know serves the generic one, kept rather than
    /// refused: a future build's kind, waiting for the build that
    /// names it.
    #[test]
    fn no_recipe_is_the_kind_default() {
        let root = scratch("defaults");
        let dirs = dirs_at(&root);
        assert_eq!(
            Recipe::load(&dirs, "green-screen").unwrap(),
            Recipe::default_for(ContentType::GreenScreen)
        );
        assert_eq!(
            Recipe::load(&dirs, "minecraft").unwrap(),
            Recipe::default_for(ContentType::Minecraft)
        );
        let future = Recipe::load(&dirs, "a-kind-not-yet-named").unwrap();
        assert_eq!(future, Recipe::default());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A file that will not read says so, and nothing is guessed
    /// around it: the caller is told, and the fault is the file's.
    #[test]
    fn a_broken_recipe_is_an_error() {
        let root = scratch("broken");
        let dirs = dirs_at(&root);
        let folder = Recipe::folder_of(&dirs, "minecraft");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(FILE), b"{not a recipe").unwrap();
        assert!(Recipe::load(&dirs, "minecraft").is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A recipe written by an older build - a file that carries only
    /// the fields that build knew - opens with its carried fields as
    /// they were and the rest as this build's defaults: the additive
    /// rule, both ends of it.
    #[test]
    fn an_older_recipes_fields_carry() {
        let root = scratch("older");
        let dirs = dirs_at(&root);
        let folder = Recipe::folder_of(&dirs, "minecraft");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(FILE), br#"{"fill":false,"musicVolume":0.2}"#).unwrap();
        let back = Recipe::load(&dirs, "minecraft").unwrap();
        assert!(!back.fill);
        assert_eq!(back.music_volume, 0.2);
        assert_eq!(back.width, 1080);
        assert_eq!(back.height, 1920);
        assert!(back.texts.is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Keeping a slot's asset: the file lands in the kind's folder
    /// under the slot's name with its own extension, an older file of
    /// the same slot is replaced whatever its extension was, and the
    /// recipe's own file is never mistaken for an asset.
    #[test]
    fn a_kept_asset_replaces_the_slots() {
        let root = scratch("assets");
        let dirs = dirs_at(&root);
        let source = root.join("chosen.mp4");
        std::fs::write(&source, b"the bytes of a video").unwrap();
        let first =
            Recipe::keep(&dirs, "minecraft", "background", &source, AssetKind::Video).unwrap();
        assert_eq!(first.name, "background.mp4");
        assert_eq!(first.kind, AssetKind::Video);
        assert!(
            Recipe::folder_of(&dirs, "minecraft")
                .join("background.mp4")
                .is_file()
        );

        // A still replaces the video: the same slot, another
        // extension, and the video's bytes do not stay.
        let still = root.join("chosen.png");
        std::fs::write(&still, b"the bytes of a still").unwrap();
        let second =
            Recipe::keep(&dirs, "minecraft", "background", &still, AssetKind::Image).unwrap();
        assert_eq!(second.name, "background.png");
        assert_eq!(second.kind, AssetKind::Image);
        assert!(
            !Recipe::folder_of(&dirs, "minecraft")
                .join("background.mp4")
                .is_file()
        );

        // Dropping the slot leaves the recipe's own file alone.
        Recipe::drop_asset(&dirs, "minecraft", "background");
        assert!(
            !Recipe::folder_of(&dirs, "minecraft")
                .join("background.png")
                .is_file()
        );
        let recipe = Recipe::default_for(ContentType::Minecraft);
        recipe.save(&dirs, "minecraft").unwrap();
        Recipe::drop_asset(&dirs, "minecraft", "background");
        assert!(Recipe::folder_of(&dirs, "minecraft").join(FILE).is_file());
        let _ = std::fs::remove_dir_all(&root);
    }
}
