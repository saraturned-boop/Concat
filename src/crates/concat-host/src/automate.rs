// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! The production itself: a clip arrives, and the recipe the person
//! tuned is applied to it, whole, making a finished project of it.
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
//! The caller is the fetcher of the content - the Drive picker for
//! the green-screen kind, the Twitch reader for the Minecraft kind,
//! whichever arrives - and all it owns is two things: the clip's
//! path, and where the made project goes. It hands those over and the
//! segment exists: a project saved on the disk, ready for the app's
//! own export the way any project is exported. The engine's part of
//! the automation ends at the saved project; rendering is a job the
//! app already runs, and this does not build a second one.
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

use std::path::Path;

use concat_doc::commands::{Command, Edge, Framing, KeyProperty};
use concat_doc::model::{Background, Color, Ease, ItemId, MediaId, SequenceId, Title};
use concat_doc::{Tick, TickDur, TickLen};

use crate::database::ContentType;
use crate::dirs::AppDirs;
use crate::media;
use crate::projects;
use crate::recipe::{AssetKind, Recipe};
use crate::session::Session;

/// The rate every produced segment runs at: 30 a second, the rate the
/// Shorts platforms themselves run at and the rate a default project
/// of this app opens on. The recipe does not carry a rate because a
/// kind does not have one - a clip does, and the clip's own rate is
/// what it is re-timed off in the document the way any clip is.
const RATE: (i64, i64) = (30, 1);

/// Produces one segment: the project it makes of `clip` under the
/// recipe of the `content` kind, made in `location` under `name` and
/// saved, with its path answered back for the caller to export or to
/// open.
///
/// The project is made at the recipe's own shape and rate and black
/// behind - the shape the recipe carries, because a kind's shape is
/// the recipe's one fact that is not a choice. The clip is placed at
/// the start of the timeline on the lane the app's own placing picks,
/// and the background is either a still from the bin behind everything
/// or a clip of its own on the lowest lane, so a moving background is
/// behind the moving subject and not behind the still the command
/// would need. The words go over everything, each the whole length of
/// the segment; the music goes under at its volume, trimmed to the
/// segment's end so a long track does not make the video longer; the
/// effects go on as layer clips over the whole span.
pub fn produce(
    dirs: &AppDirs,
    content: ContentType,
    clip: &Path,
    location: &str,
    name: &str,
) -> Result<projects::ProjectInfo, String> {
    let recipe = Recipe::load(dirs, content.as_str())?;
    let info = projects::create(
        location,
        name,
        recipe.width,
        recipe.height,
        RATE.0,
        RATE.1,
        [0, 0, 0, 255],
    )?;
    let mut session = Session::open_info(&info)?;
    produce_within(&mut session, dirs, content, &recipe, clip);
    session.save(None)?;
    log::info!(
        "automate: a segment of {} made as the project {} at {}",
        content.as_str(),
        info.name,
        info.path
    );
    Ok(info)
}

/// Applies the recipe to `clip` inside a session that is already open:
/// the whole of [`produce`] after the project is made and before it is
/// saved. Its own function because the fetchers that arrive will use
/// it too - a clip added to a project the person already has is the
/// same application of the same recipe - and because the test drives
/// it on a session it made itself, on the pattern the export tests
/// drive the session directly.
///
/// Every fault here is said in the log rather than answered as an
/// error: a segment is made of what is there. The clip itself failing
/// to probe is the one fault the caller is told of, because it is the
/// one that says nothing was made at all; everything after it is
/// placement, and a placement that cannot be made is skipped with its
/// reason, the project whole around what could be.
fn produce_within(
    session: &mut Session,
    dirs: &AppDirs,
    content: ContentType,
    recipe: &Recipe,
    clip: &Path,
) {
    let Ok(summary) = media::probe(&clip.to_string_lossy()) else {
        log::warn!(
            "automate: {} did not probe; the segment was not made of it",
            clip.display()
        );
        return;
    };
    let media = summary.to_new_media();
    let length = media.length;
    let span = length.unwrap_or(TickLen::ONE);
    // A moving background goes on the timeline *first* - the stack
    // draws the higher lane over the lower, and the first-placed clip
    // holds the lowest lane - so the subject lands above it whatever
    // either's length. A still behind everything is the sequence's
    // own background and cares nothing for order.
    let background = place_background(session, dirs, content, recipe, session.showing());
    let Some(clip_item) = add_clip(session, media) else {
        return;
    };
    place_clip(session, clip_item, recipe);
    if let Some(background) = background {
        trim_background(session, background, span);
    }
    place_texts(session, recipe, span);
    place_music(session, dirs, content, recipe, span);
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
    content: ContentType,
    recipe: &Recipe,
    sequence: Option<SequenceId>,
) -> Option<PlacedBackground> {
    let background = recipe.background.as_ref()?;
    let path = Recipe::asset_path(dirs, content.as_str(), background);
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
    content: ContentType,
    recipe: &Recipe,
    span: TickLen,
) {
    let Some(music) = recipe.music.as_ref() else {
        return;
    };
    let path = Recipe::asset_path(dirs, content.as_str(), music);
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
