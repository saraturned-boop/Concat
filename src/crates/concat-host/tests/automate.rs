// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! Producing a segment end to end, the way the fetcher that arrives
//! will call it: sources made here rather than fetched - a clip, a
//! still for the background, a tone for the music - a recipe written
//! into the config the app runs on, and `automate::produce` making the
//! project of them. The made project is read back from the disk the
//! way a launch reads it, and every part of the recipe is looked for
//! on the document: the frame in the recipe's shape, the clip placed
//! and fitted, the still behind everything, the words over, the
//! music under and trimmed to the clip's end, the effects on as layer
//! clips at the recipe's span.
//!
//! Every check is a panic on purpose, on the pattern the export
//! tests set: a fault here is a fault a person would have had with a
//! fetched clip in their project, and the test is the cheaper of the
//! two by a wide margin.

use std::path::{Path, PathBuf};

use concat_core::frame::Frame;
use concat_core::time::FrameRate;
use concat_doc::model::{Background, Content};
use concat_host::automate;
use concat_host::database::ContentType;
use concat_host::dirs::AppDirs;
use concat_host::recipe::{AssetKind, CHROMA_KEY, Overlay, Recipe};
use concat_host::session::Session;
use concat_media::{EncodeOptions, Encoder, FrameSink, RateMode, VideoCodec};

/// The picture every source is: small, so a render is never needed,
/// and even on both sides for the encoder's chroma.
const WIDTH: u32 = 160;
const HEIGHT: u32 = 90;
/// The tone's sample rate, as the hand-written wav carries it.
const HZ: u32 = 48_000;

/// A scratch folder, unique per test: the pattern the host crate's own
/// tests follow.
fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir()
        .join("concat-host-automate-tests")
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

/// Two seconds of a solid green picture at 30 a second, the shape a
/// fetched green-screen clip is: silent, and green so the keying has
/// something to key on.
fn green_screen_clip(path: &Path) {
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
    let mut encoder = Encoder::create(path, WIDTH, HEIGHT, FrameRate::THIRTY, &options)
        .expect("the linked FFmpeg encodes");
    let mut frame = Frame::black(WIDTH, HEIGHT);
    frame.fill([40, 220, 60, 255]);
    for _ in 0..60 {
        encoder.write_frame(&frame).expect("writes a frame");
    }
    encoder.finish().expect("finishes the picture");
}

/// A still: one solid colour no frame is.
fn still(path: &Path) {
    let mut frame = Frame::black(WIDTH, HEIGHT);
    frame.fill([20, 30, 50, 255]);
    let bytes = concat_media::jpeg(&frame, 2).expect("encodes the still");
    std::fs::write(path, bytes).expect("writes the still");
}

/// Six seconds of a 1 kHz tone as a stereo WAV - longer than the clip
/// on purpose, so the trim that keeps the segment to the clip's own
/// length is the thing under test. The writing is the raw header and
/// samples, the way the export tests' clock is.
fn tone_wav(path: &Path, seconds: u32) {
    let count = seconds * HZ;
    let mut data = Vec::with_capacity(count as usize * 4);
    for index in 0..count {
        let t = f64::from(index) / f64::from(HZ);
        let value = (0.5 * (2.0 * std::f64::consts::PI * 1000.0 * t).sin() * 32767.0) as i16;
        data.extend_from_slice(&value.to_le_bytes());
        data.extend_from_slice(&value.to_le_bytes());
    }
    let mut bytes = Vec::with_capacity(44 + data.len());
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&HZ.to_le_bytes());
    bytes.extend_from_slice(&(HZ * 4).to_le_bytes());
    bytes.extend_from_slice(&4u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&data);
    std::fs::write(path, bytes).expect("writes the wav");
}

