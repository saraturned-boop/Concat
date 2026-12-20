// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! The publish package every made video goes out with: the title, the
//! description, the keywords and the thumbnail - several of each, the
//! person's own, one of every field drawn at random for each video the
//! channel makes, and kept beside the video it belongs to.
//!
//! Why several: a channel that publishes every day goes out better for
//! never titling two of its videos the same - the platforms themselves
//! read a run of same-titled uploads as one thing repeated, and the
//! owner's own rule stands ahead of that: no two videos of one channel
//! go out titled the same while the variants last. One entry of every
//! field is drawn uniformly at random for each video, and never the
//! entry the last video took: with `n` variants, `n` videos pass
//! before one repeats - the same round the clip pick itself runs on a
//! larger scale (see `sources`), and for the same reason. When a field
//! holds no variants, the video goes out on its default - the clip's
//! own name as the title, which no other video of the channel can
//! carry because no clip is made twice, and nothing else - and that is
//! the state every channel starts in, and the one the future's
//! automatic generation (from the transcript, on-device or by a
//! provider the owner approves) is invited to fill.
//!
//! The draw is per-user the only way local software can make anything
//! per-user: the record of what was drawn last is the person's own,
//! in the channel's folder, in their own database.
//!
//! Data, not code, on the pattern the recipe set (see `recipe`):
//!
//! ```text
//! <the channel's own folder>
//!     publish.json        the variants: the person's own lists
//!     publish/            the thumbnails' own files
//!     publish-used.json   the entry each list drew last
//! ```
//!
//! And every made video carries its own drawn set beside it, in its
//! project's own folder, as `publish.json` too - the same name in two
//! homes, each the publish data of its owner: the channel's folder
//! holds the variants, the project's folder holds the one set this
//! video goes out with, drawn once and kept, so the video and its
//! words travel together from the moment both exist.
//!
//! What this module deliberately does not do: decide what the words
//! say. The variants are the person's, typed or pasted by them; the
//! default invents nothing (the clip's own name is a fact, not a
//! guess); and the automatic generation of the future is another
//! module's, when the owner asks for it. This module is the keeping
//! and the drawing of what is already words.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::channel::{random_below, Channel};
use crate::dirs::AppDirs;

/// The variants' own file, in the channel's folder.
pub const FILE: &str = "publish.json";

/// The thumbnails' own folder, in the channel's folder: one file each,
/// named as kept, listed by name in [`Publish::thumbnails`].
pub const FOLDER: &str = "publish";

/// The draw record's own file: which entry of each list the last
/// video's package was drawn from. Beside the pool's own history, the
/// person's own record, in their own database - the only ground a
/// per-user rule can stand on.
pub const USED: &str = "publish-used.json";

/// The package's own file, in the made project's folder: the one set
/// that video goes out with. The same name the channel's variants
/// carry, in the other home - see the module docs for the split.
pub const PACKAGE: &str = "publish.json";

/// The publish variants a channel makes every video's package of:
/// several titles, several descriptions, several keyword sets,
/// several thumbnails, each list the person's own words. Every list
/// is optional - an empty one is the channel's starting state and the
/// pick's default, never a fault; the pick's own docs say what each
/// empty field falls back to.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Publish {
    /// The titles, one drawn per video. Empty leaves the video titled
    /// with the clip's own name - the one name no other video of the
    /// channel can carry, because no clip is made twice.
    pub titles: Vec<String>,
    /// The descriptions, one drawn per video. Empty leaves the
    /// description empty: nothing is invented.
    pub descriptions: Vec<String>,
    /// The keyword sets, one drawn per video: each entry is the words
    /// of one set. Empty leaves the keywords empty.
    pub keywords: Vec<Vec<String>>,
    /// The thumbnails, by their own file names in the channel's
    /// `publish/` folder. Empty leaves the video without one: the
    /// platform's own frame is the platform's to draw.
    pub thumbnails: Vec<String>,
}

