//! H.264 on the graphics card: what is reported has to be what happened.
//!
//! Passes quietly without `_deps`. Without a usable card the first test
//! checks the fallback instead.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

use vcg_core::config::{Config, H264Encoder, OutputFormat};
use vcg_core::vpy::DepsPaths;
use vcg_tools::encode::{run, EncodedOn, Outcome, Request};
use vcg_tools::paths::ToolPaths;

fn tool(program: &Path, args: &[&str]) -> String {
    let mut cmd = vcg_tools::run::command(program);
    cmd.args(args);
    let out = vcg_tools::run::run(cmd, Duration::from_secs(60)).expect("starts");
    assert!(out.success(), "{}", out.stderr);
    out.stdout
}

/// Export a short SD clip with the graphics card asked for, and return the
/// result with what ffprobe says of the picture.
fn export(name: &str, seconds: f64, upscale: Option<&str>) -> Option<(Outcome, String)> {
    let deps: PathBuf = [env!("CARGO_MANIFEST_DIR"), "..", "..", "..", "_deps"].iter().collect();
    let tools = ToolPaths::discover(Some(&deps));
    let (Some(ffmpeg), Some(ffprobe), Some(vs), Some(_)) =
        (tools.ffmpeg_path(), tools.ffprobe_path(), tools.vs_deps_dir.clone(), &tools.vspipe)
    else {
        eprintln!("skipped: _deps not present");
        return None;
    };
    let dir = std::env::temp_dir().join(format!("vcg-gpu-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let source = dir.join("in.avi");
    tool(ffmpeg, &[
        "-hide_banner", "-loglevel", "error", "-y", "-f", "lavfi", "-i",
        &format!("testsrc2=s=720x480:r=30000/1001:d={seconds}"),
        "-f", "lavfi", "-i", &format!("sine=d={seconds}"),
        "-c:v", "huffyuv", "-pix_fmt", "yuv422p", "-c:a", "pcm_s16le", &source.display().to_string(),
    ]);
    let config = Config {
        output_format: OutputFormat::H264,
        h264_encoder: H264Encoder::Gpu,
        upscale_enabled: upscale.is_some(),
        upscale_resolution: upscale.map(str::to_string),
        ..Config::default()
    };
    let output = dir.join("out.mp4");
    let done = run(
        Request {
            tools: &tools,
            deps: &DepsPaths::new(vs),
            config: &config,
            source: &source,
            source_seconds: seconds,
            source_fps: config.format.fps(),
            output: &output,
            comparison: false,
            cancel: Arc::new(AtomicBool::new(false)),
        },
        None,
    )
    .expect("the export works");
    let probe = tool(ffprobe, &[
        "-v", "error", "-select_streams", "v:0", "-show_entries",
        "stream=codec_name,profile,pix_fmt,color_space:stream_tags=encoder:format_tags=comment",
        "-of", "default=nw=1", &output.display().to_string(),
    ]);
    println!("{name}: {:?}\n{probe}", done.encoded_on);
    let _ = std::fs::remove_dir_all(&dir);
    Some((done, probe))
}

#[test]
fn the_file_agrees_with_what_the_app_says_encoded_it() {
    let Some((done, probe)) = export("card", 2.0, None) else { return };
    let on = done.encoded_on.expect("the graphics card was asked for");
    assert!(done.tool_output.starts_with(&on.describe()), "{}", done.tool_output);
    let gpu = matches!(on, EncodedOn::Gpu(_));
    // ffmpeg writes the encoder's own name into the stream.
    assert_eq!(!probe.contains("libx264"), gpu, "{probe}");
    assert_eq!(probe.contains("encoded on the graphics card"), gpu, "{probe}");
    for part in ["codec_name=h264", "profile=High", "pix_fmt=yuv420p", "color_space=smpte170m"] {
        assert!(probe.contains(part), "{part}: {probe}");
    }
}

/// Wider than H.264 on any card allows, so the test clip fails everywhere.
#[test]
fn a_card_that_cannot_do_it_falls_back_and_says_so() {
    let Some((done, probe)) = export("fallback", 0.4, Some("4352x3264")) else { return };
    assert!(matches!(done.encoded_on, Some(EncodedOn::CpuInstead(_))), "{:?}", done.encoded_on);
    assert!(done.tool_output.contains("not the graphics card"), "{}", done.tool_output);
    assert!(probe.contains("libx264"), "{probe}");
    assert!(!probe.contains("encoded on the graphics card"), "{probe}");
}
