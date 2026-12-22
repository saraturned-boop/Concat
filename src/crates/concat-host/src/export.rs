// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! Rendering the session to a file.
//!
//! The rendering is `concat-export`'s; what is here is the seam the window
//! uses: the session flattens itself, the window adds the destination and
//! the quality, and the one export that can run at a time reports through a
//! callback and stops through a flag.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use concat_core::Halt;
use concat_export::{ExportClip, ExportRequest, Reporter, render_on};
pub use concat_media::{ColorRange, RateMode, VideoCodec};
pub use concat_render::WgpuCompositor;

use crate::jobs::{Job, SingleFlight};
use crate::session::Session;

/// What the window decides about an export: where it goes, how good it is,
/// and any rasterised titles rejoining as image clips.
#[derive(Clone, Debug, Default)]
pub struct ExportSpec {
    /// The file to write.
    pub output: String,
    /// Constant rate factor; lower is better quality and a bigger file.
    pub crf: u8,
    /// The x264 speed/size preset name, e.g. "medium".
    pub preset: String,
    /// What to encode to.
    pub codec: VideoCodec,
    /// Ten bits a channel rather than eight.
    pub ten_bit: bool,
    /// VBR (the CRF carries the quality) or CBR (the bitrate is the
    /// target). VBR by default, so the sheet's Advanced section being off
    /// means the file is what it always was.
    pub rate_mode: concat_media::RateMode,
    /// Target bitrate in kbps, used when `rate_mode` is CBR.
    pub bitrate_kbps: u32,
    /// The levels the file is written in and tagged with. Video range,
    /// 16-235, unless the sheet's Advanced section says full.
    /// https://github.com/jub0t/Concat/issues/103
    pub color_range: ColorRange,
    /// An HDR timeline written as HDR, its own HLG or PQ, rather than
    /// tone-mapped to SDR. Nothing for an SDR timeline.
    pub hdr: bool,
}

/// One progress report: which frame of how many, in which stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    /// Frames done.
    pub frame: i64,
    /// Frames in total.
    pub total: i64,
    /// What the exporter is doing: "rendering", "mixing audio", "muxing";
    /// "rendering in software" ([`concat_export::RENDERING_IN_SOFTWARE`])
    /// when the hardware encoder stopped part way and the video is being
    /// rendered again from its first frame on the CPU, the frame count
    /// back at nothing.
    pub stage: &'static str,
}

/// The session flattened into a request the engine can render.
pub fn request(session: &Session, spec: &ExportSpec, titles: Vec<ExportClip>) -> ExportRequest {
    request_for(
        &session.document(),
        std::path::Path::new(session.path()),
        spec,
        titles,
    )
}

/// [`request`] from a copy of the edit and its folder rather than the
/// session, for a thread of the export's own: the window hands over a
/// snapshot and goes on answering while the flattening is done. The
/// frame and rate of the sequence showing; an empty request when the
/// document shows none.
pub fn request_for(
    project: &concat_doc::Document<concat_doc::model::Model>,
    project_dir: &std::path::Path,
    spec: &ExportSpec,
    titles: Vec<ExportClip>,
) -> ExportRequest {
    let showing = project.view.showing;
    let frame = showing
        .and_then(|sequence| project.sequences.get(sequence))
        .map_or_else(concat_doc::model::Frame::hd, |sequence| {
            sequence.frame.clone()
        });
    let mut clips = match showing {
        Some(sequence) => concat_export::flatten::clips(project, sequence, Some(project_dir)),
        None => Vec::new(),
    };
    clips.extend(titles);
    let resume = resume_for(project, &clips);
    let canvas = frame.canvas;
    ExportRequest {
        output: spec.output.clone(),
        width: frame.width.get(),
        height: frame.height.get(),
        rate_num: i64::from(frame.rate.num()),
        rate_den: i64::from(frame.rate.den()),
        crf: spec.crf,
        preset: spec.preset.clone(),
        codec: spec.codec,
        ten_bit: spec.ten_bit,
        rate_mode: spec.rate_mode,
        bitrate_kbps: spec.bitrate_kbps,
        color_range: spec.color_range,
        color_space: concat_export::ColorSpace::of(&frame.color),
        hdr: spec.hdr,
        canvas: [canvas.r, canvas.g, canvas.b, canvas.a],
        clips,
        effect_time_offset: 0.0,
        resume,
    }
}

/// What the edit is, so an export of it that stops is taken up where it
/// stopped (see `concat_export::parts`): the project as it would be saved,
/// and every file its clips read by size and time of change, so a file
/// replaced under the same name is not taken for the one already drawn.
/// None when the project will not write, and the export starts over.
fn resume_for(
    project: &concat_doc::Document<concat_doc::model::Model>,
    clips: &[ExportClip],
) -> Option<concat_export::parts::Resume> {
    let mut text = concat_doc::file::write(project);
    let mut paths: Vec<&str> = clips.iter().map(|clip| clip.path.as_str()).collect();
    paths.sort_unstable();
    paths.dedup();
    for path in paths {
        let stamp = std::fs::metadata(path)
            .map(|meta| (meta.len(), meta.modified().ok()))
            .ok();
        text.push_str(&format!("\n{path} {stamp:?}"));
    }
    Some(concat_export::parts::Resume {
        key: concat_export::parts::digest(&text),
        ..Default::default()
    })
}