/// The whole flow: a recipe written into the config, `produce` called
/// as a fetcher calls it, and the project read back from the disk with
/// every part of the recipe on it.
#[test]
fn a_segment_is_made_of_a_clip_under_a_recipe() {
    let root = scratch("whole-flow");
    let dirs = dirs_at(&root);

    let clip = root.join("fetched.mp4");
    green_screen_clip(&clip);
    let background = root.join("chosen.png");
    still(&background);
    let music = root.join("chosen.wav");
    tone_wav(&music, 6);

    let kept_background = Recipe::keep(
        &dirs,
        "green-screen",
        "background",
        &background,
        AssetKind::Image,
    )
    .unwrap();
    let kept_music =
        Recipe::keep(&dirs, "green-screen", "music", &music, AssetKind::Audio).unwrap();

    let recipe = Recipe {
        fill: false,
        background: Some(kept_background),
        music: Some(kept_music),
        music_volume: 0.25,
        clip_volume: 0.8,
        texts: vec![Overlay {
            content: "The words".to_owned(),
            offset_y: -0.5,
            font_size: 0.1,
            color: [255, 255, 255, 255],
        }],
        effects: vec![CHROMA_KEY.to_owned(), "concat.film".to_owned()],
        ..Recipe::default_for(ContentType::GreenScreen)
    };
    recipe.save(&dirs, "green-screen").unwrap();

    let location = root.join("projects");
    let info = automate::produce(
        &dirs,
        ContentType::GreenScreen,
        &clip,
        location.to_string_lossy().as_ref(),
        "The segment",
    )
    .unwrap();

    // Read back the way a launch does: a whole session, off the disk.
    let session = Session::open_info(&info).unwrap();
    let document = session.document();
    let sequence_id = session.showing().expect("a sequence is showing");
    let sequence = document.sequences.get(sequence_id).unwrap();

    // The frame is the recipe's: the Shorts shape, 1080 × 1920.
    assert_eq!(sequence.frame.width.get(), 1080);
    assert_eq!(sequence.frame.height.get(), 1920);

    // The still is behind everything.
    assert!(
        matches!(sequence.background, Background::Image(_)),
        "the background is the recipe's still"
    );

    // The bin holds the three files: the clip, the background, the
    // music.
    let bin_paths: Vec<&str> = document
        .media
        .iter()
        .map(|(_, held)| held.path.as_str())
        .collect();
    assert_eq!(
        bin_paths.len(),
        3,
        "the bin holds the clip, the background and the music"
    );

    // The items: the clip of the fetched video, the clip of the music,
    // the one title, and the two effects as layer clips.
    let items: Vec<&concat_doc::model::Item> = document
        .items
        .iter()
        .map(|(_, item)| item.as_ref())
        .collect();
    let media_clips: Vec<&concat_doc::model::Item> = items
        .iter()
        .copied()
        .filter(|item| matches!(item.content, Content::Media(_)))
        .collect();
    assert_eq!(
        media_clips.len(),
        2,
        "the clip and the music, and nothing else is a file"
    );
    let titles: Vec<&concat_doc::model::Item> = items
        .iter()
        .copied()
        .filter(|item| matches!(item.content, Content::Title(_)))
        .collect();
    assert_eq!(titles.len(), 1, "one text overlay was written");
    let layers: Vec<&concat_doc::model::Item> = items
        .iter()
        .copied()
        .filter(|item| matches!(item.content, Content::Layer))
        .collect();
    assert_eq!(
        layers.len(),
        2,
        "the chroma key and the film, as layer clips"
    );

    // The words are on the title as the recipe wrote them.
    if let Some(Content::Title(title)) = titles.first().map(|item| &item.content) {
        assert_eq!(title.content, "The words");
        assert_eq!(title.font_size, 0.1);
        assert_eq!(title.color.r, 255);
    }

    // The music is under the clip and trimmed to it: the tone is six
    // seconds, the clip is two, and the music's clip ends where the
    // clip does - the trim the recipe's automation owes the segment.
    let ends: Vec<i64> = media_clips
        .iter()
        .filter_map(|item| item.end().map(|tick| tick.get()))
        .collect();
    assert_eq!(ends.len(), 2);
    assert_eq!(
        ends.iter().min().copied(),
        ends.iter().max().copied(),
        "the music ends with the clip: {ends:?}"
    );

    // The title runs the whole length of the segment: two seconds.
    let title_end = titles
        .first()
        .and_then(|item| item.end())
        .map(|tick| tick.get())
        .expect("the title has an end");
    assert_eq!(title_end, ends[0], "the words run the whole segment");

    let _ = std::fs::remove_dir_all(&root);
}

/// The bare default: a recipe never written, a clip fetched for a kind
/// with nothing tuned, and the segment still made - the recipe's own
/// defaults are what the automation falls on, and the chroma key is on
/// the green-screen kind's segment even when the person never said a
/// word.
#[test]
fn a_segment_without_a_recipe_runs_the_defaults() {
    let root = scratch("defaults");
    let dirs = dirs_at(&root);

    let clip = root.join("fetched.mp4");
    green_screen_clip(&clip);

    let location = root.join("projects");
    let info = automate::produce(
        &dirs,
        ContentType::GreenScreen,
        &clip,
        location.to_string_lossy().as_ref(),
        "Default segment",
    )
    .unwrap();

    let session = Session::open_info(&info).unwrap();
    let document = session.document();
    let items: Vec<&concat_doc::model::Item> = document
        .items
        .iter()
        .map(|(_, item)| item.as_ref())
        .collect();
    let layers = items
        .iter()
        .filter(|item| matches!(item.content, Content::Layer))
        .count();
    assert_eq!(layers, 1, "the green-screen default keys the green out");
    let titles = items
        .iter()
        .filter(|item| matches!(item.content, Content::Title(_)))
        .count();
    assert_eq!(titles, 0, "no words were asked for");
    let _ = std::fs::remove_dir_all(&root);
}

/// A recipe whose assets went missing - a database moved and its files
/// lost on the way - makes the segment whole without them, the way a
/// project whose media is offline opens: the recipe's words and
/// effects still land, the background and the music do not, and
/// nothing is an error to the person.
#[test]
fn a_missing_asset_is_skipped_not_fatal() {
    let root = scratch("missing-assets");
    let dirs = dirs_at(&root);

    let clip = root.join("fetched.mp4");
    green_screen_clip(&clip);

    let recipe = Recipe {
        background: Some(concat_host::recipe::Asset {
            name: "background.png".to_owned(),
            kind: AssetKind::Image,
        }),
        music: Some(concat_host::recipe::Asset {
            name: "music.wav".to_owned(),
            kind: AssetKind::Audio,
        }),
        texts: vec![Overlay {
            content: "Still here".to_owned(),
            ..Overlay::default()
        }],
        ..Recipe::default_for(ContentType::Minecraft)
    };
    recipe.save(&dirs, "minecraft").unwrap();

    let location = root.join("projects");
    let info = automate::produce(
        &dirs,
        ContentType::Minecraft,
        &clip,
        location.to_string_lossy().as_ref(),
        "Without assets",
    )
    .unwrap();

    let session = Session::open_info(&info).unwrap();
    let document = session.document();
    let items: Vec<&concat_doc::model::Item> = document
        .items
        .iter()
        .map(|(_, item)| item.as_ref())
        .collect();
    let titles = items
        .iter()
        .filter(|item| matches!(item.content, Content::Title(_)))
        .count();
    assert_eq!(titles, 1, "the words landed");
    let sequence_id = session.showing().expect("a sequence is showing");
    let sequence = document.sequences.get(sequence_id).unwrap();
    assert!(
        matches!(sequence.background, Background::None),
        "the background is the default frame, not a missing still"
    );
    let _ = std::fs::remove_dir_all(&root);
}
