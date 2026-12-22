// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! The production itself: a clip arrives, and the recipe the person
//! tuned is applied to it, whole, making a finished project of it - and
//! the one press that does everything: pick a clip of the channel's
//! pool at random, fetch it, make the project, write the video.
//!
//! This is the core of the automation and the whole of its promise:
//! nothing is asked at the moment a clip arrives - the recipe was the
//! asking, on the production settings page - and what it answered is
//! what this puts on the document: the frame in the recipe's shape,
//! the clip fitted or filled into it, the person's background behind,
//! their words over, their music under at their volume, their effects
//! as layer clips, every clip's volume as they set it. Every step is
//! a command through the session, the way every edit this app makes
//! is a command: checked, undoable, one document, the same for the
//! window and the phone and the agents.
//!
//! [`produce`] is the half a fetcher hands a clip to; [`generate`] is
//! the whole of one press on a channel: the pick and the no-repeat
//! record behind it, the fetch of the link into the channel's library,
//! the project made and saved in the channel's own segments folder,
//! and the video written beside it - the export the app already runs,
//! out of process the way the window's own exports are, so a driver
//! that dies costs the export its one try and not the editor. The
//! clip is written down as made the moment its project exists, so no
//! press ever makes a video of a clip the channel has already
//! published - the one rule the pick stands on.
//!
//! What a clip brings that the recipe does not say - its length, its
//! own sound, its rate - is read, not asked: the probe that the bin's
//! own import runs is the probe here, so a fetched clip and a dropped
//! clip are the same thing to the engine, and one is never favored.
//! What the recipe says that the clip cannot take - an effect whose
//! package is not in this build's catalogue, an asset file that is
//! not there any more - is skipped with its reason in the log: the
//! segment is made of what is there, the way a project whose file went
//! missing opens with its media offline rather than refusing to open.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use concat_core::Halt;
use concat_doc::commands::{Command, Edge, Framing, KeyProperty};
use concat_doc::model::{Background, Color, Ease, ItemId, MediaId, SequenceId, Title};
use concat_doc::{Tick, TickDur, TickLen};

use crate::dirs::AppDirs;
use crate::export::{self, ColorRange, ExportSpec, RateMode, VideoCodec};
use crate::media;
use crate::projects;
use crate::publish;
use crate::recipe::{AssetKind, Recipe, Scope};
use crate::session::Session;

/// The rate a produced segment runs at only when the clip itself says
/// no rate (a still or a stream without one): 30 a second, the rate the
/// Shorts platforms run at. A clip that has a rate always keeps it,
/// whatever shape the recipe gives the canvas - re-timing 60 fps
/// footage to 30 would throw half its motion away.
const RATE: (u32, u32) = (30, 1);

/// The frame a segment is made in when the clip carries no picture of
/// its own to take one from: an audio-only source, a stream the probe
/// could not read. The Shorts shape, because the automation's frame
/// is the shorts' - and because this is the fallback, never a choice.
const FALLBACK_FRAME: (u32, u32) = (1080, 1920);

/// One press on a channel's Generate, and everything it made.
#[derive(Clone, Debug)]
pub struct Made {
    /// The clip the pick chose - named so the caller can say which clip
    /// the video was made of.
    pub source: crate::sources::Source,
    /// The project the recipe made of the clip, saved in the channel's
    /// own segments folder: openable, editable, exportable again the
    /// way any project is.
    pub project: projects::ProjectInfo,
    /// The written video, beside the project it came from.
    pub video: PathBuf,
    /// The publish package this video goes out with - one of each of
    /// the channel's variants, drawn when the project existed and kept
    /// beside the video, in the project's own folder. The default
    /// package, when the channel has no variants, titles the video with
    /// the clip's own name. See `publish` for the whole of it.
    pub package: publish::Package,
}

