// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

//! How an automatic or unattended export picks its encoder, colour depth
//! and quality so that cutting, trimming and joining a clip never soften
//! it, crush its motion or wash out its colour.
//!
//! Three rules stand behind every choice here:
//!
//! - **Constant rate factor near the master, never a mid-range default.**
//!   CRF 20 already throws away fine grain and fast motion; automatic
//!   production writes at [`AUTO_CRF`] (14) with the `medium` preset,
//!   which keeps fine texture while staying a normal upload size.
//! - **The source's frame rate and depth are facts, not settings to
//!   overwrite.** This module never names a frame rate - callers pass
//!   the timeline's own rate straight through - and a ten-bit source
//!   stays ten bits wherever the machine can encode ten bits.
//! - **HDR is only written where ten bits can actually be encoded.**
//!   H.264 High10 is refused on purpose (players and platforms mishandle
//!   it); HDR goes to ten-bit HEVC or AV1, and where neither can be
//!   encoded (a phone's eight-bit MediaCodec encoders) the export
//!   tone-maps cleanly to SDR instead of failing.

/// The rate factor an automatic video is written at: near-master
/// quality, keeping texture and grain that CRF 20 smooths away.
pub const AUTO_CRF: u8 = 14;

/// The rate factor an interactive export defaults to when its caller
/// gives no number of its own: visibly clean without master-sized files.
pub const INTERACTIVE_CRF: u8 = 16;

/// The software encoder speed preset for automatic exports: `medium`
/// squeezes more quality into the same bitrate than `veryfast`.
pub const QUALITY_PRESET: &str = "medium";

/// A codec an automatic export writes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codec {
    /// H.264: plays everywhere, written at eight bits.
    H264,
    /// HEVC (H.265): ten-bit HDR and ten-bit SDR masters.
    Hevc,
    /// AV1: ten-bit when HEVC's ten-bit encoders are not available.
    Av1,
}

impl Codec {
    /// The name the engine's codec parser and the API accept.
    pub const fn name(self) -> &'static str {
        match self {
            Self::H264 => "h264",
            Self::Hevc => "hevc",
            Self::Av1 => "av1",
        }
    }
}

/// One export's quality and colour settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Profile {
    /// What to encode to.
    pub codec: Codec,
    /// Constant rate factor (ignored by encoders steered by bitrate alone,
    /// which translate it into a proportional target bitrate).
    pub crf: u8,
    /// Encoder speed/size preset name.
    pub preset: &'static str,
    /// Ten bits a channel rather than eight.
    pub ten_bit: bool,
    /// Written as HDR (HLG or PQ) rather than tone-mapped to SDR. Only ever
    /// true together with `ten_bit` and never for H.264.
    pub hdr: bool,
}

impl Profile {
    fn sdr_h264() -> Self {
        Self {
            codec: Codec::H264,
            crf: AUTO_CRF,
            preset: QUALITY_PRESET,
            ten_bit: false,
            hdr: false,
        }
    }

    fn ten_bit(codec: Codec, hdr: bool) -> Self {
        Self {
            codec,
            crf: AUTO_CRF,
            preset: QUALITY_PRESET,
            ten_bit: true,
            hdr,
        }
    }
}

/// The profile for a source, given what the machine can encode at ten
/// bits.
///
/// `is_hdr` says the timeline's picture is HLG or PQ; `source_bit_depth`
/// is the deepest source's bits a sample (8 for ordinary SDR); the two
/// booleans say whether ten-bit HEVC and AV1 encoders really open here.
///
/// HDR is written as HEVC Main10 (widest ten-bit HDR compatibility) or
/// AV1 10-bit, never H.264; when neither can be encoded ten bits the
/// answer is clean SDR H.264 with `hdr: false`, which the export engine
/// renders by tone-mapping. A ten-bit SDR source also keeps its depth in
/// HEVC or AV1 rather than being crushed to eight bits on the way out.
pub fn automatic(
    is_hdr: bool,
    source_bit_depth: u8,
    hevc_ten_available: bool,
    av1_ten_available: bool,
) -> Profile {
    if is_hdr {
        if hevc_ten_available {
            return Profile::ten_bit(Codec::Hevc, true);
        }
        if av1_ten_available {
            return Profile::ten_bit(Codec::Av1, true);
        }
        return Profile::sdr_h264();
    }
    if source_bit_depth >= 10 {
        if hevc_ten_available {
            return Profile::ten_bit(Codec::Hevc, false);
        }
        if av1_ten_available {
            return Profile::ten_bit(Codec::Av1, false);
        }
    }
    Profile::sdr_h264()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hdr_goes_to_ten_bit_hevc_then_av1_and_never_h264_ten() {
        let p = automatic(true, 10, true, true);
        assert_eq!(p.codec, Codec::Hevc);
        assert!(p.ten_bit && p.hdr);

        let p = automatic(true, 10, false, true);
        assert_eq!(p.codec, Codec::Av1);
        assert!(p.ten_bit && p.hdr);

        let p = automatic(true, 10, false, false);
        assert_eq!(p.codec, Codec::H264);
        assert!(!p.ten_bit && !p.hdr, "clean SDR fallback on an 8-bit chip");
        assert_eq!(p.crf, AUTO_CRF);
    }

    #[test]
    fn ten_bit_sdr_keeps_depth_and_eight_bit_sdr_stays_h264() {
        let p = automatic(false, 10, true, false);
        assert_eq!(p.codec, Codec::Hevc);
        assert!(p.ten_bit && !p.hdr);

        let p = automatic(false, 12, false, true);
        assert_eq!(p.codec, Codec::Av1);
        assert!(p.ten_bit && !p.hdr);

        let p = automatic(false, 8, true, true);
        assert_eq!(p.codec, Codec::H264);
        assert!(!p.ten_bit && !p.hdr);
        assert_eq!(p.preset, "medium");
        assert_eq!(AUTO_CRF, 14);
        assert_eq!(INTERACTIVE_CRF, 16);
        assert_eq!(Codec::Hevc.name(), "hevc");
    }
}