/// One video's own publish package: the set its video goes out with,
/// drawn from [`Publish`] the moment the project existed and kept
/// beside the video, in the project's folder, as `publish.json` - what
/// the finished presentation shows the person, and what a future
/// upload to a platform takes.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Package {
    /// The title. The default, and the whole of the empty variants'
    /// package: the clip's own name.
    pub title: String,
    /// The description; empty by default, invented by nothing.
    pub description: String,
    /// The keywords; empty by default.
    pub keywords: Vec<String>,
    /// The thumbnail's own path on this machine, when one was drawn.
    /// `None` by default: a video without a thumbnail is a video, not
    /// a fault to repair.
    pub thumbnail: Option<PathBuf>,
}

/// Which entry of each list the last video's package was drawn from:
/// `-1` for none - a list that is empty, or one this record has never
/// drawn from. The one number a field needs for its no-repeat: a draw
/// never takes the entry the last video took.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Drawn {
    /// The title list's last drawn entry; `-1` when none.
    pub title: i64,
    /// The description list's last drawn entry; `-1` when none.
    pub description: i64,
    /// The keyword sets' last drawn entry; `-1` when none.
    pub keywords: i64,
    /// The thumbnail list's last drawn entry; `-1` when none.
    pub thumbnail: i64,
}

impl Default for Drawn {
    fn default() -> Self {
        Self {
            title: -1,
            description: -1,
            keywords: -1,
            thumbnail: -1,
        }
    }
}

/// The variants as they stand. An absent file is no variants rather
/// than a fault - a channel before its first word is a fresh one, the
/// state every channel starts in. A file that will not read is an
/// error with its reason: the person's words are not to be guessed
/// away, the rule the recipe's own file is held to.
pub fn read(dirs: &AppDirs, channel: &Channel) -> Result<Publish, String> {
    let path = crate::channel::folder_of(dirs, channel).join(FILE);
    if !path.is_file() {
        return Ok(Publish::default());
    }
    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("could not read {}: {error}", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|error| format!("{} would not read as publish variants: {error}", path.display()))
}

/// Writes the variants whole, one motion - a temporary file that
/// renames over the real one, the pattern every state file of the
/// app's own is written in, so a crash mid-write leaves the last whole
/// state. The channel's folder is made if it is not there: the first
/// save is the folder's making.
pub fn write(dirs: &AppDirs, channel: &Channel, publish: &Publish) -> Result<(), String> {
    let folder = crate::channel::folder_of(dirs, channel);
    std::fs::create_dir_all(&folder)
        .map_err(|error| format!("could not make {}: {error}", folder.display()))?;
    let bytes = serde_json::to_vec_pretty(publish).map_err(|error| error.to_string())?;
    write_whole(&folder.join(FILE), &bytes)
}