/// Why one press did not make a video. The words for these are the
/// window's, in the language chosen; what each variant carries is what
/// those words need to say.
#[derive(Clone, Debug)]
pub enum Fault {
    /// The person stopped it. Nothing is said - the person knows.
    Cancelled,
    /// The channel's pool holds no clips at all: the links were never
    /// listed. The thing to do is add them, and the words say that.
    NoSources,
    /// Every clip of the pool has been made already - `made` videos
    /// stand behind this - and no clip is ever made twice. The thing to
    /// do is add more clips, and the words say that.
    Exhausted {
        /// How many videos the channel has made.
        made: usize,
    },
    /// The pool or the no-repeat record would not read, with its
    /// reason: a pick is not made on a guess, because a guessed-empty
    /// record is how a made clip is made twice.
    Pool(String),
    /// The clip's link did not come, with the reason the network gave.
    Fetch(String),
    /// The project would not be made, with its reason.
    Make(String),
    /// The video would not write, with its reason - and the project
    /// was made, and is carried: it is on the disk, openable, and the
    /// person has lost a video's writing, not a video.
    Export {
        /// The project that was made before the writing failed.
        project: projects::ProjectInfo,
        /// Why the writing failed.
        why: String,
    },
}

/// Where one press has got, as it goes: the fetch says its bytes, and
/// the export says its frames. The window says each in the language
/// chosen; the making is one instant and says nothing.
#[derive(Clone, Copy, Debug)]
pub enum Step {
    /// The clip is coming over the network: bytes of the whole.
    Fetching {
        /// Bytes landed.
        received: u64,
        /// Bytes in all, when the server said.
        total: u64,
    },
    /// The project is being made and saved - one instant of it.
    Making,
    /// The video is being written: frames of the whole.
    Exporting {
        /// Frames drawn.
        frame: i64,
        /// Frames in all.
        total: i64,
    },
}

/// Produces one segment: the project it makes of `clip` under the
/// recipe of the `scope` - a channel's own, as Generate does, or the
/// kind's, as the seed a channel started from - made in `location`
/// under `name` and saved, with its path answered back for the caller
/// to export or to open.
///
/// The project is made at the recipe's shape (the clip's own when the
/// recipe's width or height is zero - see the recipe's docs), at the
/// clip's own frame rate and colour space, with black behind - the
/// shape the recipe carries, because a channel's shape is the recipe's
/// one fact that is not a choice. The clip is placed at the start of
/// the timeline on the lane the app's own placing picks, and the
/// background is either a still from the bin behind everything or a
/// clip of its own on the lowest lane, so a moving background is
/// behind the moving subject and not behind the still the command
/// would need. The words go over everything, each the whole length of
/// the segment; the music goes under at its volume, trimmed to the
/// segment's end so a long track does not make the video longer; the
/// effects go on as layer clips over the whole span.
pub fn produce(
    dirs: &AppDirs,
    scope: &Scope,
    clip: &Path,
    location: &str,
    name: &str,
) -> Result<projects::ProjectInfo, String> {
    let recipe = Recipe::load(dirs, scope)?;
    // The probe is the bin's own: a fetched clip and a dropped clip are
    // the same thing to the engine. It is run once, here, because the
    // frame the project opens on is the clip's own when the recipe
    // imposes none - and a clip that will not probe is an error to the
    // caller, not an empty project saved over quietly: a fetched clip
    // that will not open is a fault a person must hear.
    let summary = media::probe(&clip.to_string_lossy())?;
    let media = summary.to_new_media();
    let (width, height) = if recipe.width == 0 || recipe.height == 0 {
        media
            .size
            .map(|size| (size.width.get(), size.height.get()))
            .unwrap_or(FALLBACK_FRAME)
    } else {
        (recipe.width, recipe.height)
    };
    // The clip's own rate always: "as the clip is" runs at the clip's
    // own pace, and a recipe's canvas size says nothing about the
    // rate. Only a clip with no rate to keep (a still, a stream that
    // said none) gets the fallback.
    let (num, den) = media
        .rate
        .map(|rate| (rate.num(), rate.den()))
        .unwrap_or(RATE);
    let (num, den) = (i64::from(num), i64::from(den));
    let info = projects::create(location, name, width, height, num, den, [0, 0, 0, 255])?;
    let mut session = Session::open_info(&info)?;
    produce_within(&mut session, dirs, scope, &recipe, media);
    session.save(None)?;
    log::info!(
        "automate: a segment made as the project {} at {}",
        info.name,
        info.path
    );
    Ok(info)
}

