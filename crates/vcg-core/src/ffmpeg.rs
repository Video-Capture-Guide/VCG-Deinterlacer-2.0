//! FFmpeg output arguments, frame rate and frame sizing.
//!
//! Ported from `get_ffmpeg_output_args`, `_output_frame_rate` and
//! `_estimate_output_width`.

use crate::colorspace::output_cs_tag;
use crate::config::{Config, CropPreset, FieldOrder, FilmOutput, OutputFormat, VideoFormat};

/// A chosen encoder: the FFmpeg args and the container extension that must
/// accompany them. Returning these together makes it impossible to pair
/// ProRes args with an `.mkv`, which the Python version's parallel
/// `(args, ext)` tuples allowed by convention only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputArgs {
    pub args: Vec<String>,
    pub extension: &'static str,
}

/// A graphics card's H.264 encoder, by maker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuEncoder {
    Nvenc,
    Qsv,
    Amf,
}

impl GpuEncoder {
    /// In the order to try them: a separate card before built-in graphics.
    pub const ALL: [GpuEncoder; 3] = [GpuEncoder::Nvenc, GpuEncoder::Amf, GpuEncoder::Qsv];

    /// ffmpeg's name for it.
    pub fn codec(self) -> &'static str {
        match self {
            GpuEncoder::Nvenc => "h264_nvenc",
            GpuEncoder::Qsv => "h264_qsv",
            GpuEncoder::Amf => "h264_amf",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            GpuEncoder::Nvenc => "NVIDIA graphics (NVENC)",
            GpuEncoder::Qsv => "Intel graphics (Quick Sync)",
            GpuEncoder::Amf => "AMD graphics (AMF)",
        }
    }

    /// Settings meant to match x264 at CRF 18.
    ///
    /// NVENC's 23 is measured: on three deinterlaced clips it scored VMAF
    /// 94.2, 98.0 and 99.3 against x264's 92.5, 97.5 and 99.4. The numbers
    /// are not on x264's scale; 18 would only have made huge files. Intel's
    /// and AMD's are chosen from their documentation, not measured.
    fn args(self) -> &'static [&'static str] {
        match self {
            GpuEncoder::Nvenc => &[
                "-preset", "p6", "-tune", "hq", "-rc", "vbr", "-cq", "23", "-b:v", "0",
                "-spatial-aq", "1", "-profile:v", "high", "-pix_fmt", "yuv420p",
            ],
            GpuEncoder::Qsv => &[
                "-preset", "slower", "-global_quality", "20", "-profile:v", "high",
                "-pix_fmt", "nv12",
            ],
            GpuEncoder::Amf => &[
                "-quality", "quality", "-rc", "cqp", "-qp_i", "18", "-qp_p", "20", "-qp_b", "22",
                "-profile:v", "high", "-pix_fmt", "yuv420p",
            ],
        }
    }
}

/// `output_args`, with H.264 encoded by a graphics card instead of x264.
///
/// `gpu` is ignored for every other format.
pub fn output_args_on(config: &Config, gpu: Option<GpuEncoder>) -> OutputArgs {
    let Some(gpu) = gpu.filter(|_| config.output_format == OutputFormat::H264) else {
        return output_args(config);
    };
    let args = ["-c:v", gpu.codec()]
        .iter()
        .chain(gpu.args())
        .chain(&["-c:a", "aac", "-b:a", "192k"])
        .map(|s| (*s).to_string())
        .chain(output_cs_tag(config).tag_args().iter().map(|s| s.to_string()))
        .collect();
    OutputArgs { args, extension: ".mp4" }
}

