//! Picture against sound, in a finished export of a tape with several
//! recordings on it.
//!
//! 2.0.11 closed up the clock jump between two recordings separately for the
//! picture and the sound. They never stop and start at quite the same moment,
//! so each join left an error and a long tape added them up. Counting frames
//! did not catch it: this measures a flash against the beep that goes with it.
//!
//! Passes quietly without `_deps`.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

use vcg_core::config::{Config, H264Encoder, OutputFormat, SourceClass, SourceClassification, VideoFormat};
use vcg_core::vpy::DepsPaths;
use vcg_tools::encode::{run, Request};
use vcg_tools::paths::ToolPaths;

fn ffmpeg_run(ffmpeg: &Path, args: &[&str]) {
    let mut cmd = vcg_tools::run::command(ffmpeg);
    cmd.args(["-hide_banner", "-loglevel", "error", "-y"]).args(args);
    let out = vcg_tools::run::run(cmd, Duration::from_secs(120)).expect("ffmpeg starts");
    assert!(out.success(), "{}", out.stderr);
}

/// Raw bytes ffmpeg writes to stdout.
fn ffmpeg_raw(ffmpeg: &Path, args: &[&str]) -> Vec<u8> {
    let mut cmd = vcg_tools::run::command(ffmpeg);
    cmd.args(["-hide_banner", "-loglevel", "error"]).args(args).stdin(Stdio::null());
    cmd.output().expect("ffmpeg starts").stdout
}