/// Applies the recipe to `clip` inside a session that is already open:
/// the whole of [`produce`] after the project is made and before it is
/// saved. Its own function because the test drives it on a session it
/// made itself, on the pattern the export tests drive the session
/// directly.
///
/// Every fault here is said in the log rather than answered as an
/// error: a segment is made of what is there. The clip's own probe was
/// the one fault answered to the caller, and it was answered before
/// the project was made; everything after it is placement, and a
/// placement that cannot be made is skipped with its reason, the
/// project whole around what could be.
fn produce_within(
    session: &mut Session,
    dirs: &AppDirs,
    scope: &Scope,
    recipe: &Recipe,
    media: concat_doc::model::Media,
) {
    let length = media.length;
    // The timeline takes the clip's own colour (HLG or PQ for HDR
    // footage), so the export reads the picture in its real signal
    // rather than treating an HDR source as SDR.
    if let Some(sequence) = session.showing() {
        let mut frame = session.frame();
        frame.color = media.color.clone();
        if let Err(said) = session.apply(&Command::SetTimelineVideo { sequence, frame }) {
            log::warn!("automate: the timeline's colour was not set: {said}");
        }
    }
    // A moving background goes on the timeline *first* - the stack
    // draws the higher lane over the lower, and the first-placed clip
    // holds the lowest lane - so the subject lands above it whatever
    // either's length. A still behind everything is the sequence's
    // own background and cares nothing for order.
    let background = place_background(session, dirs, scope, recipe, session.showing());
    let Some(clip_item) = add_clip(session, media) else {
        return;
    };
    // What is placed on the timeline is what texts, music and effects
    // span: the item's own placed length in exact ticks, not the
    // container's unrounded seconds (nor one tick when a length is
    // missing).
    let span = session
        .document()
        .items
        .get(clip_item)
        .map(|item| item.len)
        .or(length)
        .unwrap_or(TickLen::ONE);
    place_clip(session, clip_item, recipe);
    if let Some(background) = background {
        trim_background(session, background, span);
    }
    place_texts(session, recipe, span);
    place_music(session, dirs, scope, recipe, span);
    place_effects(session, recipe, span);
}

/// One file into the bin and a clip of it at the start of the
/// timeline, on the lane the app's own placing picks. Answers with the
/// clip's item: everything else is placed over it.
fn add_clip(session: &mut Session, media: concat_doc::model::Media) -> Option<ItemId> {
    let Ok(change) = session.apply(&Command::AddMedia {
        media: media.clone(),
    }) else {
        log::warn!("automate: the clip would not go into the bin; nothing was placed");
        return None;
    };
    let media_id = change
        .applied
        .created
        .and_then(|any| any.typed::<MediaId>())
        .or_else(|| by_path(session, &media));
    let Some(media_id) = media_id else {
        log::warn!("automate: the clip has no id in the bin; nothing was placed");
        return None;
    };
    let Ok(change) = session.apply(&Command::AddClipAtFirstFree {
        media: media_id,
        start: Tick::ZERO,
    }) else {
        log::warn!("automate: the clip would not go onto the timeline; nothing was placed");
        return None;
    };
    change.applied.created.and_then(|any| any.typed::<ItemId>())
}

/// The id of the file in the bin by its path, when the add answered
/// with nothing: an entry that was already there, found by the fact
/// the bin itself knows a file by - `addMedia` answers an existing
/// file with that file's id, so this is the belt to that command's
/// braces, not a path that is ever taken on a fresh project.
fn by_path(session: &Session, media: &concat_doc::model::Media) -> Option<MediaId> {
    session
        .document()
        .media
        .iter()
        .find_map(|(id, held)| (held.path == media.path).then_some(id))
}

