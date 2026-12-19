// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! The segment recipe: what the app does to every video it makes of the
//! channel it makes it for.
//!
//! The automation is this: a clip arrives - fetched from the internet
//! for the channel Generate was pressed on, or brought in by hand - and
//! the recipe is applied to it whole, with nothing asked at that
//! moment, because everything was answered here first. What the person
//! tuned on the production settings page is this structure, and
//! [`crate::automate::produce`] is the other half: the one that turns a
//! recipe and a clip into a finished project, as commands on a
//! document, the way every edit in this app is made.
//!
//! A recipe is a channel's own: one channel, one recipe, each tuned
//! for itself - two channels of the same kind are two recipes, which is
//! the whole of what a channel is. Where it lives is the channel's own
//! folder in the database; the [`Scope`] says which, and the kind's
//! own folder under `production/` - the recipe a build without channels
//! tuned, and the one every new channel of the kind starts from - is
//! the other scope the same functions serve.
//!
//! The recipe is data, not code, on the pattern the effects catalogue
//! set: a folder of JSON and assets, found and read, never registered or
//! compiled in. A new kind of content needs no change here - its
//! channels' recipes are the same file in their own folders, and the
//! defaults they open on are the generic ones until the person tunes
//! them. Fields the file carries that this build does not read are kept
//! for the next build to read, by serde's own rule of ignoring what it
//! does not know; fields this build reads that the file does not carry
//! land as their defaults, so a recipe written by an older build keeps
//! opening.
//!
//! The default is *nothing done*: a fetched clip is made as it is, its
//! own shape, its own rate, its own sound, untouched - until the person
//! tunes the recipe to say otherwise. Not even the green-screen kind
//! keys its green by default any more: the keying is one tick of the
//! effects shelf away, and a clip that arrived to be used as it is is
//! used as it is. This is the owner's own rule, and the recipe's fields
//! carry it in the one place that matters - `width` and `height` of
//! zero, which say "the clip's own" - so a recipe that never existed and
//! a recipe that was never tuned are the same clip as it came.
//!
//! Where it lives: in the database, like everything the app remembers -
//! `<the database>/config/channels/<the channel>/recipe.json`, its
//! assets (the background, the music) beside it in the same folder,
//! copied in when they are chosen so the recipe never points at a file
//! that moved. A database that travels - taken to another machine,
//! imported - holds the whole of every channel's recipe, because the
//! assets travel inside it; on a build without a database the
//! platform's own config holds the same folders, by `AppDirs`'s own
//! split. The write is the one-motion write the database itself uses:
//! a file that lands whole or not at all, so a crash mid-save cannot
//! leave half a recipe.
//!
//! What is deliberately not in the recipe: anything that depends on the
//! clip rather than the channel. Trims, splits, speed ramps, keyframed
//! motion, the knobs of an effect - those belong to the project that is
//! made, on its timeline, and the app's editor already does them; a
//! recipe that carried them would have nothing to say about a clip it has
//! never seen. The recipe says what holds for every clip of the channel:
//! the shape, the framing, the background, the words, the music, the
//! effects at their defaults, the volumes. Captions are the same
//! decision said another way: they depend on what a clip says, so the
//! transcription side of the app makes them per project, on the existing
//! pages, and the recipe does not promise them.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::database::ContentType;
use crate::dirs::AppDirs;

/// The folder under the config that holds the kinds' own recipes:
/// `production/`. One name, so `config/production/green-screen/` is a
/// kind's whole recipe - the file, and the assets the file names.
pub const FOLDER: &str = "production";

/// The recipe's own file, in the folder it lives in.
pub const FILE: &str = "recipe.json";

/// The prefix every asset of a slot carries, so a slot's last file is
/// found and replaced whole: `background.mp4` takes `background.png`
/// with it when the person swaps a video for a still, and no stale
/// half-pair is left behind. The slot is one word - `background`,
/// `music` - used as the file's stem, never shown as a path.
fn slot_prefix(slot: &str) -> String {
    slot.to_owned()
}

/// Where a recipe lives: a channel's own folder, or the kind's own -
/// the channel's is what Generate applies; the kind's is the seed a
/// new channel of it starts from, and what a build without channels
/// tuned.
///
/// The scope is a borrowed thing, made at the moment of reading or
/// writing: a channel imported mid-run changes `dirs.config`, and the
/// next read of the recipe lands in the new database's folder without
/// a second word of it, which is why nothing here caches a folder.
pub enum Scope<'a> {
    /// A channel's own folder: `channels/<id>/`, the recipe its
    /// Generate applies and its page edits.
    Channel(&'a crate::channel::Channel),
    /// The kind's own folder: `production/<kind>/`, the seed a new
    /// channel of the kind starts from.
    Kind(&'a str),
}

impl Scope<'_> {
    /// The folder the recipe lives in, under the config the app runs
    /// on.
    pub fn folder(&self, dirs: &AppDirs) -> PathBuf {
        match self {
            Scope::Channel(channel) => crate::channel::folder_of(dirs, channel),
            Scope::Kind(name) => dirs.config.join(FOLDER).join(name),
        }
    }
}