/// Export what `make` leaves in a folder, and return the sound's lead or lag
/// at every flash.
fn offsets(name: &str, recordings: usize, h264_encoder: H264Encoder, make: impl Fn(&Path, &Path) -> PathBuf) -> Option<Vec<f64>> {
    let deps: PathBuf = [env!("CARGO_MANIFEST_DIR"), "..", "..", "..", "_deps"].iter().collect();
    let tools = ToolPaths::discover(Some(&deps));
    let (Some(ffmpeg), Some(vs), Some(_)) =
        (tools.ffmpeg_path().map(Path::to_path_buf), tools.vs_deps_dir.clone(), &tools.vspipe)
    else {
        eprintln!("skipped: _deps not present");
        return None;
    };
    let dir = std::env::temp_dir().join(format!("vcg-joins-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");

    let source = make(&ffmpeg, &dir);

    let config = Config {
        input_path: source.display().to_string(),
        format: VideoFormat::Ntsc,
        output_format: OutputFormat::H264,
        h264_encoder,
        source: SourceClassification {
            source_class: SourceClass::Hdv,
            ..SourceClassification::default()
        },
        ..Config::default()
    };
    let output = dir.join("out.mp4");
    let done = run(
        Request {
            tools: &tools,
            deps: &DepsPaths::new(vs),
            config: &config,
            source: &source,
            source_seconds: 0.0,
            source_fps: config.format.fps(),
            output: &output,
            comparison: false,
            cancel: Arc::new(AtomicBool::new(false)),
        },
        None,
    )
    .expect("the export works");
    assert!(done.tool_output.contains(&format!("shared clock: {recordings} recording(s)")), "{}", done.tool_output);
    assert!(done.tool_output.contains("pictures placed on the shared clock"), "{}", done.tool_output);

    let out = output.display().to_string();
    let luma = ffmpeg_raw(&ffmpeg, &["-i", &out, "-vf", "scale=1:1:flags=area,format=gray", "-f", "rawvideo", "-"]);
    let sound = ffmpeg_raw(&ffmpeg, &["-i", &out, "-ac", "1", "-ar", "48000", "-f", "s16le", "-"]);

    let flashes: Vec<f64> = (1..luma.len())
        .filter(|&i| luma[i] > 180 && luma[i - 1] <= 180)
        .map(|i| i as f64 * 1001.0 / 60_000.0)
        .collect();
    let (mut beeps, mut last) = (Vec::new(), -1.0);
    for (i, s) in sound.as_chunks::<2>().0.iter().enumerate() {
        if i16::from_le_bytes(*s).unsigned_abs() > 6000 {
            let t = i as f64 / 48_000.0;
            if t - last > 0.25 {
                beeps.push(t);
            }
            last = t;
        }
    }
    assert!(flashes.len() > 3 && beeps.len() > 3, "{} {}", flashes.len(), beeps.len());
    let _ = std::fs::remove_dir_all(&dir);
    Some(
        flashes
            .iter()
            .map(|f| beeps.iter().map(|b| b - f).min_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap())
            .collect(),
    )
}

/// A tape of six recordings, starting at these times on its clock, cut
/// mid-stream so picture and sound start and stop at different moments.
fn tape(ffmpeg: &Path, dir: &Path, clock: [u32; 6]) -> PathBuf {
    let part = dir.join("part.ts");
    let mut tape = Vec::new();
    for (i, clock) in clock.into_iter().enumerate() {
        ffmpeg_run(ffmpeg, &[
            "-f", "lavfi", "-i",
            "color=c=gray:s=320x240:r=30000/1001:d=5,drawbox=c=white:t=fill:enable='lt(mod(t,1),0.09)'",
            "-f", "lavfi", "-i",
            "aevalsrc='if(lt(mod(t,1),0.09),0.8*sin(2*PI*1000*t),0)':s=48000:d=5",
            "-c:v", "mpeg2video", "-g", "15", "-bf", "2", "-b:v", "3M", "-minrate", "3M",
            "-maxrate", "3M", "-bufsize", "1M", "-c:a", "mp2", "-b:a", "384k",
            "-output_ts_offset", &clock.to_string(), "-f", "mpegts",
            &part.display().to_string(),
        ]);
        let bytes = std::fs::read(&part).expect("part");
        let n = bytes.len() / 188;
        let (from, to) = (n * (6 + 2 * i) / 100, n * (97 - i) / 100);
        // The tables first, or nothing can read what follows.
        tape.extend_from_slice(&bytes[..376]);
        tape.extend_from_slice(&bytes[from * 188..to * 188]);
    }
    let source = dir.join("tape.m2t");
    std::fs::write(&source, tape).expect("tape");
    source
}

/// One HD H.264 clip in another container, its clock not starting at zero and
/// its sound starting before the picture.
fn clip(ffmpeg: &Path, dir: &Path, ext: &str) -> PathBuf {
    let source = dir.join(format!("clip.{ext}"));
    ffmpeg_run(ffmpeg, &[
        "-f", "lavfi", "-i",
        "color=c=gray:s=320x240:r=30000/1001:d=6,drawbox=c=white:t=fill:enable='lt(mod(t,1),0.09)'",
        "-f", "lavfi", "-i",
        "aevalsrc='if(lt(mod(t,1),0.09),0.8*sin(2*PI*1000*t),0)':s=48000:d=6",
        "-vf", "trim=start=0.4", "-fps_mode", "passthrough", "-c:v", "libx264", "-preset", "ultrafast", "-c:a", "aac",
        "-output_ts_offset", "0.7", &source.display().to_string(),
    ]);
    source
}

fn check(name: &str, recordings: usize, make: impl Fn(&Path, &Path) -> PathBuf) {
    check_on(name, recordings, H264Encoder::Cpu, make);
}

fn check_on(name: &str, recordings: usize, on: H264Encoder, make: impl Fn(&Path, &Path) -> PathBuf) {
    let Some(all) = offsets(name, recordings, on, make) else { return };
    let shown: Vec<i32> = all.iter().map(|o| (o * 1000.0).round() as i32).collect();
    println!("{name}: sound minus picture, ms: {shown:?}");
    // A join can cut a beep or a flash short, so a stray one is allowed; a
    // drift moves everything after it.
    let bad = all.iter().filter(|o| o.abs() > 0.045).count();
    assert!(bad <= 2, "{name}: out of sync, ms: {shown:?}");
    let tail = &all[all.len() - 3..];
    assert!(tail.iter().all(|o| o.abs() <= 0.045), "{name}: the end is out of sync, ms: {shown:?}");
}

#[test]
fn recordings_whose_clock_jumps_forward_stay_in_sync() {
    check("forward", 6, |f, d| tape(f, d, [0, 70, 140, 210, 280, 350]));
}

#[test]
fn recordings_whose_clock_starts_again_stay_in_sync() {
    check("reset", 6, |f, d| tape(f, d, [0; 6]));
}

/// The reported tape: the clock went back 13 s at one join and forward 35 s
/// at the next.
#[test]
fn recordings_whose_clock_goes_back_and_forward_stay_in_sync() {
    check("mixed", 6, |f, d| tape(f, d, [100, 87, 122, 109, 144, 131]));
}

/// The graphics card orders and times its frames its own way. (On a PC without
/// one this runs on the processor, and still has to be in sync.)
#[test]
fn a_tape_encoded_on_the_graphics_card_stays_in_sync() {
    check_on("gpu", 6, H264Encoder::Gpu, |f, d| tape(f, d, [100, 87, 122, 109, 144, 131]));
}

/// The shifts are in the container's own units, which differ in all three.
#[test]
fn hd_clips_in_other_containers_stay_in_sync() {
    std::thread::scope(|s| {
        for ext in ["ts", "mp4", "mkv"] {
            s.spawn(move || check(ext, 1, |f, d| clip(f, d, ext)));
        }
    });
}