/// The clip into the frame as the recipe says: filled, covering, or
/// fitted inside, and its own volume as the recipe set it.
fn place_clip(session: &mut Session, item: ItemId, recipe: &Recipe) {
    let framing = if recipe.fill {
        Framing::Fill
    } else {
        Framing::Fit
    };
    if let Err(said) = session.apply(&Command::FrameClip {
        item,
        framing,
        at: Tick::ZERO,
    }) {
        log::warn!("automate: the clip was not framed: {said}");
    }
    if recipe.clip_volume != 1.0 {
        let key = Command::SetClipKey {
            item,
            property: KeyProperty::Volume,
            at: Tick::ZERO,
            value: recipe.clip_volume,
            ease: Ease::LINEAR,
        };
        if let Err(said) = session.apply(&key) {
            log::warn!("automate: the clip's volume was not set: {said}");
        }
    }
}

/// The recipe's background, behind everything: a still from the bin
/// as the sequence's own background, enlarged to cover; a video as a
/// clip of its own, filled to cover, placed *before* the subject so
/// the stack - which draws the higher lane over the lower - puts it
/// underneath whatever the two lengths are. A background whose file
/// is no longer there is skipped with its reason in the log, the way a
/// project whose media went missing is offline rather than refused.
///
/// Answers with the clip a moving background is, held for the trim
/// that takes its tail to the segment's end; a still answers nothing.
fn place_background(
    session: &mut Session,
    dirs: &AppDirs,
    scope: &Scope,
    recipe: &Recipe,
    sequence: Option<SequenceId>,
) -> Option<PlacedBackground> {
    let background = recipe.background.as_ref()?;
    let path = Recipe::asset_path(dirs, scope, background);
    if !path.is_file() {
        log::warn!(
            "automate: the background {} is not there; the default frame shows",
            path.display()
        );
        return None;
    }
    let Ok(summary) = media::probe(&path.to_string_lossy()) else {
        log::warn!(
            "automate: the background {} would not probe; the default frame shows",
            path.display()
        );
        return None;
    };
    let media = summary.to_new_media();
    let Ok(change) = session.apply(&Command::AddMedia {
        media: media.clone(),
    }) else {
        log::warn!("automate: the background would not go into the bin");
        return None;
    };
    let Some(media_id) = change
        .applied
        .created
        .and_then(|any| any.typed::<MediaId>())
        .or_else(|| by_path(session, &media))
    else {
        log::warn!("automate: the background has no id in the bin");
        return None;
    };
    match background.kind {
        AssetKind::Image => {
            let Some(sequence) = sequence else {
                log::warn!("automate: no sequence is showing for a background");
                return None;
            };
            let command = Command::SetTimelineBackground {
                sequence,
                background: Background::Image(media_id),
            };
            if let Err(said) = session.apply(&command) {
                log::warn!("automate: the background was not set: {said}");
            }
            None
        }
        // A video background is a clip like the subject is: placed
        // first, so the subject lands on a lane above it; framed to
        // fill, so it covers the frame behind whatever shows over it.
        AssetKind::Video | AssetKind::Audio => {
            let Ok(change) = session.apply(&Command::AddClipAtFirstFree {
                media: media_id,
                start: Tick::ZERO,
            }) else {
                log::warn!("automate: the background video was not placed");
                return None;
            };
            let Some(item) = change.applied.created.and_then(|any| any.typed::<ItemId>()) else {
                log::warn!("automate: the background video has no id");
                return None;
            };
            if let Err(said) = session.apply(&Command::FrameClip {
                item,
                framing: Framing::Fill,
                at: Tick::ZERO,
            }) {
                log::warn!("automate: the background video was not filled: {said}");
            }
            Some(PlacedBackground {
                item,
                length: media.length,
            })
        }
    }
}

/// A moving background once it is on the timeline: the clip, held for
/// the trim that keeps a long background from making the video longer
/// than the clip it is behind.
struct PlacedBackground {
    /// The background's clip.
    item: ItemId,
    /// How long the background's file is, when the probe said.
    length: Option<TickLen>,
}

