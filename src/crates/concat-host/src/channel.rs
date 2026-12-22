// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! The person's channels: one channel for each thing they make - a
//! Minecraft-clips channel, a green-screen channel for each of two
//! channels of their own - so each has its own settings, its own pool of
//! clips, and its own list of what it has already made, entered from the
//! launch screen at any time.
//!
//! A channel is data, not code, on the pattern the recipe set: an entry
//! in one registry file, and a folder of its own beside it.
//!
//! ```text
//! <the config the app runs on>          (the database's when one is in use)
//!     channels.json                     the registry: every channel, in the
//!                                        order they were made
//!     channels/
//!         <the channel's id>/
//!             recipe.json               what Generate applies (see `recipe`)
//!             background.png, music.mp3 the recipe's assets
//!             sources.json              the pool of clips (see `sources`)
//!             history.json              the clips already made (no repeats)
//!     segments/                          what the channels make, per channel
//!         <the channel's id>/
//!             library/                  the fetched clips, kept once fetched
//!             <a made project>/         one folder a made video
//!             <a made project>.mp4      the written video beside it
//! ```
//!
//! The registry is the list the launch screen shows; the folder is the
//! channel's whole life, so the two can never disagree about what exists.
//! The id is random - drawn from entropy, not counted - so two databases
//! made by two people never name two channels the same and swap their
//! made content when one is imported to the other's machine.
//!
//! What a channel's folder starts from: the kind's own folder under
//! `production/`, the recipe and its assets, when one is there. That
//! folder is where a build without channels tuned the recipe of the
//! kind; a channel of that kind starts from what was tuned, and its own
//! edits from then on are its alone - a second channel of the same kind
//! starts from the same seed and goes its own way, which is exactly the
//! promise of a channel: the same kind, tuned twice, for two channels
//! of the person's own. The kind's own folder is not changed by any of
//! this; it is the seed every new channel of the kind starts from.
//!
//! What removal takes and what it leaves: the registry entry and the
//! channel's folder under `channels/` go - the recipe, the pool, the
//! history. The `segments/` folder stays: the videos already made are
//! the person's, made and on the disk, and a channel being removed is
//! not a person asking for their videos to go with it.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::database::ContentType;
use crate::dirs::AppDirs;

/// The registry of every channel, under the config the app runs on.
pub const REGISTRY: &str = "channels.json";

/// The folder every channel's own state lives in, under the config:
/// one folder a channel, named by its id.
pub const FOLDER: &str = "channels";

/// The folder the channels' made content lives in, at the database's
/// root - or under the config, when no database is in use and the
/// platform's own config is the app's state: the same split `AppDirs`
/// makes, the same way.
pub const SEGMENTS: &str = "segments";

/// One channel: a kind of content the person makes, named as they named
/// it, with its own recipe and its own pool behind it in its own folder.
///
/// The kind is held as `ContentType::as_str` spells it, not as the enum:
/// a channel made by a newer build of a kind this build does not know
/// keeps opening - its folder is its own, its recipe is read with the
/// generic defaults, and it is listed as itself rather than refused.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Channel {
    /// Random, made once, never reused: the folder's name and the
    /// channel's key in every list. Two machines naming two channels
    /// the same is fine; the ids telling them apart is the whole of
    /// what the id is for.
    pub id: String,
    /// What the person called it - "Minecraft clips", "the second
    /// channel" - shown on the launch screen and on the channel's sheet.
    pub name: String,
    /// The kind it makes, as `ContentType::as_str` spells it: the recipe
    /// it started from, the mark its card draws.
    pub kind: String,
    /// When it was made, as seconds since the epoch: a fact about the
    /// channel, read for a report and never for a decision.
    pub created: u64,
}

impl Channel {
    /// The kind it makes, when this build knows the name. `None` for a
    /// newer build's kind - kept, listed as itself, and never refused.
    pub fn content(&self) -> Option<ContentType> {
        ContentType::from_name(&self.kind)
    }