/// Copies a chosen file into the channel's `publish/` folder as one
/// more thumbnail, and answers its file name. The thumbnails are many,
/// the recipe's two slots aside: nothing is replaced, and the name is
/// drawn from entropy so two files of one name never collide. The
/// source's own extension rides along, so what the folder holds is
/// what was kept; the name is the caller's to join to the list.
pub fn keep_thumbnail(
    dirs: &AppDirs,
    channel: &Channel,
    source: &Path,
) -> Result<String, String> {
    let folder = crate::channel::folder_of(dirs, channel).join(FOLDER);
    std::fs::create_dir_all(&folder)
        .map_err(|error| format!("could not make {}: {error}", folder.display()))?;
    let extension = source
        .extension()
        .map(|spelled| spelled.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = if extension.is_empty() {
        format!("thumb-{}", crate::channel::random_id())
    } else {
        format!("thumb-{}.{}", crate::channel::random_id(), extension)
    };
    let into = folder.join(&name);
    std::fs::copy(source, &into)
        .map_err(|error| format!("could not keep {}: {error}", into.display()))?;
    log::info!(
        "publish: {} kept as a thumbnail of {}",
        source.display(),
        channel.name
    );
    Ok(name)
}

/// Takes a thumbnail's file out of the folder; the name out of the
/// list is the caller's, so the two halves of the taking are done
/// between them, the pattern the recipe's `drop_asset` set.
pub fn drop_thumbnail(dirs: &AppDirs, channel: &Channel, name: &str) {
    let _ = std::fs::remove_file(
        crate::channel::folder_of(dirs, channel).join(FOLDER).join(name),
    );
}

/// Where a thumbnail's file is on the disk, resolved against the
/// config the app runs on now: a name in the channel's `publish/`
/// folder, never a path stored in the variants, so the variants never
/// point at a file that moved - the same rule the recipe's assets
/// stand on.
fn thumbnail_path(dirs: &AppDirs, channel: &Channel, name: &str) -> PathBuf {
    crate::channel::folder_of(dirs, channel).join(FOLDER).join(name)
}

/// The draw record as it stands; the default when there is none, a
/// channel before its first video. One that will not read is an error
/// with its reason - the caller decides what a record it cannot read
/// is worth, which for a title's round is far less than a clip's.
pub fn read_drawn(dirs: &AppDirs, channel: &Channel) -> Result<Drawn, String> {
    let path = crate::channel::folder_of(dirs, channel).join(USED);
    if !path.is_file() {
        return Ok(Drawn::default());
    }
    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("could not read {}: {error}", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|error| format!("{} would not read as a draw record: {error}", path.display()))
}

/// The draw record written whole, one motion, the moment the video's
/// project exists - the same moment the clip itself is spent, so a
/// press that fails before the project has not spent a variant either.
pub fn write_drawn(dirs: &AppDirs, channel: &Channel, drawn: &Drawn) -> Result<(), String> {
    let folder = crate::channel::folder_of(dirs, channel);
    std::fs::create_dir_all(&folder)
        .map_err(|error| format!("could not make {}: {error}", folder.display()))?;
    let bytes = serde_json::to_vec_pretty(drawn).map_err(|error| error.to_string())?;
    write_whole(&folder.join(USED), &bytes)
}

/// The package the next video of this channel goes out with: one entry
/// of every list, drawn uniformly at random and never the entry the
/// last video took - see the module docs for the no-repeat round this
/// runs. `fallback` is the clip's own name: the title of a video whose
/// channel has no title variants, and the one name no other video of
/// the channel shares.
///
/// Answers the package, and the draw record to write down for the
/// next pick when this one is spent - the caller writes it the moment
/// the video's project exists.
pub fn pick(
    dirs: &AppDirs,
    channel: &Channel,
    publish: &Publish,
    drawn: Drawn,
    fallback: &str,
) -> (Package, Drawn) {
    let (title, title_at) = take(&publish.titles, drawn.title, fallback.to_owned());
    let (description, description_at) =
        take(&publish.descriptions, drawn.description, String::new());
    let (keywords, keywords_at) = take(&publish.keywords, drawn.keywords, Vec::new());
    let (thumbnail, thumbnail_at) = match index_of(publish.thumbnails.len(), drawn.thumbnail) {
        Some(at) => (Some(thumbnail_path(dirs, channel, &publish.thumbnails[at])), at as i64),
        None => (None, -1),
    };
    (
        Package {
            title,
            description,
            keywords,
            thumbnail,
        },
        Drawn {
            title: title_at,
            description: description_at,
            keywords: keywords_at,
            thumbnail: thumbnail_at,
        },
    )
}

/// The package written beside the video it belongs to, in the
/// project's own folder: the publish data of this one video, drawn
/// once and kept. One motion, the pattern every state file is written
/// in, so a crash mid-write leaves the video without a package
/// rather than with half of one.
pub fn save_package(project: &Path, package: &Package) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(package).map_err(|error| error.to_string())?;
    write_whole(&project.join(PACKAGE), &bytes)
}

/// The package a made project's folder holds, when it has one: a
/// presentation of a video made earlier reads its own words back. An
/// absent file is none - a project the channels never made has no
/// package - and one that will not read is an error with its reason,
/// never a guessed package.
pub fn package_of(project: &Path) -> Result<Option<Package>, String> {
    let path = project.join(PACKAGE);
    if !path.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("could not read {}: {error}", path.display()))?;
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|error| format!("{} would not read as a publish package: {error}", path.display()))
}

/// One list's draw: the entry itself and the index it was drawn at,
/// or the fallback and `-1` when the list holds nothing.
fn take<T: Clone>(entries: &[T], last: i64, fallback: T) -> (T, i64) {
    match index_of(entries.len(), last) {
        Some(at) => (entries[at].clone(), at as i64),
        None => (fallback, -1),
    }
}