/// A background longer than the segment it is behind has its tail
/// taken to the segment's end, the same rule the music is under. A
/// shorter background is not stretched: it ends early, and the frame
/// shows the default canvas from wherever it ended.
fn trim_background(session: &mut Session, background: PlacedBackground, span: TickLen) {
    let Some(length) = background.length.filter(|length| length.get() > span.get()) else {
        return;
    };
    let trim = Command::TrimClip {
        item: background.item,
        edge: Edge::Tail,
        delta: -TickDur::new(length.get() - span.get()),
        ripple: false,
    };
    if let Err(said) = session.apply(&trim) {
        log::warn!("automate: the background was not trimmed to the clip: {said}");
    }
}

/// The recipe's words, over everything, each the whole length of the
/// segment. An overlay with no words is left out: the page holds a
/// new overlay that has not been typed into yet, and the segment is
/// not made to carry an empty promise.
fn place_texts(session: &mut Session, recipe: &Recipe, span: TickLen) {
    for overlay in &recipe.texts {
        if overlay.content.trim().is_empty() {
            continue;
        }
        let title = Title {
            content: overlay.content.clone(),
            font_size: overlay.font_size,
            color: Color {
                r: overlay.color[0],
                g: overlay.color[1],
                b: overlay.color[2],
                a: overlay.color[3],
            },
            ..Title::default()
        };
        let command = Command::AddTextClip {
            start: Tick::ZERO,
            len: Some(span),
            lane: None,
            above: true,
            offset_y: Some(overlay.offset_y),
            title: Some(title),
        };
        if let Err(said) = session.apply(&command) {
            log::warn!("automate: a text was not placed: {said}");
        }
    }
}

/// The recipe's music, under everything at its volume, its tail taken
/// to the segment's end so a track longer than the clip does not make
/// the video longer than the clip. A music file that is not there any
/// more is skipped with its reason, like the background. A track
/// shorter than the clip is not stretched: the recipe says the music,
/// not how long it plays, and a short track ending early is what the
/// person chose.
fn place_music(
    session: &mut Session,
    dirs: &AppDirs,
    scope: &Scope,
    recipe: &Recipe,
    span: TickLen,
) {
    let Some(music) = recipe.music.as_ref() else {
        return;
    };
    let path = Recipe::asset_path(dirs, scope, music);
    if !path.is_file() {
        log::warn!(
            "automate: the music {} is not there; the segment has no music",
            path.display()
        );
        return;
    }
    let Ok(summary) = media::probe(&path.to_string_lossy()) else {
        log::warn!(
            "automate: the music {} would not probe; the segment has no music",
            path.display()
        );
        return;
    };
    let media = summary.to_new_media();
    let length = media.length;
    let Ok(change) = session.apply(&Command::AddMedia {
        media: media.clone(),
    }) else {
        log::warn!("automate: the music would not go into the bin");
        return;
    };
    let Some(media_id) = change
        .applied
        .created
        .and_then(|any| any.typed::<MediaId>())
        .or_else(|| by_path(session, &media))
    else {
        log::warn!("automate: the music has no id in the bin");
        return;
    };
    let Ok(change) = session.apply(&Command::AddClipAtFirstFree {
        media: media_id,
        start: Tick::ZERO,
    }) else {
        log::warn!("automate: the music would not go onto the timeline");
        return;
    };
    let Some(item) = change.applied.created.and_then(|any| any.typed::<ItemId>()) else {
        log::warn!("automate: the music's clip has no id");
        return;
    };
    if recipe.music_volume != 1.0 {
        let key = Command::SetClipKey {
            item,
            property: KeyProperty::Volume,
            at: Tick::ZERO,
            value: recipe.music_volume,
            ease: Ease::LINEAR,
        };
        if let Err(said) = session.apply(&key) {
            log::warn!("automate: the music's volume was not set: {said}");
        }
    }
    if let Some(length) = length.filter(|length| length.get() > span.get()) {
        let trim = Command::TrimClip {
            item,
            edge: Edge::Tail,
            delta: -TickDur::new(length.get() - span.get()),
            ripple: false,
        };
        if let Err(said) = session.apply(&trim) {
            log::warn!("automate: the music was not trimmed to the clip: {said}");
        }
    }
}