    /// Which mark the channel's card draws: 0 the green-screen, 1 the
    /// Minecraft, 2 a kind this build does not know. The numbers are the
    /// window's - the same index the first-run choice's cards answer with.
    pub fn kind_index(&self) -> i32 {
        match self.content() {
            Some(ContentType::GreenScreen) => 0,
            Some(ContentType::Minecraft) => 1,
            None => 2,
        }
    }
}

/// The registry as it stands: every channel, in the order they were
/// made. An absent file is no channels rather than a fault - a database
/// before its first channel is a fresh one. A file that will not read
/// is an error with its reason: the channels list is the person's, and
/// guessing it empty would silently throw their channels away.
pub fn list(dirs: &AppDirs) -> Result<Vec<Channel>, String> {
    let path = dirs.config.join(REGISTRY);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("could not read {}: {error}", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|error| format!("{} would not read as channels: {error}", path.display()))
}

/// The channel with this id, when the registry holds one.
pub fn of(dirs: &AppDirs, id: &str) -> Option<Channel> {
    list(dirs).ok()?.into_iter().find(|held| held.id == id)
}

/// Makes a channel of `kind`, named `name`, and answers with it. Its
/// folder is made empty and the registry gains the channel at its end -
/// the newest, shown last - written whole in one motion.
///
/// The name is the caller's to have picked: the window offers the kind's
/// own words as the default, in the language chosen, and the engine has
/// no words of its own. A blank name is refused rather than named here.
///
/// The folder starts from the kind's own under `production/` when one is
/// there - the recipe a build without channels tuned, and its assets -
/// so a channel starts from what was tuned rather than from nothing.
/// See the module docs for what that is the seed of.
pub fn make(dirs: &AppDirs, kind: ContentType, name: &str) -> Result<Channel, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("a channel needs a name".to_owned());
    }
    let mut channels = list(dirs)?;
    let id = unused(&channels)?;
    let channel = Channel {
        id: id.clone(),
        name: name.to_owned(),
        kind: kind.as_str().to_owned(),
        created: now(),
    };
    let folder = folder_of(dirs, &channel);
    std::fs::create_dir_all(&folder)
        .map_err(|error| format!("could not make {}: {error}", folder.display()))?;
    seed_from_kind(dirs, kind, &folder);
    channels.push(channel.clone());
    write_registry(dirs, &channels)?;
    log::info!(
        "channels: {} of the {} kind made, as {}",
        channel.name,
        kind.as_str(),
        folder.display()
    );
    Ok(channel)
}

/// Gives a channel of the registry a new name. Nothing on the disk is
/// named by it - the folders are named by the id - so this is the
/// registry's one line and nothing more.
pub fn rename(dirs: &AppDirs, id: &str, name: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("a channel needs a name".to_owned());
    }
    let mut channels = list(dirs)?;
    let Some(held) = channels.iter_mut().find(|held| held.id == id) else {
        return Err(format!("there is no channel {id} to rename"));
    };
    held.name = name.to_owned();
    write_registry(dirs, &channels)
}

/// Removes a channel from the registry and takes its folder under
/// `channels/` with it - the recipe, the pool, the history. The
/// `segments/` folder stays: the made videos are the person's. Answers
/// with the channel as it stood, so the caller can say what went.
pub fn remove(dirs: &AppDirs, id: &str) -> Result<Channel, String> {
    let mut channels = list(dirs)?;
    let Some(at) = channels.iter().position(|held| held.id == id) else {
        return Err(format!("there is no channel {id} to remove"));
    };
    let channel = channels.remove(at);
    write_registry(dirs, &channels)?;
    let folder = folder_of(dirs, &channel);
    if let Err(error) = std::fs::remove_dir_all(&folder) {
        // The registry is already rewritten and the channel is gone from
        // every list; a folder that would not go is said, not fatal -
        // it is a folder nothing will ever look in again.
        log::warn!(
            "channels: {} would not go: {error}; it is left behind",
            folder.display()
        );
    }
    log::info!(
        "channels: {} removed; its made videos stay at {}",
        channel.name,
        segments(dirs, &channel).display()
    );
    Ok(channel)
}

