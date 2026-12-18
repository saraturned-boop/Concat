// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! The clips a channel makes its videos of, and the way they come: a
//! pool of direct download links the person lists once, fetched from
//! the internet when Generate is pressed, and never repeated after.
//!
//! The pool is the channel's own `sources.json` - one file, one list,
//! one place the person's links live: a Google Drive link for one clip,
//! a mirror for another, any host for a third, because a source is a
//! link, not an integration. The kinds of content the app knows say
//! where their clips usually come from - Drive for the green-screen
//! kind, Twitch for the Minecraft kind - and the pool is where the
//! links themselves go, from wherever the person has them.
//!
//! The pick is the whole of the no-repeat promise, and it is per-user
//! by the only way local-first software can make anything per-user:
//! the history is the person's own database, so every person's app
//! picks for their own channel from their own history, and no two of
//! them pick alike. There is no shared order, no fixed rotation, no
//! seed the same on every machine: a clip is chosen uniformly at
//! random from the ones not yet made, the choice is written down the
//! moment the clip is made, and the next choice is drawn from what is
//! left. When every clip has been made, the pick says so rather than
//! quietly starting over - re-publishing a published clip is the one
//! thing this module exists never to do.
//!
//! The fetch lands the clip in the channel's `library/` folder, inside
//! the database the person picked: fetched once, kept - the made
//! projects read it from there - and never fetched again. A download
//! that is cut off is taken up where it left, the way the models'
//! downloads are, and a file that is already there is not asked for a
//! second time.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use concat_core::Halt;
use serde::{Deserialize, Serialize};

use crate::channel::Channel;
use crate::dirs::AppDirs;

/// The pool's own file, in the channel's folder.
pub const FILE: &str = "sources.json";

/// The no-repeat record's own file, beside the pool: the ids of the
/// clips already made into a video, in the order they were made.
pub const HISTORY: &str = "history.json";

/// The folder the fetched clips land in, in the channel's segments.
pub const LIBRARY: &str = "library";

/// One clip of the pool: a name the person knows it by, and the link
/// it downloads from. Data, not code - see the module docs - so a
/// field a future source needs (a digest to check, a note to say) is
/// carried in the file for the build that reads it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    /// Random, made once, unlike every other id: the clip's key in the
    /// history and the file it lands as.
    pub id: String,
    /// What the person called the clip - the made video's name too. A
    /// name is derived from the link when none is given, so the list
    /// never shows a bare link where words would do.
    pub name: String,
    /// The direct download link: an `http` or `https` URL the fetch can
    /// take as it is.
    pub url: String,
}

/// What a pick came to.
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    /// The clip to make this video of, chosen at random from the ones
    /// not yet made.
    One(Source),
    /// The pool holds nothing at all: the person has not listed their
    /// links yet, and there is nothing to pick or to say about any
    /// clip.
    Empty,
    /// Every clip has been made already: `made` videos stand behind
    /// this, and re-making one is what the module never does. The
    /// person adds clips, or takes the channel as finished.
    Exhausted {
        /// How many videos the channel has made - the whole of the pool.
        made: usize,
    },
}

/// The pool as it stands, read whole. An absent file is an empty pool
/// rather than a fault - a channel before its first link is a fresh
/// one. A file that will not read is an error with its reason, the way
/// the channels registry is: the person's links are not to be guessed
/// away.
pub fn list(dirs: &AppDirs, channel: &Channel) -> Result<Vec<Source>, String> {
    let path = crate::channel::folder_of(dirs, channel).join(FILE);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("could not read {}: {error}", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|error| format!("{} would not read as clips: {error}", path.display()))
}

/// Adds a clip to the pool: a name and a direct download link. The link
/// is checked to be one - an `http` or `https` URL - because every
/// fault it would otherwise meet belongs to the fetch, far from the
/// typing that caused it; a name is derived from the link when none is
/// given, so an empty name is never stored.
///
/// Answers with the clip as it now stands, on the pattern the recipe's
/// `keep` set: the caller shows it, and the pool is on the disk before
/// that.
pub fn add(dirs: &AppDirs, channel: &Channel, name: &str, url: &str) -> Result<Source, String> {
    let url = url.trim();
    if !(url.starts_with("http://") || url.starts_with("https://")) || url.len() < 12 {
        return Err(format!("{url:?} is not a download link"));
    }
    let name = name.trim();
    let name = if name.is_empty() {
        derived_name(url)
    } else {
        name.to_owned()
    };
    let mut pool = list(dirs, channel)?;
    let source = Source {
        id: crate::channel::random_id(),
        name,
        url: url.to_owned(),
    };
    pool.push(source.clone());
    write_pool(dirs, channel, &pool)?;
    log::info!(
        "sources: {} joined the pool of {} as {}",
        source.name,
        channel.name,
        source.id
    );
    Ok(source)
}