/// The recipe's effects, as layer clips over the whole span: one
/// package at its own defaults, the way the app's own effects shelf
/// places one. A package this build's catalogue does not hold is
/// skipped with its reason in the log - kept in the recipe for the
/// build that holds it, never a fault to the person.
fn place_effects(session: &mut Session, recipe: &Recipe, span: TickLen) {
    for package in &recipe.effects {
        if !catalogue_holds(package) {
            log::warn!(
                "automate: the effect {package} is not in this build's catalogue; it was not placed"
            );
            continue;
        }
        let command = Command::AddLayerClip {
            start: Tick::ZERO,
            len: Some(span),
            package: package.clone(),
            name: package.clone(),
            sound: false,
            lane: None,
        };
        if let Err(said) = session.apply(&command) {
            log::warn!("automate: the effect {package} was not placed: {said}");
        }
    }
}

/// Whether the built-in catalogue holds a package id: asked of the
/// catalogue itself rather than of a list kept here, so the recipe and
/// the shelves can never disagree about what exists.
fn catalogue_holds(package: &str) -> bool {
    use concat_effects::manifest::Kind;
    [Kind::Effect, Kind::Filter].into_iter().any(|kind| {
        concat_effects::Catalogue::builtin()
            .of_kind(kind)
            .any(|held| held.id() == package)
    })
}

/// The one press: a clip of the channel's pool picked at random from
/// the ones not yet made, fetched into the channel's library, made into
/// a project under the channel's own recipe, and written as a video
/// beside it. See the module docs for the whole shape of it; see
/// [`crate::sources`] for the pick and the no-repeat record it stands
/// on.
///
/// The project is remembered in the app's recents as any opened one
/// is, so it is on the launch screen the moment it is made. The clip
/// is written down as made the moment its project exists: a video
/// whose writing fails has already spent its clip, by the owner's own
/// rule - the project is on the disk and the person has it, and no
/// second press would be a second video of a clip the channel has
/// already published. `progress` is called on the way (see [`Step`]),
/// and setting `cancel` stops it wherever it is, with
/// [`Fault::Cancelled`] and nothing said.
pub fn generate(
    dirs: &AppDirs,
    channel: &crate::channel::Channel,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(Step),
) -> Result<Made, Fault> {
    let source = match crate::sources::pick(dirs, channel).map_err(Fault::Pool)? {
        crate::sources::Pick::One(source) => source,
        crate::sources::Pick::Empty => return Err(Fault::NoSources),
        crate::sources::Pick::Exhausted { made } => {
            return Err(Fault::Exhausted { made });
        }
    };
    let clip = crate::sources::fetch(dirs, channel, &source, cancel, &mut |received, total| {
        progress(Step::Fetching { received, total });
    })
    .map_err(|halt| match halt {
        Halt::Cancelled => Fault::Cancelled,
        Halt::Failed(why) => Fault::Fetch(why),
    })?;
    progress(Step::Making);
    // The fetch may have learned the file's real name from its server
    // (Google Drive names its file in the download itself, not the
    // share link) and updated the pool: title the project and its
    // publish words after the clip, not "Drive a1b2c3".
    let id = source.id.clone();
    let source = crate::sources::list(dirs, channel)
        .ok()
        .and_then(|pool| pool.into_iter().find(|held| held.id == id))
        .unwrap_or(source);
    let folder = crate::channel::segments(dirs, channel);
    let location = folder.to_string_lossy().into_owned();
    let name = free_name(Path::new(&location), &source.name);
    let project =
        produce(dirs, &Scope::Channel(channel), &clip, &location, &name).map_err(Fault::Make)?;
    // The project exists: the clip is spent, whatever the writing of
    // the video below does, and the person's made project is on the
    // launch screen as any project is.
    if let Err(said) = crate::sources::mark_used(dirs, channel, &source) {
        log::warn!(
            "sources: {} could not be written down as made: {said}; the next press may say it again",
            source.name
        );
    }
    if let Err(said) = projects::remember(&dirs.config, &project) {
        log::warn!("automate: {} could not be remembered: {said}", project.name);
    }
    // The publish package: one of each of the channel's variants,
    // drawn here and kept beside the video, in the project's own
    // folder, the moment the project exists - the video and its words
    // travel together from the moment both exist. The draw is written
    // down the same moment, on the clip's own rule: a press that
    // fails before the project has not spent a variant either. A
    // variants file that would not read draws the default - the clip's
    // own name, nothing else - with its reason in the log: the video
    // is made regardless, and the person's words are not worth more
    // than their video.
    let package = match publish::read(dirs, channel) {
        Ok(held) => {
            let last = match publish::read_drawn(dirs, channel) {
                Ok(last) => last,
                Err(said) => {
                    log::warn!("publish: {said}; the draw starts over");
                    publish::Drawn::default()
                }
            };
            let (package, drawn) = publish::pick(dirs, channel, &held, last, &source.name);
            if let Err(said) = publish::write_drawn(dirs, channel, &drawn) {
                log::warn!(
                    "publish: the draw could not be written down: {said}; the next pick may draw the same entry"
                );
            }
            package
        }
        Err(said) => {
            log::warn!("publish: {said}; the video goes out on the clip's own name");
            publish::Package {
                title: source.name.clone(),
                ..publish::Package::default()
            }
        }
    };
    if let Err(said) = publish::save_package(Path::new(&project.path), &package) {
        log::warn!("publish: the package could not be kept beside the video: {said}");
    }
    let video = export_made(dirs, &project, cancel, &mut |frame, total| {
        progress(Step::Exporting { frame, total });
    })
    .map_err(|halt| match halt {
        Halt::Cancelled => Fault::Cancelled,
        Halt::Failed(why) => Fault::Export {
            project: project.clone(),
            why,
        },
    })?;
    log::info!(
        "automate: the video of {} written at {}",
        source.name,
        video.display()
    );
    Ok(Made {
        source,
        project,
        video,
        package,
    })
}