/// The channel's own folder, under the config: `channels/<id>/`. The
/// recipe, the pool and the history are all in it, so the channel's
/// whole life is one folder to copy or to inspect.
pub fn folder_of(dirs: &AppDirs, channel: &Channel) -> PathBuf {
    dirs.config.join(FOLDER).join(&channel.id)
}

/// Where the channel's made content goes: `segments/<id>/` at the root
/// of the database - the folder the person picked for the app's life -
/// or under the config when no database is in use and the platform's
/// own config is the app's state, the same split `AppDirs` itself
/// makes. The fetched clips' `library/` and every made project are in
/// it, by the id that never changes when the channel is renamed.
pub fn segments(dirs: &AppDirs, channel: &Channel) -> PathBuf {
    let root = crate::database::within(&dirs.config)
        .unwrap_or_else(|| dirs.config.clone())
        .join(SEGMENTS);
    let _ = std::fs::create_dir_all(&root);
    root.join(&channel.id)
}

/// A fresh id, unlike every id the registry holds: random, from
/// entropy, not counted - see the module docs for why random is the
/// whole point of it.
fn unused(held: &[Channel]) -> Result<String, String> {
    for _ in 0..32 {
        let id = random_id();
        if !held.iter().any(|channel| channel.id == id) {
            return Ok(id);
        }
    }
    Err("no id came out unused for a new channel; try again".to_owned())
}

/// Copies the kind's own folder - `production/<kind>/`, the recipe and
/// its assets, when a build without channels tuned one - into the new
/// channel's folder. Nothing is refused when there is nothing there:
/// the channel simply opens on the kind's defaults, which is what a
/// fresh kind's own folder would have said too.
fn seed_from_kind(dirs: &AppDirs, kind: ContentType, into: &Path) {
    let from = dirs.config.join(crate::recipe::FOLDER).join(kind.as_str());
    let Ok(entries) = std::fs::read_dir(&from) else {
        return;
    };
    for entry in entries.filter_map(|entry| entry.ok()) {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_file() {
            continue;
        }
        let name = entry.file_name();
        if let Err(error) = std::fs::copy(from.join(&name), into.join(&name)) {
            log::warn!(
                "channels: the kind's {} would not seed the channel: {error}",
                name.to_string_lossy()
            );
        }
    }
}

/// The registry written whole, one motion: a temporary file that
/// renames over the real one, the pattern the database's own state
/// uses, kept here within the module as the recipe keeps its own.
fn write_registry(dirs: &AppDirs, channels: &[Channel]) -> Result<(), String> {
    let text = serde_json::to_vec_pretty(channels).map_err(|error| error.to_string())?;
    let path = dirs.config.join(REGISTRY);
    let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(format!(
            "could not write {}: it names no file",
            path.display()
        ));
    };
    let mut spelled = name.to_os_string();
    spelled.push(format!(".saving.{}", std::process::id()));
    let temporary = dir.join(spelled);
    std::fs::write(&temporary, &text)
        .map_err(|error| format!("could not write {}: {error}", temporary.display()))?;
    match std::fs::rename(&temporary, &path) {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            Err(format!(
                "could not put the channels at {}: {error}",
                path.display()
            ))
        }
    }
}

/// Seconds since the epoch, as the database's own header counts them.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|passed| passed.as_secs())
        .unwrap_or_default()
}

/// The one source of entropy in the host crate: a 64-bit number drawn
/// from the clock, the process and a counter of its own draws, mixed
/// by Splitmix64. No dependency, no device, nothing shared between
/// processes - and nothing *fixed*: two machines running this code at
/// two moments draw two numbers with nothing in common, which is the
/// property the channel ids, the clip picks and the publish draws all
/// stand on. See [`crate::sources`] and [`crate::publish`] for their
/// own uses of it.
pub fn entropy() -> u64 {
    /// The draws this process has made, so two in the same nanosecond
    /// still differ.
    static DRAWS: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|passed| passed.as_nanos() as u64)
        .unwrap_or_default();
    let draw = DRAWS.fetch_add(1, Ordering::Relaxed);
    // The pid mixes the machine in, the counter the calls, and
    // Splitmix64 avalanches the three into unrecognisable bits.
    splitmix64(nanos ^ (u64::from(std::process::id()) << 32) ^ draw.rotate_left(17))
}