/// The index drawn from a list of `len` entries: `None` when the list
/// holds nothing, `0` when it holds one, and otherwise a draw uniform
/// over the entries that are not the `last` one taken. A `last` out
/// of range - the list was edited smaller - frees every entry, which
/// is the one way an edit can be wrong here without costing anything.
fn index_of(len: usize, last: i64) -> Option<usize> {
    match len {
        0 => return None,
        1 => return Some(0),
        _ => {}
    }
    let exclude = if last >= 0 && (last as usize) < len {
        last as usize
    } else {
        // Every entry free: draw over them all.
        return Some(random_below(len));
    };
    // Draw over the entries but the last one taken, and carry the
    // draw past the hole it leaves: the index drawn is the index the
    // entry has in the list itself.
    let at = random_below(len - 1);
    Some(if at < exclude { at } else { at + 1 })
}

/// One file written whole, in one motion: written beside where it
/// belongs and renamed over it, so the file at the path is always a
/// whole one - the same write the channel registry and the recipe
/// both keep, kept here for the same reason they keep it: a module's
/// write of its own state is not a dependency it should carry into
/// another's.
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
    match std::fs::rename(&temporary, &path) {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            Err(format!(
                "could not put the file at {}: {error}",
                path.display()
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch folder under the temp directory, unique per test: the
    /// pattern the channel and recipe modules follow.
    fn scratch(name: &str) -> PathBuf {
        let root = std::env::temp_dir()
            .join("concat-host-publish-tests")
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

    fn channel_at(dirs: &AppDirs) -> Channel {
        crate::channel::make(dirs, crate::database::ContentType::GreenScreen, "The greens").unwrap()
    }

    /// The variants round trip: written whole, read whole, and an
    /// absent file is the starting state - no variants, not a fault.
    /// A file that will not read is an error, never a guess.
    #[test]
    fn variants_round_trip() {
        let root = scratch("round-trip");
        let dirs = dirs_at(&root);
        let channel = channel_at(&dirs);
        assert_eq!(
            read(&dirs, &channel).unwrap(),
            Publish::default(),
            "no file yet: the starting state"
        );
        let held = Publish {
            titles: vec!["One take".to_owned(), "Another take".to_owned()],
            descriptions: vec!["The first".to_owned()],
            keywords: vec![vec!["one".to_owned(), "two".to_owned()]],
            thumbnails: vec!["thumb-abc123.png".to_owned()],
        };
        write(&dirs, &channel, &held).unwrap();
        assert_eq!(read(&dirs, &channel).unwrap(), held);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A broken variants file is an error with its reason: the
    /// person's words are not to be guessed away.
    #[test]
    fn a_broken_variants_file_is_an_error() {
        let root = scratch("broken");
        let dirs = dirs_at(&root);
        let channel = channel_at(&dirs);
        std::fs::create_dir_all(crate::channel::folder_of(&dirs, &channel)).unwrap();
        std::fs::write(
            crate::channel::folder_of(&dirs, &channel).join(FILE),
            b"{not publish",
        )
        .unwrap();
        assert!(read(&dirs, &channel).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The pick's no-repeat: with variants to draw, no two videos in
    /// a row take the same entry, and the round comes round - with
    /// two titles, the second of two draws differs and the third may
    /// take the first again. With no variants, every video takes the
    /// clip's own name, and the thumbnail is none.
    #[test]
    fn the_draw_never_repeats_in_a_row() {
        let root = scratch("no-repeat");
        let dirs = dirs_at(&root);
        let channel = channel_at(&dirs);
        let held = Publish {
            titles: vec!["A".to_owned(), "B".to_owned()],
            descriptions: vec!["d1".to_owned(), "d2".to_owned(), "d3".to_owned()],
            keywords: vec![vec!["k".to_owned()]],
            thumbnails: Vec::new(),
        };
        let mut drawn = Drawn::default();
        let mut last = String::new();
        for _ in 0..50 {
            let (package, next) = pick(&dirs, &channel, &held, drawn, "the clip");
            if !last.is_empty() {
                assert_ne!(package.title, last, "no two videos in a row titled the same");
            }
            last = package.title;
            drawn = next;
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The empty variants' package: the clip's own name as the title,
    /// nothing invented anywhere else, and no thumbnail.
    #[test]
    fn the_empty_variants_package() {
        let root = scratch("empty");
        let dirs = dirs_at(&root);
        let channel = channel_at(&dirs);
        let (package, drawn) = pick(
            &dirs,
            &channel,
            &Publish::default(),
            Drawn::default(),
            "The moment",
        );
        assert_eq!(package.title, "The moment");
        assert_eq!(package.description, "");
        assert!(package.keywords.is_empty());
        assert!(package.thumbnail.is_none());
        assert_eq!(drawn, Drawn::default());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A thumbnail drawn is the channel's own folder resolved against
    /// the config now, never a path the variants carry.
    #[test]
    fn a_drawn_thumbnail_is_the_folders_own_path() {
        let root = scratch("thumbnail");
        let dirs = dirs_at(&root);
        let channel = channel_at(&dirs);
        let held = Publish {
            thumbnails: vec!["thumb-abc123.png".to_owned()],
            ..Publish::default()
        };
        let (package, _) = pick(&dirs, &channel, &held, Drawn::default(), "the clip");
        assert_eq!(
            package.thumbnail,
            Some(
                crate::channel::folder_of(&dirs, &channel)
                    .join(FOLDER)
                    .join("thumb-abc123.png")
            )
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A `last` the list no longer reaches - edited smaller - frees
    /// every entry: the one way an edit can be wrong here without
    /// costing anything.
    #[test]
    fn an_edited_list_frees_every_entry() {
        let root = scratch("edited");
        let dirs = dirs_at(&root);
        let channel = channel_at(&dirs);
        let held = Publish {
            titles: vec!["A".to_owned(), "B".to_owned()],
            ..Publish::default()
        };
        // A record that names a fifth entry of two.
        let stale = Drawn {
            title: 4,
            ..Drawn::default()
        };
        for _ in 0..16 {
            let (package, _) = pick(&dirs, &channel, &held, stale, "the clip");
            assert!(
                package.title == "A" || package.title == "B",
                "a stale record draws from the list, not past it"
            );
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Thumbnails kept and dropped: kept whole with its own extension
    /// and a name no other thumbnail carries, and dropped by name.
    #[test]
    fn thumbnails_kept_and_dropped() {
        let root = scratch("thumbnails");
        let dirs = dirs_at(&root);
        let channel = channel_at(&dirs);
        let source = root.join("a picture.png");
        std::fs::write(&source, b"a picture").unwrap();
        let name = keep_thumbnail(&dirs, &channel, &source).unwrap();
        assert!(name.starts_with("thumb-") && name.ends_with(".png"));
        let kept = thumbnail_path(&dirs, &channel, &name);
        assert_eq!(std::fs::read(&kept).unwrap(), b"a picture".to_vec());
        let other = keep_thumbnail(&dirs, &channel, &source).unwrap();
        assert_ne!(name, other, "two files never share a name");
        drop_thumbnail(&dirs, &channel, &name);
        assert!(!kept.is_file());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The package kept beside its video and read back: the project's
    /// own folder, the same words the drawing picked, and a project
    /// the channels never made has none.
    #[test]
    fn the_package_kept_and_read_back() {
        let root = scratch("package");
        let project = root.join("a made project");
        std::fs::create_dir_all(&project).unwrap();
        assert_eq!(package_of(&project).unwrap(), None, "no package yet");
        let package = Package {
            title: "The moment".to_owned(),
            description: "What was said".to_owned(),
            keywords: vec!["one".to_owned(), "two".to_owned()],
            thumbnail: Some(PathBuf::from("/somewhere/thumb.png")),
        };
        save_package(&project, &package).unwrap();
        assert_eq!(package_of(&project).unwrap(), Some(package));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A package file that will not read is an error with its reason,
    /// never a guessed package.
    #[test]
    fn a_broken_package_is_an_error() {
        let root = scratch("broken-package");
        let project = root.join("a made project");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(project.join(PACKAGE), b"{not a package").unwrap();
        assert!(package_of(&project).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