/// The video of a made project, written beside its folder: the export
/// the app itself runs, at the project's own frame and native rate,
/// encoded at a high-quality master setting chosen for the source
/// (H.264 CRF 14 at medium for ordinary SDR, ten-bit HEVC or AV1 where
/// the source is ten-bit or HDR and the machine writes it), and
/// checked by `export::verify_output` before anyone publishes it.
///
/// The export goes to a process of its own when one can serve it, the
/// way the window's own exports do (see `export_apart`): a driver or
/// encoder that dies there costs the export its one try, drawn again
/// on the CPU, and never the app. Where no worker can be started - a
/// sandbox that forbids it, or `CONCAT_EXPORT_IN_PROCESS`, set for a
/// debugger - it runs here in this process, titles painted and edit
/// flattened the way the window's fallback does.
fn export_made(
    dirs: &AppDirs,
    project: &projects::ProjectInfo,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(i64, i64),
) -> Result<PathBuf, Halt> {
    let session = Session::open_info(project).map_err(Halt::Failed)?;
    let document = session.document();
    let project_dir = PathBuf::from(session.path());
    // The project's own frame and rate - the recipe's shape and the
    // clip's own rate, which `produce` put there.
    let showing = session.showing();
    let (width, height, num, den) = showing
        .and_then(|sequence| document.sequences.get(sequence))
        .map(|sequence| {
            (
                sequence.frame.width.get(),
                sequence.frame.height.get(),
                i64::from(sequence.frame.rate.num()),
                i64::from(sequence.frame.rate.den()),
            )
        })
        .unwrap_or((
            FALLBACK_FRAME.0,
            FALLBACK_FRAME.1,
            i64::from(RATE.0),
            i64::from(RATE.1),
        ));
    // The video beside the project's own folder, named as the project
    // is, so the folder and the file that came of it read as a pair.
    let folder = Path::new(&project.path);
    let name = folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "video".to_owned());
    let video = folder
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(format!("{name}.mp4"));
    let is_hdr = showing
        .and_then(|sequence| document.sequences.get(sequence))
        .is_some_and(|sequence| {
            matches!(
                sequence.frame.color,
                concat_doc::model::ColorSpace::Hlg | concat_doc::model::ColorSpace::Pq
            )
        });
    let bit_depth = export::timeline_source_bit_depth(&document, showing);
    let profile = crate::quality::automatic(
        is_hdr,
        bit_depth,
        VideoCodec::Hevc.ten_bit_encodable(),
        VideoCodec::Av1.ten_bit_encodable(),
    );
    let codec = export::video_codec(profile.codec);
    let spec = ExportSpec {
        output: video.to_string_lossy().into_owned(),
        crf: profile.crf,
        preset: profile.preset.to_owned(),
        codec,
        ten_bit: profile.ten_bit,
        rate_mode: RateMode::Vbr,
        bitrate_kbps: 0,
        color_range: ColorRange::Limited,
        hdr: profile.hdr && export::hdr_supported(codec),
    };
    // The worker first, as the window's own exports are: the same
    // order, its packages, its encoders, and a death in it costing
    // one try rather than the process. Where none starts, the export
    // runs here as the window's fallback does.
    if std::env::var_os("CONCAT_EXPORT_IN_PROCESS").is_none()
        && let Ok(program) = std::env::current_exe()
    {
        let order = crate::export_apart::Order::new(
            &document,
            project_dir.clone(),
            &spec,
            width,
            height,
            num,
            den,
        );
        // The reader pool's idle decoders let go first: the worker's
        // own need the sessions the chip has few of.
        crate::scheduler()
            .pool()
            .close_idle(std::time::Duration::ZERO);
        let running = crate::export_apart::run(
            &program,
            &order,
            cancel,
            &mut |step: crate::export::Progress| progress(step.frame, step.total),
        );
        if let Some(result) = running {
            return result
                .and_then(|_| verified_made(&video, width, height, num, den, spec.ten_bit));
        }
    }
    // Here in this process: the titles painted at the export's own
    // frame, the edit flattened, and the render on a device of its
    // own (the export's `run`, which opens what it can).
    let titles = crate::titles::Titles::new(dirs);
    let Some(titles) = titles.clips_unless(&document, width, height, cancel) else {
        return Err(Halt::Cancelled);
    };
    let titles = titles.into_iter().map(|title| title.clip).collect();
    let request = export::request_for(&document, &project_dir, &spec, titles);
    let written = export::run(&request, cancel, &mut |step: crate::export::Progress| {
        progress(step.frame, step.total)
    });
    written.and_then(|_| verified_made(&video, width, height, num, den, spec.ten_bit))
}