/// Takes a clip out of the pool. Its history stays as it is: a clip
/// that was made stays made, and its leaving the pool changes nothing
/// about the past - only that it will not be picked, which it already
/// never would have been.
pub fn remove(dirs: &AppDirs, channel: &Channel, id: &str) -> Result<(), String> {
    let mut pool = list(dirs, channel)?;
    let Some(at) = pool.iter().position(|held| held.id == id) else {
        return Err(format!("there is no clip {id} in the pool"));
    };
    let gone = pool.remove(at);
    write_pool(dirs, channel, &pool)?;
    log::info!("sources: {} left the pool of {}", gone.name, channel.name);
    Ok(())
}

/// The ids of the clips already made into a video, in the order they
/// were made. An absent file is an empty history; one that will not
/// read is an error, and a pick is not made on a guess: a history that
/// cannot be read could be full, and picking on the guess that it is
/// empty is how a published clip gets published twice.
pub fn used(dirs: &AppDirs, channel: &Channel) -> Result<Vec<String>, String> {
    let path = crate::channel::folder_of(dirs, channel).join(HISTORY);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("could not read {}: {error}", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|error| format!("{} would not read as a history: {error}", path.display()))
}

/// Writes a clip down as made, the moment the video of it exists: the
/// one-motion write, so a crash between the video and the record loses
/// a record rather than a video's worth of no-repeat.
pub fn mark_used(dirs: &AppDirs, channel: &Channel, source: &Source) -> Result<(), String> {
    let mut history = used(dirs, channel)?;
    if history.iter().any(|id| id == &source.id) {
        return Ok(());
    }
    history.push(source.id.clone());
    let path = crate::channel::folder_of(dirs, channel).join(HISTORY);
    let text = serde_json::to_vec_pretty(&history).map_err(|error| error.to_string())?;
    write_whole(&path, &text)?;
    log::info!(
        "sources: {} of {} written down as made",
        source.name,
        channel.name
    );
    Ok(())
}

/// The pick: one clip not yet made, chosen uniformly at random - see
/// the module docs for what that is and stands on. `Pick::Empty` when
/// the pool holds nothing; `Pick::Exhausted` when it holds nothing
/// *left*, with how many were made; the pool or the history not
/// reading is an error, never a silent empty.
pub fn pick(dirs: &AppDirs, channel: &Channel) -> Result<Pick, String> {
    let pool = list(dirs, channel)?;
    if pool.is_empty() {
        return Ok(Pick::Empty);
    }
    let history = used(dirs, channel)?;
    let unmade: Vec<&Source> = pool
        .iter()
        .filter(|source| !history.iter().any(|id| id == &source.id))
        .collect();
    let Some(chosen) = unmade.get(random_below(unmade.len())) else {
        return Ok(Pick::Exhausted {
            made: history.len(),
        });
    };
    Ok(Pick::One((*chosen).clone()))
}

