//! An HDV tape with a dropout, rendered.
//!
//! A user's HDV exports were in sync for the first part of the tape and then
//! drifted. The tape had lost picture in a dropout, ffms2 handed back only
//! the frames it could decode, and declaring a rate over them closed the gap
//! up, so everything after it played early against the sound.
//!
//! The fixtures are made here with the bundled ffmpeg, so nothing has to be
//! kept in the samples folder. Passes quietly without `_deps`.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use vcg_core::config::{Config, SourceClass, SourceClassification, VideoFormat};
use vcg_core::vpy::{generate_vpy, DepsPaths};
use vcg_tools::paths::ToolPaths;

fn deps_dir() -> PathBuf {
    [env!("CARGO_MANIFEST_DIR"), "..", "..", "..", "_deps"].iter().collect()
}

/// Ten seconds of 29.97 fps MPEG-2 in a transport stream, with `video_filter`
/// applied to the picture and the timestamps left as they come out of it.
fn make_fixture(ffmpeg: &Path, dest: &Path, video_filter: &str) {
    let mut cmd = vcg_tools::run::command(ffmpeg);
    cmd.args(["-hide_banner", "-loglevel", "error", "-y"]);
    cmd.args(["-f", "lavfi", "-i", "testsrc2=size=320x240:rate=30000/1001"]);
    cmd.args(["-f", "lavfi", "-i", "sine=f=1000:sample_rate=48000"]);
    cmd.args(["-t", "10", "-vf", video_filter, "-fps_mode", "passthrough"]);
    cmd.args(["-c:v", "mpeg2video", "-b:v", "4M", "-c:a", "mp2", "-f", "mpegts"]);
    cmd.arg(dest);
    let out = vcg_tools::run::run(cmd, Duration::from_secs(120)).expect("ffmpeg starts");
    assert!(out.success(), "ffmpeg could not make the fixture:\n{}", out.stderr);
}

/// Frames the export script makes from `input`, opened as HDV.
///
/// The default mode is double rate, so a second of tape is 60 frames.
fn frames_out(tools: &ToolPaths, input: &Path, name: &str) -> usize {
    let vspipe = tools.vspipe.as_ref().expect("vspipe");
    let config = Config {
        input_path: input.display().to_string(),
        format: VideoFormat::Ntsc,
        source: SourceClassification {
            source_class: SourceClass::Hdv,
            ..SourceClassification::default()
        },
        ..Config::default()
    };
    let script = generate_vpy(&config, &DepsPaths::new(tools.vs_deps_dir.clone().expect("deps")));
    let path = input.with_file_name(format!("{name}.vpy"));
    std::fs::write(&path, script.as_bytes()).expect("write script");

    let mut cmd = vcg_tools::run::command(&vspipe.path);
    cmd.args(["-c", "y4m", &path.display().to_string(), "-"]);
    for key in tools.vspipe_env_removals() {
        cmd.env_remove(key);
    }
    for (key, value) in tools.vspipe_env() {
        cmd.env(key, value);
    }
    cmd.stdin(Stdio::null());
    let out = vcg_tools::run::run(cmd, Duration::from_secs(300)).expect("vspipe starts");
    assert!(out.success(), "vspipe failed:\n{}", out.stderr);
    out.stdout.matches("FRAME").count()
}

#[test]
fn an_hdv_dropout_keeps_its_place_and_a_new_recording_is_closed_up() {
    let deps = deps_dir();
    if !deps.is_dir() {
        eprintln!("skipped: _deps not present");
        return;
    }
    let tools = ToolPaths::discover(Some(&deps));
    let Some(ffmpeg) = tools.ffmpeg_path().map(Path::to_path_buf) else {
        eprintln!("skipped: ffmpeg not in _deps");
        return;
    };
    if tools.vspipe.is_none() {
        eprintln!("skipped: vspipe not in _deps");
        return;
    }
    let dir = std::env::temp_dir().join(format!("vcg-hdv-dropout-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");

    // Two seconds of picture lost at 5 s, the sound running on through it.
    // The tape is still ten seconds long, so the export must be too.
    let dropout = dir.join("dropout.m2t");
    make_fixture(&ffmpeg, &dropout, "select='not(between(n\\,150\\,209))'");
    let n = frames_out(&tools, &dropout, "dropout");
    // Closing the gap up, as before, made 480.
    assert!((598..=602).contains(&n), "a 10 s tape with a dropout made {n} frames, not 600");

    // A second recording whose clock starts a minute on. ffmpeg closes that
    // up in the sound, so the picture must not gain a minute of still frame.
    let clean = dir.join("clean.m2t");
    make_fixture(&ffmpeg, &clean, "null");
    let later = dir.join("later.m2t");
    let mut cmd = vcg_tools::run::command(&ffmpeg);
    cmd.args(["-hide_banner", "-loglevel", "error", "-y", "-i"]);
    cmd.arg(&clean);
    cmd.args(["-c", "copy", "-output_ts_offset", "70", "-f", "mpegts"]);
    cmd.arg(&later);
    let out = vcg_tools::run::run(cmd, Duration::from_secs(60)).expect("ffmpeg starts");
    assert!(out.success(), "{}", out.stderr);
    let joined = dir.join("joined.m2t");
    let mut bytes = std::fs::read(&clean).expect("clean");
    bytes.extend(std::fs::read(&later).expect("later"));
    std::fs::write(&joined, bytes).expect("joined");
    let n = frames_out(&tools, &joined, "joined");
    // Filling the jump in with a held frame would make about 5400.
    assert!((1196..=1204).contains(&n), "two 10 s recordings made {n} frames, not 1200");

    let _ = std::fs::remove_dir_all(&dir);
}