/// The recipe for one channel: the settings that are applied,
/// automatically, to every video the app makes for it.
///
/// Every field has a default, and the file is read with those defaults
/// under any field it does not carry - see the module docs for why both
/// ends of that are deliberate.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Recipe {
    /// The frame every segment is drawn into, across. The Shorts width
    /// is the common choice; zero says *the clip's own* - the segment
    /// is made in the shape the clip already is, cropped by nothing,
    /// which is the default, because a clip that arrived to be used as
    /// it is is used as it is. Either side of zero is the same rule:
    /// one zero takes the whole frame from the clip, so a hand-edited
    /// file that names only one side is not half its own shape.
    pub width: u32,
    /// The frame every segment is drawn into, down. The height's own
    /// rules are the width's, said once there and applying to both.
    pub height: u32,
    /// Whether the clip is made to cover the frame (cropping what does
    /// not fit) or to fit inside it (bars where it does not). The one
    /// placement decision that holds for a whole channel: a streamer's
    /// landscape wants the fill, green-screen material wants the fit.
    /// Nothing to decide when the frame is the clip's own - both are
    /// an exact fit - so the field only speaks when the person has
    /// named a frame.
    pub fill: bool,
    /// What shows behind the clip: the person's own picture or video,
    /// copied into the recipe's folder when it was chosen. `None` is
    /// the drawn default - the frame with its dimensions said on it,
    /// which is what the production page shows until a background is
    /// chosen, and what a segment is made on when none is.
    pub background: Option<Asset>,
    /// The words every segment carries, drawn at their place in the
    /// frame. A title, a watermark, a channel's name: what is the same
    /// on every video of the channel, as against captions, which
    /// follow what each clip says and so are not the recipe's.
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
    /// is a tick away for the green-screen kind - no longer its
    /// default, because the clip as it is is; any package the catalogue
    /// holds can be named, and one this build's catalogue does not hold
    /// is kept in the file and simply not placed.
    pub effects: Vec<String>,
    /// How loud the clip itself plays, 0 to 1 of itself.
    pub clip_volume: f64,
}