/// Checks the file an export left at `video` really is the size, rate
/// and depth asked for and decodes before it is handed to a publisher.
fn verified_made(
    video: &Path,
    width: u32,
    height: u32,
    num: i64,
    den: i64,
    ten_bit: bool,
) -> Result<PathBuf, Halt> {
    export::verify_output(&video.to_string_lossy(), width, height, num, den, ten_bit).map_err(
        |message| {
            log::error!("automate: {message}");
            Halt::Failed(message)
        },
    )?;
    Ok(video.to_path_buf())
}

/// The name a made project takes in the channel's segments folder: the
/// clip's own name, and past the projects already there - `The moment`
/// is `The moment 2` when the first is still on the disk from a press
/// that went no further than the project. The pattern the new-project
/// sheet's own free name is, on the engine's side of it, because here
/// it is the engine that is naming.
fn free_name(folder: &Path, wanted: &str) -> String {
    let stem = projects::folder_name(wanted);
    for attempt in 1..=100u32 {
        let candidate = if attempt == 1 {
            stem.clone()
        } else {
            format!("{stem} {attempt}")
        };
        if !projects::is_project(&folder.join(projects::folder_name(&candidate))) {
            return candidate;
        }
    }
    // A hundred projects of one name: entropy settles it, because a
    // name is not worth more of the person's time than that.
    format!("{stem} {:x}", crate::channel::entropy())
}
