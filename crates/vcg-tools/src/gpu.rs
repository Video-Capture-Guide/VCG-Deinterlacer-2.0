//! Finding a graphics card that can encode H.264, by trying it.
//!
//! ffmpeg lists the NVIDIA, Intel and AMD encoders on every PC, whatever is
//! fitted, so the list says nothing. An old driver, a laptop with one of its
//! two cards switched off and a card too old for the settings all look the
//! same until something is encoded. So a second of test picture is, with the
//! arguments and frame size the export will use.

use std::path::Path;
use std::time::Duration;

use vcg_core::config::Config;
use vcg_core::ffmpeg::{estimate_output_size, output_args_on, output_frame_rate, GpuEncoder};

/// Long enough for a sleeping laptop card to wake; a stuck driver is given up on.
const TRIAL: Duration = Duration::from_secs(20);

/// A graphics card that has just encoded something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub encoder: GpuEncoder,
    /// "NVIDIA GeForce RTX 3060 Ti", or the maker's name for its encoder.
    pub name: String,
}

/// The first encoder that works here, or why none does, in plain words.
pub fn find(ffmpeg: &Path, config: &Config) -> Result<Found, String> {
    let mut driver = None;
    for encoder in GpuEncoder::ALL {
        match trial(ffmpeg, config, encoder) {
            Ok(name) => return Ok(Found { encoder, name }),
            Err(why) => driver = driver.or(why),
        }
    }
    Err(driver.unwrap_or_else(|| {
        let (w, h) = estimate_output_size(config);
        format!("no NVIDIA, Intel or AMD graphics on this PC could encode a {w}x{h} test clip")
    }))
}

/// Encode a second of test picture. The error is a reason worth showing, if
/// ffmpeg gave one: a missing card is not.
fn trial(ffmpeg: &Path, config: &Config, encoder: GpuEncoder) -> Result<String, Option<String>> {
    let (w, h) = estimate_output_size(config);
    let mut cmd = crate::run::command(ffmpeg);
    // Verbose, because that is where NVENC names the card.
    cmd.args(["-hide_banner", "-loglevel", "verbose", "-f", "lavfi", "-i"]);
    cmd.arg(format!("testsrc2=s={w}x{h}:r={}", output_frame_rate(config)));
    cmd.args(["-frames:v", "60"]);
    cmd.args(output_args_on(config, Some(encoder)).args);
    cmd.args(["-f", "null", "-"]);
    let out = crate::run::run(cmd, TRIAL).map_err(|_| None)?;
    if out.success() && out.stderr.contains(&format!("({})", encoder.codec())) {
        Ok(card_name(&out.stderr).unwrap_or_else(|| encoder.name().to_string()))
    } else {
        Err(old_driver(&out.stderr))
    }
}

/// From `[ GPU #0 - < NVIDIA GeForce RTX 3060 Ti > has Compute SM 8.6 ]`.
fn card_name(stderr: &str) -> Option<String> {
    let line = stderr.lines().find(|l| l.contains("GPU #") && l.contains("- <"))?;
    let name = line.split_once("- <")?.1.split_once('>')?.0.trim();
    let name = if name.contains("NVIDIA") { name.to_string() } else { format!("NVIDIA {name}") };
    Some(name)
}

/// NVENC's complaint about a driver older than ffmpeg needs, which the user
/// can do something about.
fn old_driver(stderr: &str) -> Option<String> {
    let line = stderr.lines().find(|l| l.contains("minimum required Nvidia driver"))?;
    let version = line
        .split_whitespace()
        .map(|w| w.trim_end_matches('.'))
        .find(|w| w.starts_with(|c: char| c.is_ascii_digit()) && w.contains('.'));
    Some(match version {
        Some(v) => format!("the NVIDIA driver is too old: version {v} or newer is needed"),
        None => "the NVIDIA driver is too old".into(),
    })
}

/// Which H.264 encoder ffmpeg says it ran, from its own stream mapping.
pub(crate) fn encoder_that_ran(stderr: &str) -> Option<GpuEncoder> {
    GpuEncoder::ALL.into_iter().find(|e| stderr.contains(&format!("({})", e.codec())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_is_named() {
        let s = "[h264_nvenc @ 0] [ GPU #0 - < NVIDIA GeForce RTX 3060 Ti > has Compute SM 8.6 ]";
        assert_eq!(card_name(s).as_deref(), Some("NVIDIA GeForce RTX 3060 Ti"));
        assert_eq!(card_name("[ GPU #0 - < GeForce GTX 960 > has").as_deref(), Some("NVIDIA GeForce GTX 960"));
        assert_eq!(card_name("nothing"), None);
    }

    #[test]
    fn an_old_driver_is_explained() {
        let s = "[h264_nvenc @ 0] Driver does not support the required nvenc API version. Required: 13.0 Found: 12.1\n\
                 [h264_nvenc @ 0] The minimum required Nvidia driver for nvenc is 570.0 or newer\n";
        assert!(old_driver(s).unwrap().contains("570.0 or newer"));
        assert_eq!(old_driver("Cannot load nvcuda.dll"), None);
    }

    #[test]
    fn what_ran_is_read_from_the_mapping() {
        let gpu = "Stream mapping:\n  Stream #0:0 -> #0:0 (rawvideo (native) -> h264 (h264_nvenc))";
        let logo = "  overlay:default -> Stream #0:0 (h264_qsv)";
        let cpu = "  Stream #0:0 -> #0:0 (rawvideo (native) -> h264 (libx264))";
        assert_eq!(encoder_that_ran(gpu), Some(GpuEncoder::Nvenc));
        assert_eq!(encoder_that_ran(logo), Some(GpuEncoder::Qsv));
        assert_eq!(encoder_that_ran(cpu), None);
    }
}