impl Default for Recipe {
    /// The default every channel opens on, and the whole of the owner's
    /// rule in one structure: the clip as it is - its own shape (zero
    /// and zero, so nothing is imposed), nothing behind, no words, no
    /// music, no effects, everything at its own full volume. A channel
    /// that was never tuned makes videos that are exactly the clips
    /// they were made of.
    fn default() -> Recipe {
        Recipe {
            width: 0,
            height: 0,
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
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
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
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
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
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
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
    /// The default a recipe is read as when no file is there: the
    /// generic one, whatever the kind - the clip as it is, zero and
    /// zero, no effects - because the default is a promise about the
    /// clip, not about the kind, and no kind owns the person's choice
    /// to leave one alone. A kind's own folder may still carry a tuned
    /// recipe; that file is the truth there, and a channel of the kind
    /// is seeded from it whole.
    pub fn default_for(_content: ContentType) -> Recipe {
        Recipe::default()
    }

    /// The default a recipe *by name* opens on: the kind's own when the
    /// name is one this build knows, the generic default when it is
    /// not. The name is `ContentType::as_str`'s spelling, so a future
    /// build's kind finds its own folder with no change here.
    pub fn default_named(name: &str) -> Recipe {
        ContentType::from_name(name)
            .map(Recipe::default_for)
            .unwrap_or_default()
    }

    /// Reads the recipe of the `scope`: the file when it is there, the
    /// default when it is not. A file that is there and will not read is
    /// an error with its reason - the person tuned something and the app
    /// will not silently make segments off defaults they never chose;
    /// the caller shows the reason and works on the default until a
    /// save puts the file right.
    pub fn load(dirs: &AppDirs, scope: &Scope) -> Result<Recipe, String> {
        let path = scope.folder(dirs).join(FILE);
        if !path.is_file() {
            return Ok(Self::default_named(kind_of(scope)));
        }
        let bytes = std::fs::read_to_string(&path)
            .map_err(|error| format!("could not read {}: {error}", path.display()))?;
        serde_json::from_str(&bytes)
            .map_err(|error| format!("{} would not read as a recipe: {error}", path.display()))
    }

    /// Writes the recipe whole, one motion: a temporary file that
    /// renames over the real one, so a crash mid-save leaves the
    /// recipe as it was rather than half of the new one. The scope's
    /// folder is made if it is not there - the first save is the
    /// folder's making.
    pub fn save(&self, dirs: &AppDirs, scope: &Scope) -> Result<(), String> {
        let folder = scope.folder(dirs);
        std::fs::create_dir_all(&folder)
            .map_err(|error| format!("could not make {}: {error}", folder.display()))?;
        let path = folder.join(FILE);
        let bytes = serde_json::to_vec_pretty(self).map_err(|error| error.to_string())?;
        write_whole(&path, &bytes)
    }

    /// Where an asset of the recipe is on the disk, resolved against the
    /// config the app runs on now. An asset that is not there is an
    /// offline file, the way a project's media is: said by the caller,
    /// never worked around here.
    pub fn asset_path(dirs: &AppDirs, scope: &Scope, asset: &Asset) -> PathBuf {
        scope.folder(dirs).join(&asset.name)
    }

    /// Copies a chosen file into the recipe's folder as the `slot`'s
    /// asset, replacing whatever the slot held, and answers with the
    /// asset as it now stands. The slot's old file goes: a background
    /// swapped from a video to a still must not leave the video's
    /// stale bytes beside the still's, waiting to be found by a future
    /// build that guesses by extension. The name keeps the source's
    /// own extension, so what the folder holds is what was probed.
    ///
    /// What the file is is the caller's to say, because the caller is
    /// the one that probed it: the picker is put up by the window, the
    /// probe is the engine's, and this stays a data module that does
    /// not open media.
    pub fn keep(
        dirs: &AppDirs,
        scope: &Scope,
        slot: &str,
        source: &Path,
        kind: AssetKind,
    ) -> Result<Asset, String> {
        let folder = scope.folder(dirs);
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
    pub fn drop_asset(dirs: &AppDirs, scope: &Scope, slot: &str) {
        let folder = scope.folder(dirs);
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

/// The kind a scope is of, as `ContentType::as_str` spells it: the
/// channel's own kind, or the kind's own name. An empty string for a
/// channel of a kind this build does not know - which only means the
/// default it reads is the generic one, exactly as it should be.
fn kind_of<'a>(scope: &'a Scope<'a>) -> &'a str {
    match scope {
        Scope::Channel(channel) => channel.kind.as_str(),
        Scope::Kind(name) => name,
    }
}

/// The chroma-key package's catalogue id: spelled here once, because it
/// is named in the automate tests, where it is placed over a real green
/// clip, and a package id that wandered would fail there before it
/// failed anywhere a person could see it. No longer a default of the
/// green-screen kind - the clip as it is is - but one tick of the
/// shelf away for the person who wants their green keyed.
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

    fn channel() -> crate::channel::Channel {
        crate::channel::Channel {
            id: "a1b2c3d4e5f6".to_owned(),
            name: "Minecraft clips".to_owned(),
            kind: "minecraft".to_owned(),
            created: 0,
        }
    }

    /// The round trip: a recipe saved is the recipe read back, fields
    /// and all, in the channel's own folder, under its own id.
    #[test]
    fn a_recipe_round_trips_whole() {
        let root = scratch("round-trip");
        let dirs = dirs_at(&root);
        let channel = channel();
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
            ..Recipe::default()
        };
        recipe.save(&dirs, &Scope::Channel(&channel)).unwrap();
        let back = Recipe::load(&dirs, &Scope::Channel(&channel)).unwrap();
        assert_eq!(back, recipe);
        // The folder is the channel's own, inside the config.
        assert!(
            root.join("config")
                .join(crate::channel::FOLDER)
                .join(&channel.id)
                .join(FILE)
                .is_file()
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// No file: the default, whatever the kind - the clip as it is, the
    /// owner's own rule. A kind this build does not know serves the same
    /// generic one, kept rather than refused: a future build's kind,
    /// waiting for the build that names it.
    #[test]
    fn no_recipe_is_the_as_it_is_default() {
        let root = scratch("defaults");
        let dirs = dirs_at(&root);
        assert_eq!(
            Recipe::load(&dirs, &Scope::Kind("green-screen")).unwrap(),
            Recipe::default_for(ContentType::GreenScreen)
        );
        assert_eq!(
            Recipe::load(&dirs, &Scope::Kind("minecraft")).unwrap(),
            Recipe::default_for(ContentType::Minecraft)
        );
        let future = Recipe::load(&dirs, &Scope::Kind("a-kind-not-yet-named")).unwrap();
        assert_eq!(future, Recipe::default());
        // And the default says the clip as it is: nothing imposed.
        assert_eq!(Recipe::default().width, 0);
        assert_eq!(Recipe::default().height, 0);
        assert!(Recipe::default().effects.is_empty());
        assert!(
            Recipe::default_for(ContentType::GreenScreen)
                .effects
                .is_empty()
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Two channels of one kind hold two recipes of their own: what one
    /// tuned never reaches the other, which is the whole of what a
    /// channel is.
    #[test]
    fn two_channels_two_recipes() {
        let root = scratch("two-channels");
        let dirs = dirs_at(&root);
        let one = channel();
        let two = crate::channel::Channel {
            id: "b1b2c3d4e5f6".to_owned(),
            name: "The second".to_owned(),
            kind: "minecraft".to_owned(),
            created: 0,
        };
        Recipe {
            fill: false,
            ..Recipe::default()
        }
        .save(&dirs, &Scope::Channel(&one))
        .unwrap();
        assert_eq!(
            Recipe::load(&dirs, &Scope::Channel(&two)).unwrap(),
            Recipe::default(),
            "the second opens on the default, untouched by the first"
        );
        assert!(!Recipe::load(&dirs, &Scope::Channel(&one)).unwrap().fill);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A file that will not read says so, and nothing is guessed
    /// around it: the caller is told, and the fault is the file's.
    #[test]
    fn a_broken_recipe_is_an_error() {
        let root = scratch("broken");
        let dirs = dirs_at(&root);
        let channel = channel();
        let folder = Scope::Channel(&channel).folder(&dirs);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(FILE), b"{not a recipe").unwrap();
        assert!(Recipe::load(&dirs, &Scope::Channel(&channel)).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A recipe written by an older build - a file that carries only
    /// the fields that build knew - opens with its carried fields as
    /// they were and the rest as this build's defaults: the additive
    /// rule, both ends of it. A frame the file *does* name is kept:
    /// "as the clip is" is the default, not a rule over the person.
    #[test]
    fn an_older_recipes_fields_carry() {
        let root = scratch("older");
        let dirs = dirs_at(&root);
        let channel = channel();
        let folder = Scope::Channel(&channel).folder(&dirs);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join(FILE),
            br#"{"width":1080,"height":1920,"fill":false,"musicVolume":0.2}"#,
        )
        .unwrap();
        let back = Recipe::load(&dirs, &Scope::Channel(&channel)).unwrap();
        assert_eq!(back.width, 1080);
        assert_eq!(back.height, 1920);
        assert!(!back.fill);
        assert_eq!(back.music_volume, 0.2);
        assert!(back.texts.is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Keeping a slot's asset: the file lands in the channel's folder
    /// under the slot's name with its own extension, an older file of
    /// the same slot is replaced whatever its extension was, and the
    /// recipe's own file is never mistaken for an asset.
    #[test]
    fn a_kept_asset_replaces_the_slots() {
        let root = scratch("assets");
        let dirs = dirs_at(&root);
        let channel = channel();
        let scope = Scope::Channel(&channel);
        let source = root.join("chosen.mp4");
        std::fs::write(&source, b"the bytes of a video").unwrap();
        let first = Recipe::keep(&dirs, &scope, "background", &source, AssetKind::Video).unwrap();
        assert_eq!(first.name, "background.mp4");
        assert_eq!(first.kind, AssetKind::Video);
        assert!(scope.folder(&dirs).join("background.mp4").is_file());

        // A still replaces the video: the same slot, another
        // extension, and the video's bytes do not stay.
        let still = root.join("chosen.png");
        std::fs::write(&still, b"the bytes of a still").unwrap();
        let second = Recipe::keep(&dirs, &scope, "background", &still, AssetKind::Image).unwrap();
        assert_eq!(second.name, "background.png");
        assert_eq!(second.kind, AssetKind::Image);
        assert!(!scope.folder(&dirs).join("background.mp4").is_file());

        // Dropping the slot leaves the recipe's own file alone.
        Recipe::drop_asset(&dirs, &scope, "background");
        assert!(!scope.folder(&dirs).join("background.png").is_file());
        Recipe::default().save(&dirs, &scope).unwrap();
        Recipe::drop_asset(&dirs, &scope, "background");
        assert!(scope.folder(&dirs).join(FILE).is_file());
        let _ = std::fs::remove_dir_all(&root);
    }
}
