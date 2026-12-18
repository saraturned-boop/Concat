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
//! The one press - `automate::generate` - is driven the same way, on
//! a channel of the test's own and a server of the test's own: the
//! clip is served as a link is, picked, fetched, made and written as a
//! video, and the press that would make it a second time says no,
//! because no clip is ever made twice.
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
use concat_host::channel;
use concat_host::database::ContentType;
use concat_host::dirs::AppDirs;
use concat_host::recipe::{AssetKind, CHROMA_KEY, Overlay, Recipe, Scope};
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
    std::fs::write(path, bytes).expect("writes the wav");
}

/// The whole flow: a channel made, its recipe tuned, `produce` called
/// as Generate calls it, and the project read back from the disk with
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

    let made = channel::make(&dirs, ContentType::GreenScreen, "The greens").unwrap();
    let scope = Scope::Channel(&made);

    let kept_background =
        Recipe::keep(&dirs, &scope, "background", &background, AssetKind::Image).unwrap();
    let kept_music = Recipe::keep(&dirs, &scope, "music", &music, AssetKind::Audio).unwrap();

    let recipe = Recipe {
        width: 1080,
        height: 1920,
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
        ..Recipe::default()
    };
    recipe.save(&dirs, &scope).unwrap();

    let location = root.join("projects");
    let info = automate::produce(
        &dirs,
        &scope,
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

    // The frame is the recipe's: the Shorts shape, 1080 × 1920, because
    // the recipe says so - it is a thing the recipe now has to say,
    // the default being the clip's own shape.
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

/// The bare default: a channel never tuned, a clip fetched for it, and
/// the segment still made - of the clip exactly as it is. The frame is
/// the clip's own and its rate its own, nothing is keyed, nothing is
/// written over it, no music runs under it: the owner's own rule, that
/// a clip that arrives is used as it is until the person says
/// otherwise.
#[test]
fn a_segment_without_a_recipe_is_the_clip_as_it_is() {
    let root = scratch("defaults");
    let dirs = dirs_at(&root);

    let clip = root.join("fetched.mp4");
    green_screen_clip(&clip);

    let made = channel::make(&dirs, ContentType::GreenScreen, "The greens").unwrap();
    let location = root.join("projects");
    let info = automate::produce(
        &dirs,
        &Scope::Channel(&made),
        &clip,
        location.to_string_lossy().as_ref(),
        "Default segment",
    )
    .unwrap();

    let session = Session::open_info(&info).unwrap();
    let document = session.document();
    let sequence_id = session.showing().expect("a sequence is showing");
    let sequence = document.sequences.get(sequence_id).unwrap();

    // The clip's own shape, not the Shorts one: the recipe named no
    // frame, and the default is the clip as it is - 160 × 90, as the
    // clip was encoded.
    assert_eq!(sequence.frame.width.get(), WIDTH);
    assert_eq!(sequence.frame.height.get(), HEIGHT);
    // And its own rate: 30 a second, as the clip runs.
    assert_eq!(sequence.frame.rate.num(), 30);
    assert_eq!(sequence.frame.rate.den(), 1);

    let items: Vec<&concat_doc::model::Item> = document
        .items
        .iter()
        .map(|(_, item)| item.as_ref())
        .collect();
    let layers = items
        .iter()
        .filter(|item| matches!(item.content, Content::Layer))
        .count();
    assert_eq!(
        layers, 0,
        "nothing is keyed out: the green stays in, as the clip is"
    );
    let titles = items
        .iter()
        .filter(|item| matches!(item.content, Content::Title(_)))
        .count();
    assert_eq!(titles, 0, "no words were asked for");
    assert!(
        matches!(sequence.background, Background::None),
        "the drawn default is behind, not a still"
    );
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

    let made = channel::make(&dirs, ContentType::Minecraft, "Minecraft clips").unwrap();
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
        ..Recipe::default()
    };
    recipe.save(&dirs, &Scope::Channel(&made)).unwrap();

    let location = root.join("projects");
    let info = automate::produce(
        &dirs,
        &Scope::Channel(&made),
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

/// The one press, end to end: a channel, a clip served by a server of
/// the test's own, and Generate - which picks it, fetches it, makes the
/// project of it under the channel's recipe, writes the video beside
/// it, and writes the clip down as made. The second press says no:
/// one clip in the pool, one video, and never a second of the same
/// clip - the no-repeat rule is the whole of what this proves.
#[test]
fn one_press_makes_the_video_and_never_makes_it_twice() {
    use std::io::{Read, Write};
    use std::sync::atomic::AtomicBool;

    // The export runs in this process: a test binary serves no
    // workers, and the in-process path is the one the window falls on
    // in the same place. Edition 2024 makes the setting unsafe; the
    // same call the app itself makes where it sets CONCAT_GPU.
    unsafe { std::env::set_var("CONCAT_EXPORT_IN_PROCESS", "1") };

    // The clip, encoded once, served as a link would serve it.
    let root = scratch("one-press");
    let clip = root.join("the-clip.mp4");
    green_screen_clip(&clip);
    let served = std::fs::read(&clip).expect("the clip's bytes");
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
    let port = listener.local_addr().expect("an address").port();
    std::thread::spawn(move || {
        // One connection, no more: a second network attempt on this
        // test would fail - the clip is fetched once and kept.
        for stream in listener.incoming().take(1) {
            let mut stream = stream.expect("a connection");
            let mut head = [0u8; 4096];
            let read = stream.read(&mut head).unwrap_or(0);
            let _ = String::from_utf8_lossy(&head[..read]);
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                served.len()
            );
            let _ = stream.write_all(&served);
        }
    });

    let dirs = dirs_at(&root);
    let made_channel = channel::make(&dirs, ContentType::Minecraft, "Minecraft clips").unwrap();
    let url = format!("http://127.0.0.1:{port}/clips/the-clip.mp4");
    concat_host::sources::add(&dirs, &made_channel, "The clip", &url).unwrap();

    let cancel = AtomicBool::new(false);
    let mut steps = Vec::new();
    let made = automate::generate(&dirs, &made_channel, &cancel, &mut |step| {
        steps.push(step);
    })
    .expect("the one press makes the video");

    // The video is on the disk, beside the project that made it, and
    // the project is in the recents as any made one is.
    assert!(made.video.is_file(), "the video is written");
    assert_eq!(
        made.video.file_name().unwrap().to_string_lossy(),
        "The clip.mp4",
        "named as the project is"
    );
    assert_eq!(made.project.name, "The clip", "named as the clip is");
    assert!(
        made.video.parent().is_some_and(|parent| parent.is_dir()),
        "beside the project's folder"
    );
    assert!(
        concat_host::projects::recents(&dirs.config)
            .iter()
            .any(|recent| recent.info.path == made.project.path),
        "the project is remembered"
    );
    // The clip as it is: the segment is the clip's own shape, which it
    // was served as.
    let session = Session::open_info(&made.project).unwrap();
    let document = session.document();
    let sequence = document
        .sequences
        .get(session.showing().expect("a sequence"))
        .unwrap();
    assert_eq!(sequence.frame.width.get(), WIDTH);
    assert_eq!(sequence.frame.height.get(), HEIGHT);
    // The fetch and the writing both said how they went.
    assert!(
        steps
            .iter()
            .any(|step| matches!(step, automate::Step::Fetching { .. })),
        "the fetch says its bytes"
    );
    assert!(matches!(
        steps.last(),
        Some(automate::Step::Exporting { .. })
    ));

    // The clip is written down as made: the second press has nothing
    // left to pick, and says so rather than making the same video
    // again.
    let second = automate::generate(&dirs, &made_channel, &cancel, &mut |_| {});
    match second {
        Err(automate::Fault::Exhausted { made: 1 }) => {}
        other => panic!("one clip, one video: {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&root);
}
