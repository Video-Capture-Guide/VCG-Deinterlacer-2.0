//! The Medium QTGMC profile makes frames everywhere the app deinterlaces.
//!
//! QTGMC rejects some combinations of settings only when it starts, so the
//! text tests in vcg-core cannot tell. Passes quietly without `_deps`.

use std::path::PathBuf;
use std::time::Duration;

use vcg_core::config::{Config, QtgmcPreset};
use vcg_core::vpy::{generate_preview_vpy, generate_vpy, DepsPaths};
use vcg_tools::paths::ToolPaths;

#[test]
fn medium_renders_tape_film_pulldown_and_the_preview() {
    let deps: PathBuf = [env!("CARGO_MANIFEST_DIR"), "..", "..", "..", "_deps"].iter().collect();
    let tools = ToolPaths::discover(Some(&deps));
    let (Some(ffmpeg), Some(vspipe), Some(vs)) =
        (tools.ffmpeg_path(), &tools.vspipe, tools.vs_deps_dir.clone())
    else {
        eprintln!("skipped: _deps not present");
        return;
    };
    let dir = std::env::temp_dir().join(format!("vcg-medium-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let source = dir.join("in.avi");
    // Moving at the field rate, so every frame is combed and the pulldown
    // path has to fall back on QTGMC.
    let mut cmd = vcg_tools::run::command(ffmpeg);
    cmd.args([
        "-loglevel", "error", "-y", "-f", "lavfi", "-i",
        "testsrc2=s=720x480:r=60000/1001:d=1", "-vf", "tinterlace=interleave_top,setfield=tff",
        "-c:v", "huffyuv", "-pix_fmt", "yuv422p",
    ])
    .arg(&source);
    let made = vcg_tools::run::run(cmd, Duration::from_secs(60)).expect("ffmpeg starts");
    assert!(made.success(), "{}", made.stderr);

    let tape = Config {
        input_path: source.display().to_string(),
        qtgmc_preset: QtgmcPreset::Medium,
        ..Config::default()
    };
    let deps = DepsPaths::new(vs);
    let scripts = [
        ("tape", generate_vpy(&tape, &deps), 60),
        ("single", generate_vpy(&Config { double_rate: false, ..tape.clone() }, &deps), 30),
        ("film", generate_vpy(&Config { home_movie: true, ..tape.clone() }, &deps), 18),
        ("pulldown", generate_vpy(&Config { ivtc_mode: true, ..tape.clone() }, &deps), 24),
        ("preview", generate_preview_vpy(&tape, &deps), 30),
    ];
    for (name, script, frames) in scripts {
        assert!(script.contains("Preset=\"Medium\""), "{name}");
        let path = dir.join(format!("{name}.vpy"));
        std::fs::write(&path, script).expect("write script");
        let mut cmd = vcg_tools::run::command(&vspipe.path);
        cmd.args(["-c", "y4m"]).arg(&path).arg("-");
        let out = vcg_tools::run::run(cmd, Duration::from_secs(120)).expect("vspipe starts");
        assert!(out.success(), "{name}: {}", out.stderr);
        assert_eq!(out.stdout.matches("FRAME").count(), frames, "{name}: {}", out.stderr);
    }
    let _ = std::fs::remove_dir_all(&dir);
}