/// Renders `request` and returns the path written, reporting through
/// `progress` and stopping at the next frame once `cancel` is set, which
/// ends it with [`Halt::Cancelled`]. Blocks for the whole render: run it on
/// its own thread. Draws on a device of its own; [`run_on`] draws on one
/// the caller lends.
pub fn run(
    request: &ExportRequest,
    cancel: &AtomicBool,
    progress: impl FnMut(Progress),
) -> Result<String, Halt> {
    run_on(request, None, cancel, progress)
}

/// [`run`] drawing on `compositor` where the caller has one to lend: the
/// window's, a sibling of its monitor's (see `Monitor::sibling`), so the
/// export draws on the device that has drawn the monitor all along rather
/// than opening a second one through the drivers, which on Windows laptops
/// with NVIDIA chips took the app down at the first frame (issue #202).
/// `None` draws as [`run`] does.
pub fn run_on(
    request: &ExportRequest,
    compositor: Option<WgpuCompositor>,
    cancel: &AtomicBool,
    mut progress: impl FnMut(Progress),
) -> Result<String, Halt> {
    // What a death part way through needs to be read: what was asked for,
    // which stage it was in, and how far that stage had got. The stages
    // and every quarter of one are a handful of lines an export.
    let fps = request.rate_num as f64 / request.rate_den.max(1) as f64;
    log::info!(
        "export: {}x{} {fps:.3} fps · {}{} · {} kbps · {} clips",
        request.width,
        request.height,
        request.codec.name(),
        if request.ten_bit { " 10-bit" } else { "" },
        request.bitrate_kbps,
        request.clips.len(),
    );
    let mut stage_now = "";
    let mut quarter = 0;
    let mut reached = (0, 0);
    let mut report = |frame: i64, total: i64, stage: &'static str| {
        if stage != stage_now {
            log::info!("export: {stage} · {total} frames");
            stage_now = stage;
            quarter = 0;
        }
        let now = if total > 0 { frame * 4 / total } else { 0 };
        if (1..4).contains(&now) && now > quarter {
            log::info!("export: {stage} · frame {frame} of {total}");
            quarter = now;
        }
        reached = (frame, total);
        progress(Progress {
            frame,
            total,
            stage,
        });
    };
    let result = render_on(
        request,
        compositor,
        Reporter {
            progress: &mut report,
            cancel,
        },
    );
    // How it ended, and where its time went, is the engine's own line
    // (`render_on`); this adds only how far a stopped one had got.
    if result.is_err() {
        let (frame, total) = reached;
        log::info!("export: stopped in {stage_now} at frame {frame} of {total}");
    }
    result
}

/// Whether `codec` writes an HDR picture here: a profile that carries
/// HDR (H.264 does not, and the alpha codecs are written SDR) and an
/// encoder that actually opens at ten bits on this machine. False on a
/// phone, whose MediaCodec encoders are fed eight bits only here, and on
/// a computer without a working ten-bit encoder, so an HDR timeline
/// tone-maps cleanly instead of failing at the encoder.
///
/// Probes once per process (see `VideoCodec::ten_bit_encodable`); call
/// it off a window's thread.
pub fn hdr_supported(codec: VideoCodec) -> bool {
    codec != VideoCodec::H264 && !codec.keeps_alpha() && codec.ten_bit_encodable()
}

/// The engine's encoder for a quality policy's codec choice.
pub fn video_codec(kind: crate::quality::Codec) -> VideoCodec {
    match kind {
        crate::quality::Codec::H264 => VideoCodec::H264,
        crate::quality::Codec::Hevc => VideoCodec::Hevc,
        crate::quality::Codec::Av1 => VideoCodec::Av1,
    }
}