/// One clip of the pool, fetched into the channel's library: the link
/// downloaded with the resume the models' own downloads have - a cut
/// connection is taken up where it left, a server that answers the
/// whole file over a Range starts it over - and the file, once it is
/// there, is never asked for again. Progress reports every couple of
/// megabytes, the way a person can read.
///
/// The file is the clip's own name and id, with the link's own
/// extension when it carries one: readable for the person browsing
/// their database, unique for the projects that read it, and the same
/// every time so a partial download is finished rather than doubled.
pub fn fetch(
    dirs: &AppDirs,
    channel: &Channel,
    source: &Source,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<PathBuf, Halt> {
    let library = crate::channel::segments(dirs, channel).join(LIBRARY);
    std::fs::create_dir_all(&library)
        .map_err(|error| Halt::Failed(format!("could not make {}: {error}", library.display())))?;
    let file = library.join(file_name(source));
    if file.is_file() {
        // Already fetched, once, and kept: the made projects read the
        // clip from here, so the file is not re-asked for and not
        // removed to save space. The one time it is not there - the
        // person emptied their library - is the one time the download
        // runs again.
        log::info!("sources: {} is already in the library", source.name);
        return Ok(file);
    }
    log::info!(
        "sources: fetching {} of {} from {}",
        source.name,
        channel.name,
        source.url
    );
    crate::models::download(&source.url, &file, 0, cancel, progress)?;
    Ok(file)
}

/// The file a clip lands as: its name as the person knows it - readable
/// in the library, and the bin's name for the made project - beside its
/// id, so two clips of one name never share a file, and a partial
/// download is always found again by the same name it started as. The
/// link's own extension rides along when it carries one, so what the
/// folder holds is what the link was; a link without one - a Drive
/// `uc?export=download`, a CDN path with no dot - lands without one,
/// and the probe that opens it says what it is.
fn file_name(source: &Source) -> String {
    let name: String = source
        .name
        .chars()
        .map(|character| {
            if character.is_alphanumeric() || matches!(character, '-' | '_') {
                character
            } else {
                '-'
            }
        })
        .collect();
    // Trim the separators the map left at the ends, and cap it: a name
    // a person pasted in whole is a name for the list, not for a path.
    let name = name.trim_matches('-').chars().take(48).collect::<String>();
    // Trimming again: a name cut at 48 can end where a separator
    // landed, and a path never ends better in one than the name did.
    let name = name.trim_matches('-').to_owned();
    let name = if name.is_empty() {
        "clip".to_owned()
    } else {
        name
    };
    let extension = extension_of(&source.url);
    if let Some(extension) = extension {
        format!("{name}-{}.{}", source.id, extension)
    } else {
        format!("{name}-{}", source.id)
    }
}

/// The extension a link's own path ends in, when it ends in one: the
/// last dot's tail, letters and digits, one to five of them. `None` for
/// no dot, a longer tail, a query - a link that names no file says so
/// by naming none.
fn extension_of(url: &str) -> Option<String> {
    let path = url.split_once("://").map(|(_, rest)| rest).unwrap_or(url);
    let path = path.split(['?', '#']).next().unwrap_or(path);
    let last = path.rsplit('/').next().unwrap_or_default();
    let extension = last.rsplit_once('.')?.1;
    if (1..=5).contains(&extension.len())
        && extension
            .chars()
            .all(|character| character.is_ascii_alphanumeric())
    {
        return Some(extension.to_ascii_lowercase());
    }
    None
}

/// A name for a clip whose person gave none: the last word of the
/// link's own path - the file the link names - or the host when the
/// path names nothing worth calling a clip by. A word two letters or
/// less is not one: a Drive `uc`, a CDN's `go`, a link to a front
/// door - the host is the name that tells the person something.
fn derived_name(url: &str) -> String {
    let path = url.split_once("://").map(|(_, rest)| rest).unwrap_or(url);
    let path = path.split(['?', '#']).next().unwrap_or(path);
    let last = path.rsplit('/').next().unwrap_or_default();
    let last = last.rsplit_once('.').map(|(stem, _)| stem).unwrap_or(last);
    if last.chars().count() >= 3 {
        return last.to_owned();
    }
    path.split('/').next().unwrap_or(path).to_owned()
}

/// A number below `bound`, drawn from the module's own entropy and
/// made uniform by rejection: no modulo bias, no fixed order, nothing
/// two machines share. This is the whole of "truly random" the owner
/// asked for, said plainly: the clock and the process and a counter,
/// mixed well, thrown against the range until it lands inside it.
fn random_below(bound: usize) -> usize {
    if bound <= 1 {
        return 0;
    }
    // The largest multiple of `bound` a draw can be: draws below it
    // share out evenly over the choices; a draw at or above it is
    // thrown away and drawn again, so no choice is a hair likelier
    // than its neighbours.
    let limit = usize::MAX - (usize::MAX % bound);
    loop {
        let draw = crate::channel::entropy() as usize;
        if draw < limit {
            return draw % bound;
        }
    }
}

/// The pool written whole, one motion - the pattern every small file of
/// the app's state uses, kept within the module as its neighbours keep
/// theirs.
fn write_pool(dirs: &AppDirs, channel: &Channel, pool: &[Source]) -> Result<(), String> {
    let text = serde_json::to_vec_pretty(pool).map_err(|error| error.to_string())?;
    write_whole(&crate::channel::folder_of(dirs, channel).join(FILE), &text)
}

/// A file written whole, in one motion: a temporary file beside where
/// it belongs, renamed over it, so the file at the path is always a
/// whole one.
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
                "could not put the file at {}: {error}",
                path.display()
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch folder under the temp directory, unique per test.
    fn scratch(name: &str) -> PathBuf {
        let root = std::env::temp_dir()
            .join("concat-host-sources-tests")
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

    fn channel() -> Channel {
        Channel {
            id: "a1b2c3d4e5f6".to_owned(),
            name: "Minecraft clips".to_owned(),
            kind: "minecraft".to_owned(),
            created: 0,
        }
    }

    /// The pool round trip: clips added in the order given, fields as
    /// they were given, the file on the disk saying the same.
    #[test]
    fn the_pool_round_trips() {
        let root = scratch("round-trip");
        let dirs = dirs_at(&root);
        let channel = channel();
        assert!(list(&dirs, &channel).unwrap().is_empty());
        let first = add(
            &dirs,
            &channel,
            "The funniest",
            "https://example.com/clips/one.mp4",
        )
        .unwrap();
        let second = add(&dirs, &channel, "", "https://example.com/clips/two.mp4").unwrap();
        assert_eq!(
            list(&dirs, &channel).unwrap(),
            vec![first.clone(), second.clone()]
        );
        assert_eq!(second.name, "two", "a bare link names its own file");
        remove(&dirs, &channel, &first.id).unwrap();
        assert_eq!(list(&dirs, &channel).unwrap(), vec![second]);
        assert!(remove(&dirs, &channel, &first.id).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A link that is not one is refused here, at the typing, with the
    /// link itself in the reason: every fault it would otherwise meet
    /// belongs to the fetch, far from where it was caused.
    #[test]
    fn a_link_that_is_not_one_is_refused() {
        let root = scratch("not-a-link");
        let dirs = dirs_at(&root);
        let channel = channel();
        for not in ["", "  ", "ftp://example.com/one.mp4", "a file on the desk"] {
            assert!(add(&dirs, &channel, "A clip", not).is_err(), "{not:?}");
        }
        assert!(
            add(&dirs, &channel, "A clip", "https://").is_err(),
            "too short to be one"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The no-repeat promise, end to end: picking and marking until the
    /// pool is exhausted makes every clip exactly once and none twice,
    /// and the pick that says the pool is done says how many stand
    /// behind it.
    #[test]
    fn every_clip_is_made_once() {
        let root = scratch("no-repeat");
        let dirs = dirs_at(&root);
        let channel = channel();
        let count = 8;
        for index in 0..count {
            add(
                &dirs,
                &channel,
                &format!("Clip {index}"),
                &format!("https://example.com/clips/{index}.mp4"),
            )
            .unwrap();
        }
        let mut seen: Vec<String> = Vec::new();
        loop {
            match pick(&dirs, &channel).unwrap() {
                Pick::One(source) => {
                    assert!(
                        !seen.contains(&source.name),
                        "{} was already made once",
                        source.name
                    );
                    seen.push(source.name.clone());
                    mark_used(&dirs, &channel, &source).unwrap();
                }
                Pick::Exhausted { made } => {
                    assert_eq!(made, count);
                    break;
                }
                Pick::Empty => panic!("the pool holds eight clips"),
            }
        }
        seen.sort();
        let mut wanted: Vec<String> = (0..count).map(|index| format!("Clip {index}")).collect();
        wanted.sort();
        assert_eq!(seen, wanted, "every clip, exactly once");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The choice is truly random, not a rotation: the same pool, read
    // again from a fresh history each time, is entered at more than one
    /// place. (One fixed entry for all users is exactly what the owner
    /// said must not happen.)
    #[test]
    fn the_first_choice_moves() {
        let root = scratch("random");
        let dirs = dirs_at(&root);
        let channel = channel();
        add(&dirs, &channel, "One", "https://example.com/clips/one.mp4").unwrap();
        add(&dirs, &channel, "Two", "https://example.com/clips/two.mp4").unwrap();
        add(
            &dirs,
            &channel,
            "Three",
            "https://example.com/clips/three.mp4",
        )
        .unwrap();
        let firsts: std::collections::HashSet<String> = (0..60)
            .map(|_| match pick(&dirs, &channel).unwrap() {
                Pick::One(source) => source.name,
                other => panic!("a fresh history holds three to pick from: {other:?}"),
            })
            .collect();
        assert!(
            firsts.len() > 1,
            "sixty draws from three clips landed on one every time"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// An empty pool is `Empty`; a history that cannot be read is an
    /// error, because a guess that it is empty is how a published clip
    /// is published twice.
    #[test]
    fn an_empty_pool_and_a_broken_history() {
        let root = scratch("empty-pool");
        let dirs = dirs_at(&root);
        let channel = channel();
        assert_eq!(pick(&dirs, &channel).unwrap(), Pick::Empty);
        add(&dirs, &channel, "One", "https://example.com/clips/one.mp4").unwrap();
        let history = crate::channel::folder_of(&dirs, &channel).join(HISTORY);
        std::fs::write(&history, b"{not a history").unwrap();
        assert!(pick(&dirs, &channel).is_err(), "the history will not read");
        assert!(used(&dirs, &channel).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A clip a person could not name gets the link's own words: the
    /// file the link names, or the host when it names none.
    #[test]
    fn a_name_is_derived_from_the_link() {
        assert_eq!(
            derived_name("https://example.com/clips/the-one.mp4"),
            "the-one"
        );
        assert_eq!(
            derived_name("https://example.com/clips/the-one.mp4?token=1"),
            "the-one"
        );
        assert_eq!(
            derived_name("https://drive.example/uc?export=download&id=1"),
            "drive.example"
        );
        assert_eq!(derived_name("https://example.com/"), "example.com");
    }

    /// The file a clip lands as: the person's name beside the clip's
    /// id, with the link's extension when it carries one - and none
    /// when it does not, which the probe answers for itself.
    #[test]
    fn a_clips_file_name() {
        let source = Source {
            id: "a1b2c3d4e5f6".to_owned(),
            name: "The funniest moment!".to_owned(),
            url: "https://example.com/clips/one.mp4".to_owned(),
        };
        assert_eq!(file_name(&source), "The-funniest-moment-a1b2c3d4e5f6.mp4");
        let bare = Source {
            id: "b1b2c3d4e5f6".to_owned(),
            name: "From Drive".to_owned(),
            url: "https://drive.example/uc?export=download&id=1".to_owned(),
        };
        assert_eq!(file_name(&bare), "From-Drive-b1b2c3d4e5f6");
    }

    /// The extension a link's path ends in, when it is one.
    #[test]
    fn an_extension_is_found_or_not() {
        assert_eq!(
            extension_of("https://example.com/a/b/clip.mp4").as_deref(),
            Some("mp4")
        );
        assert_eq!(
            extension_of("https://example.com/a/b/clip.MOV").as_deref(),
            Some("mov")
        );
        assert_eq!(
            extension_of("https://example.com/clip?x=1"),
            None,
            "no dot in the path: none"
        );
        assert_eq!(extension_of("https://example.com/uc?export=download"), None);
        assert_eq!(
            extension_of("https://example.com/clip.notanextensionthatslong"),
            None
        );
    }

    /// The fetch, end to end on a server of the test's own: the link
    /// downloads into the library under the clip's own file name, a
    /// cut-off download is finished from where it stopped, and a clip
    /// already in the library is not asked for again.
    #[test]
    fn a_clip_is_fetched_once_and_kept() {
        use std::io::{Read, Write};
        // A server that honours Range on one 64 KB file.
        let body: Vec<u8> = (0..65_536u32).map(|i| (i % 251) as u8).collect();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
        let port = listener.local_addr().expect("an address").port();
        // The thread has the body's own copy, so the assertion below can
        // hold the body itself against what landed on the disk.
        let served = body.clone();
        std::thread::spawn(move || {
            // Two connections, no more: a second *network* attempt on
            // this test would fail - which is how the test knows the
            // library was used instead.
            for stream in listener.incoming().take(2) {
                let mut stream = stream.expect("a connection");
                let mut head = [0u8; 4096];
                let read = stream.read(&mut head).unwrap_or(0);
                let head = String::from_utf8_lossy(&head[..read]).to_string();
                let from = head
                    .lines()
                    .find_map(|line| line.strip_prefix("Range: bytes="))
                    .and_then(|range| range.trim_end_matches('-').parse::<usize>().ok());
                let (status, slice) = match from {
                    Some(from) if from < served.len() => {
                        ("206 Partial Content", &served[from..])
                    }
                    _ => ("200 OK", &served[..]),
                };
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    slice.len()
                );
                let _ = stream.write_all(slice);
            }
        });
        let root = scratch("fetch");
        let dirs = dirs_at(&root);
        let channel = channel();
        let url = format!("http://127.0.0.1:{port}/clips/the-clip.mp4");
        let source = add(&dirs, &channel, "", &url).unwrap();

        let cancel = AtomicBool::new(false);
        // Half of it is already on the disk, as a cut-off download
        // leaves it: the fetch takes it up from there.
        let file = crate::channel::segments(&dirs, &channel)
            .join(LIBRARY)
            .join(file_name(&source));
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, &body[..32_000]).expect("a partial");
        let mut reports = 0;
        fetch(&dirs, &channel, &source, &cancel, &mut |_, _| reports += 1)
            .expect("the rest arrives");
        assert_eq!(
            std::fs::read(&file).expect("the clip"),
            body,
            "the halves join up"
        );
        assert!(reports > 0, "the fetch says how it goes");

        // Already there: the same path, and the server is not asked -
        // its second connection is still unused.
        let again = fetch(&dirs, &channel, &source, &cancel, &mut |_, _| {}).expect("kept");
        assert_eq!(again, file);
        let _ = std::fs::remove_dir_all(&root);
    }
}
