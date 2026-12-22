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
//! the database the person picked: the original file's own bytes from
//! Google Drive or the link's host - never a preview, transcode or HTML
//! page - verified as a playable video before it is allowed into the
//! library, then kept and never fetched again. A download that is cut
//! off is taken up from the byte it stopped on in the hidden `.fetch`
//! staging folder, and a verified clip is recognised in O(1) by its
//! receipt and exact size.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use concat_core::Halt;
use serde::{Deserialize, Serialize};

use crate::channel::{Channel, random_below};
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
    crate::source_fetch::validate_source_url(url)?;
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

/// A verified clip already in the library, remembered so the next press
/// checks one file's size rather than downloading or decoding again.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FetchReceipt {
    file_name: String,
    bytes: u64,
}

fn plain_file_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\'])
}

/// Whether a finished file is a video clip a project can read, not an
/// HTML page, a Drive error screen or a still picture served for a link.
///
/// Checks the container and its video track with FFmpeg, refuses still
/// images and zero-length files, decodes the first picture, and on clips
/// longer than four seconds decodes near the end too - the commonest
/// silent failure of a cut-off download is a file whose opening plays
/// and whose last seconds are missing.
fn verify_video_file(path: &Path) -> Result<(), crate::source_fetch::VerifyError> {
    use crate::source_fetch::VerifyError;
    use concat_media::FrameSource;

    let info = concat_media::probe(path).map_err(|error| {
        VerifyError::corrupt(format!("the file is not a readable video: {error}"))
    })?;
    let video = info
        .video
        .as_ref()
        .ok_or_else(|| VerifyError::not_video("the file has no video track".to_owned()))?;
    let seconds = info.duration.map(|d| d.as_f64());
    if seconds.is_some_and(|d| d <= 0.0) {
        return Err(VerifyError::not_video(
            "the clip has zero duration".to_owned(),
        ));
    }
    let still_codec = matches!(
        video.codec.as_str(),
        "png" | "mjpeg" | "bmp" | "webp" | "tiff" | "jpeg2000"
    );
    if still_codec && seconds.is_none_or(|d| d <= 1.0) {
        return Err(VerifyError::not_video(format!(
            "the link served a still {} picture rather than a video clip",
            video.codec
        )));
    }

    let mut head = concat_media::Decoder::open(path, &concat_media::DecodeOptions::default())
        .map_err(|error| VerifyError::corrupt(format!("cannot open the video decoder: {error}")))?;
    match head.next_frame() {
        Ok(Some(_)) => {}
        Ok(None) => {
            return Err(VerifyError::corrupt(
                "the video track decodes no frames at all".to_owned(),
            ));
        }
        Err(error) => {
            return Err(VerifyError::corrupt(format!(
                "the first frame does not decode: {error}"
            )));
        }
    }
    drop(head);

    if let Some(d) = seconds
        && d > 4.0
        && let Some(seek) = concat_core::time::Rational::approximate(d - 2.0)
    {
        let mut tail = concat_media::Decoder::open(
            path,
            &concat_media::DecodeOptions::default().starting_at(seek),
        )
        .map_err(|error| {
            VerifyError::corrupt(format!("cannot read near the clip's end: {error}"))
        })?;
        match tail.next_frame() {
            Ok(Some(_)) => {}
            Ok(None) => {
                return Err(VerifyError::corrupt(
                    "nothing decodes near the end of the clip: the download is cut short"
                        .to_owned(),
                ));
            }
            Err(error) => {
                return Err(VerifyError::corrupt(format!(
                    "the end of the clip does not decode: {error}"
                )));
            }
        }
    }
    Ok(())
}