/// The deepest bit depth of the video files on `sequence` (the showing
/// one when `None`), or 8 when none can be probed.
///
/// Probes at most four distinct files' headers, never decoding a frame,
/// and stops early at the first ten-bit one, so it is cheap enough to run
/// before choosing an export's colour depth. It exists so an automatic
/// export does not hand ten-bit masters an eight-bit timeline default.
pub fn timeline_source_bit_depth(
    project: &concat_doc::Document<concat_doc::model::Model>,
    sequence: Option<concat_doc::model::SequenceId>,
) -> u8 {
    use concat_doc::model::{Content, MediaKind};

    let Some(sequence) = sequence.or(project.view.showing) else {
        return 8;
    };
    let mut paths: Vec<std::path::PathBuf> = Vec::new();
    'lanes: for (lane, _) in project.lanes.index().of(sequence) {
        for (id, _, _) in project.items.index().on_lane(lane) {
            let Some(item) = project.items.get(id) else {
                continue;
            };
            let Content::Media(cut) = &item.content else {
                continue;
            };
            let Some(media) = project.media.get(cut.media) else {
                continue;
            };
            if media.kind != MediaKind::Video || media.path.is_empty() {
                continue;
            }
            let path = std::path::PathBuf::from(&media.path);
            if !paths.contains(&path) {
                paths.push(path);
                if paths.len() >= 4 {
                    break 'lanes;
                }
            }
        }
    }
    let mut deepest = 8_u8;
    for path in paths {
        if let Ok(info) = concat_media::probe(path)
            && let Some(video) = info.video
        {
            deepest = deepest.max(video.bit_depth);
            if deepest >= 10 {
                break;
            }
        }
    }
    deepest
}

/// Checks that an exported file is a real, complete, playable video of
/// the size, frame rate and depth that was asked for.
///
/// An encoder or muxer that stopped early can leave a file on disk and
/// still report success; handing that file to a publisher uploads a
/// broken clip. This refuses an empty file, a missing or wrong-sized
/// picture, a frame rate other than the one requested, a ten-bit ask that
/// came back eight-bit, or a file whose first frame (or tail, on a longer
/// piece) does not decode.
pub fn verify_output(
    path: &str,
    width: u32,
    height: u32,
    rate_num: i64,
    rate_den: i64,
    ten_bit: bool,
) -> Result<(), String> {
    use concat_media::FrameSource;

    let meta = std::fs::metadata(path)
        .map_err(|error| format!("the exported file is not on disk ({path}): {error}"))?;
    if meta.len() == 0 {
        return Err(format!("the exported file is empty ({path})"));
    }
    let info = concat_media::probe(path)
        .map_err(|error| format!("the exported file does not open ({path}): {error}"))?;
    let video = info
        .video
        .as_ref()
        .ok_or_else(|| format!("the exported file has no video track ({path})"))?;
    if video.width != width || video.height != height {
        return Err(format!(
            "the exported file is {}x{}, not {width}x{height} ({path})",
            video.width, video.height
        ));
    }
    let got = video.frame_rate.fps();
    if i128::from(got.numerator()) * i128::from(rate_den)
        != i128::from(rate_num) * i128::from(got.denominator())
    {
        return Err(format!(
            "the exported file runs at {}/{} fps, not {rate_num}/{rate_den} fps ({path})",
            got.numerator(),
            got.denominator()
        ));
    }
    if ten_bit && video.bit_depth < 10 {
        return Err(format!(
            "the exported file is {}-bit, not ten-bit ({path})",
            video.bit_depth
        ));
    }
    let mut decoder = concat_media::Decoder::open(path, &concat_media::DecodeOptions::default())
        .map_err(|error| format!("the exported file cannot be decoded ({path}): {error}"))?;
    match decoder.next_frame() {
        Ok(Some(_)) => {}
        Ok(None) => return Err(format!("the exported file has no decodable frame ({path})")),
        Err(error) => {
            return Err(format!(
                "the exported file's first frame fails to decode ({path}): {error}"
            ));
        }
    }
    if let Some(duration) = info.duration
        && duration.as_f64() > 6.0
        && let Some(seek) = concat_core::time::Rational::approximate(duration.as_f64() - 2.0)
    {
        let mut tail = concat_media::Decoder::open(
            path,
            &concat_media::DecodeOptions::default().starting_at(seek),
        )
        .map_err(|error| format!("the exported file's tail does not open ({path}): {error}"))?;
        match tail.next_frame() {
            Ok(Some(_)) => {}
            Ok(None) => {
                return Err(format!(
                    "the exported file ends early: nothing decodes near the end ({path})"
                ));
            }
            Err(error) => {
                return Err(format!(
                    "the exported file's tail fails to decode ({path}): {error}"
                ));
            }
        }
    }
    Ok(())
}

/// The slot for the one export that can run at a time - enforced, not
/// documented: a second export while one runs is refused instead of racing
/// the first for its temp files and cancel flag.
#[derive(Clone, Default)]
pub struct Exporter {
    slot: Arc<SingleFlight>,
}

impl Exporter {
    /// An idle exporter.
    pub fn new() -> Self {
        Self::default()
    }

    /// Claims the slot for a new export, whose cancel flag the render polls.
    pub fn begin(&self) -> Result<Job, String> {
        self.slot.begin("export")
    }

    /// Asks the running export to stop at the next frame. Idle is a no-op.
    pub fn cancel(&self) {
        self.slot.cancel();
    }

    /// Whether an export is running.
    pub fn is_busy(&self) -> bool {
        self.slot.is_busy()
    }
}