/// A draw below `bound`, uniformly: the largest multiple of `bound` a
/// draw can be is the limit, and a draw at or above it is thrown away
/// and drawn again, so no choice is a hair likelier than its
/// neighbours. Public because the clips' pick in [`crate::sources`]
/// and the publish pick in [`crate::publish`] both draw through it:
/// both are picks a no-repeat record of the person's own stands on,
/// and both stand on this one even share of the entropy.
pub fn random_below(bound: usize) -> usize {
    if bound <= 1 {
        return 0;
    }
    let limit = usize::MAX - (usize::MAX % bound);
    loop {
        let draw = entropy() as usize;
        if draw < limit {
            return draw % bound;
        }
    }
}

/// A random id for a thing: `entropy` as twelve hex characters.
/// Twelve, because a channel folder is typed by a person one day - into
/// a file manager, into a backup - and twelve is short enough to read
/// while still being random enough to never meet its neighbour: the
/// birthday odds on forty thousand channels are still under one in a
/// million.
pub fn random_id() -> String {
    format!("{:012x}", entropy())
}

/// Splitmix64: the one mixer the host's entropy needs. Public because
/// the sources' pick draws through it too; nothing else should.
pub fn splitmix64(mut state: u64) -> u64 {
    state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut mixed = state;
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^ (mixed >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch folder under the temp directory, unique per test: the
    /// pattern the database and recipe modules follow.
    fn scratch(name: &str) -> PathBuf {
        let root = std::env::temp_dir()
            .join("concat-host-channel-tests")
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

    /// The registry round trip: made channels are listed in the order
    /// they were made, with every field they were made with, and the
    /// file on the disk says the same.
    #[test]
    fn channels_round_trip() {
        let root = scratch("round-trip");
        let dirs = dirs_at(&root);
        assert!(list(&dirs).unwrap().is_empty(), "no channels yet");
        let first = make(&dirs, ContentType::Minecraft, "Minecraft clips").unwrap();
        let second = make(&dirs, ContentType::GreenScreen, "The greens").unwrap();
        assert_eq!(
            list(&dirs).unwrap(),
            vec![first.clone(), second.clone()],
            "the order they were made"
        );
        assert_ne!(first.id, second.id);
        assert_eq!(of(&dirs, &second.id), Some(second));
        assert_eq!(of(&dirs, "not-there"), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A channel's folders: its own state under the config, its made
    /// content under the database's root - and under the config when
    /// there is no database, the split `AppDirs` itself makes.
    #[test]
    fn a_channels_folders() {
        let root = scratch("folders");
        let dirs = dirs_at(&root);
        let channel = make(&dirs, ContentType::Minecraft, "Minecraft clips").unwrap();
        assert_eq!(
            folder_of(&dirs, &channel),
            root.join("config").join(FOLDER).join(&channel.id)
        );
        assert_eq!(
            segments(&dirs, &channel),
            root.join("config").join(SEGMENTS).join(&channel.id),
            "no database: the config is the root"
        );
        // A database's config is the database's own `config/`, so the
        // segments land at the database's root - the folder the person
        // picked - not inside the config.
        let database = root.join("VidPilot");
        std::fs::create_dir_all(database.join("config")).unwrap();
        let dirs_in = AppDirs {
            config: database.join("config"),
            data: dirs_at(&root).data,
        };
        let channel_in = make(&dirs_in, ContentType::Minecraft, "Minecraft clips").unwrap();
        assert_eq!(
            segments(&dirs_in, &channel_in),
            database.join(SEGMENTS).join(&channel_in.id)
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A blank name is refused: the name is the caller's to have picked,
    /// in the words of the language chosen, and the engine does not
    /// invent one.
    #[test]
    fn a_blank_name_is_refused() {
        let root = scratch("blank");
        let dirs = dirs_at(&root);
        assert!(make(&dirs, ContentType::Minecraft, "   ").is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A channel of a kind with a tuned recipe starts from it: the
    /// recipe file and its assets are copied into the channel's folder,
    /// and the kind's own folder is not touched - it is the seed the
    /// next channel of the kind starts from too.
    #[test]
    fn a_channel_is_seeded_from_the_kinds_recipe() {
        let root = scratch("seeded");
        let dirs = dirs_at(&root);
        let kind = dirs
            .config
            .join(crate::recipe::FOLDER)
            .join(ContentType::Minecraft.as_str());
        std::fs::create_dir_all(&kind).unwrap();
        std::fs::write(kind.join(crate::recipe::FILE), br#"{"musicVolume":0.2}"#).unwrap();
        std::fs::write(kind.join("music.mp3"), b"a tone").unwrap();

        let channel = make(&dirs, ContentType::Minecraft, "Minecraft clips").unwrap();
        let folder = folder_of(&dirs, &channel);
        assert_eq!(
            std::fs::read(folder.join(crate::recipe::FILE)).unwrap(),
            br#"{"musicVolume":0.2}"#.to_vec()
        );
        assert_eq!(
            std::fs::read(folder.join("music.mp3")).unwrap(),
            b"a tone".to_vec()
        );
        // The kind's own folder stands: the seed of the next channel.
        assert!(kind.join(crate::recipe::FILE).is_file());

        // And the kind's folder being empty seeds nothing: the channel
        // opens on the defaults, which is what an absent recipe is.
        let other = make(&dirs, ContentType::GreenScreen, "Greens").unwrap();
        assert!(!folder_of(&dirs, &other).join(crate::recipe::FILE).is_file());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Renaming is the registry's one line; removing takes the channel's
    /// folder and leaves the made videos - the person's, on the disk.
    #[test]
    fn rename_and_remove() {
        let root = scratch("rename-remove");
        let dirs = dirs_at(&root);
        let channel = make(&dirs, ContentType::Minecraft, "Minecraft clips").unwrap();
        rename(&dirs, &channel.id, "The clips").unwrap();
        assert_eq!(list(&dirs).unwrap()[0].name, "The clips");
        assert_eq!(
            folder_of(&dirs, &channel),
            dirs.config.join(FOLDER).join(&channel.id),
            "the folder is the id's, not the name's"
        );

        let segments = segments(&dirs, &channel);
        std::fs::create_dir_all(segments.join("a made project")).unwrap();
        let gone = remove(&dirs, &channel.id).unwrap();
        assert_eq!(gone.id, channel.id);
        assert!(list(&dirs).unwrap().is_empty());
        assert!(
            !folder_of(&dirs, &channel).exists(),
            "the channel's state went"
        );
        assert!(
            segments.join("a made project").is_dir(),
            "the made videos stay"
        );
        assert!(remove(&dirs, &channel.id).is_err(), "already gone");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A registry that will not read is an error with its reason, never
    /// a silent empty list: the channels are the person's.
    #[test]
    fn a_broken_registry_is_an_error() {
        let root = scratch("broken");
        let dirs = dirs_at(&root);
        std::fs::create_dir_all(&dirs.config).unwrap();
        std::fs::write(dirs.config.join(REGISTRY), b"{not channels").unwrap();
        assert!(list(&dirs).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The ids are random, not counted: two draws share nothing, which
    /// is the property that keeps two databases' channels apart.
    #[test]
    fn the_ids_are_random() {
        let ids: Vec<String> = (0..64).map(|_| random_id()).collect();
        let distinct: std::collections::HashSet<&String> = ids.iter().collect();
        assert_eq!(distinct.len(), ids.len(), "every id differs");
        assert!(ids.iter().all(|id| id.len() == 12), "twelve hex characters");
    }
}