/// One clip of the pool, fetched into the channel's library at the
/// original file's own quality and verified before it lands.
///
/// Google Drive share links and confirmation pages are resolved through
/// Drive's own download form with cross-host cookies, then the exact
/// original bytes are pulled (with `Range` + `If-Range` resume when cut
/// off) and checked by `verify_video_file`. A verified clip is kept in
/// the library and never fetched again: a receipt beside the staging
/// area names it and its exact byte size, and an older library file is
/// verified once before being trusted or replaced. Progress reports
/// bytes received and expected in total.
pub fn fetch(
    dirs: &AppDirs,
    channel: &Channel,
    source: &Source,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<PathBuf, Halt> {
    use crate::source_fetch;
    use std::time::Duration;

    crate::source_fetch::validate_source_url(&source.url).map_err(Halt::Failed)?;

    let library = crate::channel::segments(dirs, channel).join(LIBRARY);
    let staging = library.join(".fetch");
    std::fs::create_dir_all(&staging)
        .map_err(|error| Halt::Failed(format!("could not make {}: {error}", staging.display())))?;

    let receipt_path = staging.join(format!(
        "{}.receipt.json",
        source_fetch::staging_key(&source.id, &source.url)
    ));
    if let Some(receipt) = std::fs::read_to_string(&receipt_path)
        .ok()
        .and_then(|text| serde_json::from_str::<FetchReceipt>(&text).ok())
        .filter(|receipt| plain_file_name(&receipt.file_name) && receipt.bytes > 0)
    {
        let target = library.join(&receipt.file_name);
        if std::fs::metadata(&target)
            .map(|meta| meta.is_file() && meta.len() == receipt.bytes)
            .unwrap_or(false)
        {
            log::info!(
                "sources: {} is already verified in the library",
                source.name
            );
            return Ok(target);
        }
    }

    // A clip fetched by an older build sits directly in `library/`. Keep
    // it when it really is a playable video (and write its receipt so
    // later presses do not probe it again); replace it when it was an
    // HTML page, an error screen or a cut-off file saved under the clip's
    // name.
    let legacy = library.join(file_name(source));
    if legacy.is_file() {
        match verify_video_file(&legacy) {
            Ok(()) => {
                let bytes = std::fs::metadata(&legacy).map(|m| m.len()).unwrap_or(0);
                if bytes > 0 {
                    if let Ok(text) = serde_json::to_vec(&FetchReceipt {
                        file_name: file_name(source),
                        bytes,
                    }) {
                        let _ = write_whole(&receipt_path, &text);
                    }
                    log::info!("sources: {} is already in the library", source.name);
                    return Ok(legacy);
                }
            }
            Err(why) => {
                log::warn!(
                    "sources: {} in the library is not a usable clip ({}) - fetching it fresh",
                    legacy.display(),
                    why.message
                );
                let _ = std::fs::remove_file(&legacy);
            }
        }
    }

    log::info!(
        "sources: fetching {} of {} from {}",
        source.name,
        channel.name,
        source.url
    );
    let http = |url: &str, headers: &[(String, String)]| {
        let result = crate::net::get_unfollowed(
            url,
            Duration::from_secs(20),
            Duration::from_secs(30),
            crate::net::Trust::System,
            &|request: ureq::Request| {
                let mut request = request;
                for (name, value) in headers {
                    request = request.set(name.as_str(), value.as_str());
                }
                request
            },
        );
        match result {
            Ok(response) => Ok(source_fetch::HttpResponse::from_ureq(response)),
            Err(failure) => {
                let crate::net::Failure { error, cause, .. } = *failure;
                let message = error.to_string();
                match error {
                    ureq::Error::Status(_, response) => {
                        Ok(source_fetch::HttpResponse::from_ureq(response))
                    }
                    ureq::Error::Transport(_) => {
                        let retryable = !matches!(
                            cause,
                            crate::net::Cause::Blocked
                                | crate::net::Cause::Proxy
                                | crate::net::Cause::Certificate
                                | crate::net::Cause::Dns
                        );
                        Err(source_fetch::HttpError { message, retryable })
                    }
                }
            }
        }
    };
    let fetched = match source_fetch::fetch(
        &source.url,
        &staging,
        &source.id,
        cancel,
        progress,
        &http,
        &verify_video_file,
    ) {
        Ok(fetched) => fetched,
        Err(source_fetch::FetchFailure::Cancelled) => return Err(Halt::Cancelled),
        Err(source_fetch::FetchFailure::Failed(message)) => return Err(Halt::Failed(message)),
    };

    let mut final_name = source_fetch::target_file_name(
        &source.name,
        &source.id,
        &source.url,
        fetched.remote_filename.as_deref(),
        &fetched.final_url,
    );
    if !plain_file_name(&final_name) {
        final_name = file_name(source);
    }
    let target = library.join(&final_name);
    if let Err(error) = std::fs::rename(&fetched.staged, &target) {
        if target.exists() && std::fs::remove_file(&target).is_ok() {
            std::fs::rename(&fetched.staged, &target)
        } else {
            Err(error)
        }
    }
    .map_err(|error| {
        Halt::Failed(format!(
            "could not move the verified clip to {}: {error}",
            target.display()
        ))
    })?;

    // A link-derived name (Drive's "view" or "Drive a1b2c3") becomes the
    // file's real title once Drive tells us what the file is called, so
    // projects and posts are named after the clip rather than its link.
    if source_fetch::is_auto_name(&source.name, &source.url)
        && let Some(title) = fetched
            .remote_filename
            .as_deref()
            .and_then(source_fetch::remote_title)
        && let Ok(mut pool) = list(dirs, channel)
        && let Some(held) = pool.iter_mut().find(|held| held.id == source.id)
    {
        held.name = title;
        if let Err(error) = write_pool(dirs, channel, &pool) {
            log::warn!("sources: could not write the clip's real name: {error}");
        }
    }

    if let Ok(text) = serde_json::to_vec(&FetchReceipt {
        file_name: final_name.clone(),
        bytes: fetched.bytes,
    }) && let Err(error) = write_whole(&receipt_path, &text)
    {
        log::warn!("sources: could not write the library receipt: {error}");
    }
    source_fetch::discard_staging(&staging, &source.id, &source.url);
    log::info!(
        "sources: {} landed verified ({} bytes) at {}",
        source.name,
        fetched.bytes,
        target.display()
    );
    Ok(target)
}

/// The file an older fetch landed as, kept to find a library's existing
/// clips: the person's name beside its id and the link's extension.
fn file_name(source: &Source) -> String {
    crate::source_fetch::file_name(&source.name, &source.id, &source.url)
}

/// A name for a clip whose person gave none: the last word of the
/// link's own path - the file the link names - or the host when the
/// path names nothing worth calling a clip by. A word two letters or
/// less is not one: a Drive `uc`, a CDN's `go`, a link to a front
/// door - the host is the name that tells the person something.
fn derived_name(url: &str) -> String {
    crate::source_fetch::derived_name(url)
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
            crate::source_fetch::extension_of("https://example.com/a/b/clip.mp4").as_deref(),
            Some("mp4")
        );
        assert_eq!(
            crate::source_fetch::extension_of("https://example.com/a/b/clip.MOV").as_deref(),
            Some("mov")
        );
        assert_eq!(
            crate::source_fetch::extension_of("https://example.com/clip?x=1"),
            None,
            "no dot in the path: none"
        );
        assert_eq!(
            crate::source_fetch::extension_of("https://example.com/uc?export=download"),
            None
        );
        assert_eq!(
            crate::source_fetch::extension_of("https://example.com/clip.notanextensionthatslong"),
            None
        );
    }

    /// Encodes a real, decodable H.264 clip larger than one network
    /// buffer so a download and a resume move real video bytes.
    fn test_clip_bytes() -> Vec<u8> {
        use concat_core::frame::Frame;
        use concat_core::time::FrameRate;
        use concat_media::{EncodeOptions, Encoder, RateMode, VideoCodec};

        let dir = scratch("fixture");
        let path = dir.join("fixture.mp4");
        let options = EncodeOptions {
            codec: VideoCodec::H264,
            preset: "ultrafast".to_owned(),
            crf: 16,
            rate_mode: RateMode::Vbr,
            bitrate_kbps: 0,
            ten_bit: false,
            color_range: concat_media::ColorRange::Limited,
            hardware: false,
            threads: 0,
            software_only: false,
        };
        let mut encoder =
            Encoder::create(&path, 320, 180, FrameRate::THIRTY, &options).expect("encodes");
        let mut seed: u32 = 0x1234_5678;
        for _ in 0..90 {
            let mut rgba = vec![0u8; 320 * 180 * 4];
            for pixel in rgba.chunks_exact_mut(4) {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                pixel.copy_from_slice(&[
                    (seed & 255) as u8,
                    ((seed >> 8) & 255) as u8,
                    ((seed >> 16) & 255) as u8,
                    255,
                ]);
            }
            let frame = Frame::from_rgba(320, 180, rgba).expect("RGBA frame");
            encoder.write_frame(&frame).expect("writes a frame");
        }
        encoder.finish().expect("finishes the clip");
        let bytes = std::fs::read(&path).expect("reads the clip");
        assert!(
            bytes.len() > 65_536,
            "the fixture is larger than a read chunk"
        );
        let _ = std::fs::remove_dir_all(&dir);
        bytes
    }

    /// The fetch, end to end on a server of the test's own: a bogus file
    /// left under the clip's name by an older build is not trusted, the
    /// real clip lands byte-for-byte as the server sent it, and a second
    /// fetch answers from the library without touching the network.
    #[test]
    fn a_clip_is_fetched_once_and_kept() {
        use std::io::{Read, Write};

        let body = test_clip_bytes();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
        let port = listener.local_addr().expect("an address").port();
        let served = body.clone();
        let server = std::thread::spawn(move || {
            // Exactly one connection: a second network fetch finds the
            // listener gone and fails.
            if let Some(Ok(mut stream)) = listener.incoming().next() {
                let mut head = [0u8; 4096];
                let read = stream.read(&mut head).unwrap_or(0);
                assert!(read > 0, "the client sent a request");
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    served.len()
                );
                let _ = stream.write_all(&served);
            }
        });

        let root = scratch("fetch");
        let dirs = dirs_at(&root);
        let channel = channel();
        let url = format!("http://127.0.0.1:{port}/clips/the-clip.mp4");
        let source = add(&dirs, &channel, "", &url).unwrap();

        // An older build's non-video file sitting in `library/`.
        let legacy = crate::channel::segments(&dirs, &channel)
            .join(LIBRARY)
            .join(file_name(&source));
        std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        std::fs::write(&legacy, b"<html>quota exceeded</html>").expect("writes a bogus legacy");

        let cancel = AtomicBool::new(false);
        let fetched = fetch(&dirs, &channel, &source, &cancel, &mut |_, _| {})
            .expect("the real clip is fetched");
        assert!(fetched.is_file());
        assert_eq!(
            std::fs::read(&fetched).expect("reads the clip"),
            body,
            "original bytes, unchanged"
        );
        server.join().expect("the server served one request");

        // Already there: no server is listening any more, yet the fetch
        // answers from the library at once.
        let again = fetch(&dirs, &channel, &source, &cancel, &mut |_, _| {}).expect("kept");
        assert_eq!(again, fetched);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A download stopped part way is taken up from its partial bytes
    /// with a `Range` request, and the resumed file is byte-identical to
    /// the server's original.
    #[test]
    fn a_cut_off_clip_is_resumed_byte_exactly() {
        use std::io::{Read, Write};
        use std::sync::Arc;
        use std::time::Duration;

        let body = test_clip_bytes();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
        let port = listener.local_addr().expect("an address").port();
        let served = body.clone();
        let server = std::thread::spawn(move || {
            let first = listener
                .incoming()
                .next()
                .expect("a first request")
                .expect("ok");
            let mut stream = first;
            stream
                .set_write_timeout(Some(Duration::from_secs(15)))
                .unwrap();
            let mut head = [0u8; 4096];
            let _ = stream.read(&mut head);
            let slice = &served[..65_536];
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nAccept-Ranges: bytes\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                served.len()
            );
            let _ = stream.write_all(slice);
            let _ = stream.flush();
            std::thread::sleep(Duration::from_millis(600));
            for chunk in served[65_536..].chunks(8192) {
                if stream.write_all(chunk).is_err() {
                    break;
                }
                let _ = stream.flush();
            }
            drop(stream);

            let mut second = listener
                .incoming()
                .next()
                .expect("a second request")
                .expect("ok");
            second
                .set_write_timeout(Some(Duration::from_secs(15)))
                .unwrap();
            let mut head = [0u8; 4096];
            let read = second.read(&mut head).unwrap_or(0);
            let text = String::from_utf8_lossy(&head[..read]).into_owned();
            let from = text
                .lines()
                .find_map(|line| {
                    let lower = line.to_ascii_lowercase();
                    lower
                        .strip_prefix("range: bytes=")?
                        .split('-')
                        .next()?
                        .parse::<usize>()
                        .ok()
                })
                .expect("the resumed fetch sends a Range header");
            assert!(
                from > 0 && from < served.len(),
                "resume continues from a partial offset, from {from}"
            );
            let rest = &served[from..];
            let _ = write!(
                second,
                "HTTP/1.1 206 Partial Content\r\nContent-Type: video/mp4\r\nContent-Range: bytes {}-{}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                from,
                served.len() - 1,
                served.len(),
                rest.len()
            );
            let _ = second.write_all(rest);
        });

        let root = scratch("resume");
        let dirs = dirs_at(&root);
        let channel = channel();
        let url = format!("http://127.0.0.1:{port}/clips/the-clip.mp4");
        let source = add(&dirs, &channel, "Half", &url).unwrap();

        let cancel = Arc::new(AtomicBool::new(false));
        let stopper = {
            let cancel = Arc::clone(&cancel);
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(250));
                cancel.store(true, std::sync::atomic::Ordering::Relaxed);
            })
        };
        let first = fetch(&dirs, &channel, &source, &cancel, &mut |_, _| {});
        stopper.join().unwrap();
        assert_eq!(
            first,
            Err(Halt::Cancelled),
            "the first fetch stops on cancel"
        );

        let cancel = AtomicBool::new(false);
        let resumed = fetch(&dirs, &channel, &source, &cancel, &mut |_, _| {})
            .expect("the cut-off download finishes from its Range");
        server.join().expect("the server saw the resume");
        assert_eq!(
            std::fs::read(&resumed).expect("reads the resumed clip"),
            body,
            "the joined file is byte-identical to the original"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