/// Build the encoder args and container extension for the configured format.
pub fn output_args(config: &Config) -> OutputArgs {
    let cs = output_cs_tag(config).tag_args();

    // vspipe outputs 10-bit (dithered by fmtc); -pix_fmt keeps the encoder
    // explicit. All three offered profiles are 10-bit 4:2:2, so only the
    // profile number changes with the choice.
    let prores = [
        "-c:v",
        "prores_ks",
        "-profile:v",
        config.prores_profile.ffmpeg_profile(),
        "-pix_fmt",
        "yuv422p10le",
    ];

    let (codec, extension): (&[&str], &str) = match config.output_format {
        OutputFormat::Prores => (&prores, ".mov"),
        OutputFormat::H264 => (
            &[
                "-c:v", "libx264", "-crf", "18", "-preset", "slow",
                "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "192k",
            ],
            ".mp4",
        ),
        OutputFormat::Ffv1 => (
            &["-c:v", "ffv1", "-level", "3", "-coder", "1", "-slicecrc", "1"],
            ".mkv",
        ),
        OutputFormat::Huffyuv => (&["-c:v", "huffyuv", "-pix_fmt", "yuv422p"], ".avi"),
        OutputFormat::Utvideo => (&["-c:v", "utvideo", "-pix_fmt", "yuv422p"], ".avi"),
        OutputFormat::Lagarith => (&["-c:v", "lagarith", "-pix_fmt", "yuv420p"], ".avi"),
    };

    let mut args: Vec<String> = codec.iter().map(|s| (*s).to_string()).collect();
    args.extend(cs);
    OutputArgs { args, extension }
}

/// The output frame-rate string for `ffmpeg -r`.
///
/// Mirrors the frame-rate decisions made when generating the .vpy:
///   * progressive / single-rate QTGMC → source rate (29.97 or 25)
///   * double-rate "bob" QTGMC         → doubled rate (59.94 or 50)
///   * inverse telecine (film)         → native film rate (23.976 or 25)
///   * home movie (sRestore)           → the projector's rate (16, 18 or 24)
///
/// Used to stamp the muxed output so audio and video stay in sync and playback
/// runs at the correct speed.
pub fn output_frame_rate(config: &Config) -> String {
    let pal = config.format.is_pal();

    // A home movie comes out at the projector's own speed, whichever
    // standard the tape was: one frame per film frame, at the speed the
    // projector was measured running at when it was measured.
    if config.home_movie && !config.ivtc_mode {
        return match config.home_movie_output {
            FilmOutput::Measured => config.film_fps_text(),
            FilmOutput::Video => (if pal { "25" } else { "30000/1001" }).to_string(),
            FilmOutput::Conform => config.home_movie_rate.fps().to_string(),
        };
    }
    let fixed = if config.ivtc_mode {
        // Inverse telecine restores the native progressive film rate.
        if pal { "25" } else { "24000/1001" }
    } else if config.field_order == FieldOrder::Progressive {
        // No frame-rate change — carry the source rate through.
        if pal { "25" } else { "30000/1001" }
    } else if config.double_rate {
        // Double-rate bob: one output frame per interlaced field.
        if pal { "50" } else { "60000/1001" }
    } else if pal {
        // Single-rate QTGMC: one output frame per interlaced frame.
        "25"
    } else {
        "30000/1001"
    };
    fixed.to_string()
}

/// Best-effort output frame width, mirroring the .vpy sizing.
///
/// Used to size a logo watermark as a percentage of frame width — the encode
/// input arrives over a pipe, so it cannot be probed. A small error here is
/// only cosmetic (a slightly larger or smaller logo).
pub fn estimate_output_width(config: &Config) -> u32 {
    if config.upscale_enabled {
        let fallback = match config.format {
            VideoFormat::Ntsc => 960,
            VideoFormat::Pal => 1024,
        };
        return config
            .upscale_resolution()
            .split('x')
            .next()
            .and_then(|w| w.parse::<u32>().ok())
            .unwrap_or(fallback);
    }

    if config.is_hd_source() {
        return 1920;
    }

    if config.crop_preset() == CropPreset::Overscan {
        return 704;
    }

    if config.par_correction {
        return match config.format {
            // Anamorphic SAR widens the square-pixel output.
            VideoFormat::Ntsc if config.detected_sar == "32:27" => 854,
            VideoFormat::Ntsc => 640,
            VideoFormat::Pal if config.detected_sar == "64:45" => 1024,
            VideoFormat::Pal => 768,
        };
    }

    if config.crop_preset() == CropPreset::Bt601 { 704 } else { 720 }
}

/// Best-effort output frame size, for trying an encoder at.
pub fn estimate_output_size(config: &Config) -> (u32, u32) {
    if config.upscale_enabled
        && let Some((w, h)) = config.upscale_resolution().split_once('x')
        && let (Ok(w), Ok(h)) = (w.parse(), h.parse())
    {
        return (w, h);
    }
    let height = match config.format {
        _ if config.is_hd_source() => 1080,
        VideoFormat::Ntsc => 480,
        VideoFormat::Pal => 576,
    };
    (estimate_output_width(config), height)
}
