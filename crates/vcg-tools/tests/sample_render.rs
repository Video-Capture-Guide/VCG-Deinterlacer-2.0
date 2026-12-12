//! Loading the sample sources, rendered.
//!
//! The text tests in vcg-core prove what the loader says; these prove what it
//! does on the files that showed the faults: a DVD program stream that opened
//! as one frame, and an AVCHD clip whose loader left an index beside it.
//!
//! Needs the bundled `_deps` and the samples beside the repository. A machine
//! with neither skips; a machine with the samples folder but not the file
//! fails, so a rename cannot quietly turn these into no-ops.

use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use vcg_core::config::{Config, Mode};
use vcg_core::vpy::{generate_vpy, DepsPaths};
use vcg_tools::apply::apply_report;
use vcg_tools::paths::ToolPaths;
use vcg_tools::probe::{probe_file, Options};

fn beside_repo(rel: &[&str]) -> PathBuf {
    let mut p: PathBuf = [env!("CARGO_MANIFEST_DIR"), "..", ".."].iter().collect();
    p.extend(rel);
    p
}

/// The sample, or `None` when this machine has no samples or no `_deps`.
fn sample(name: &str) -> Option<(PathBuf, ToolPaths, DepsPaths)> {
    let folder = beside_repo(&["..", "Sample Videos"]);
    let deps = beside_repo(&["..", "_deps"]);
    if !folder.is_dir() || !deps.is_dir() {
        eprintln!("skipped: samples or _deps not present");
        return None;
    }
    let file = folder.join(name);
    assert!(file.is_file(), "{} is missing: renamed?", file.display());
    let tools = ToolPaths::discover(Some(&deps));
    let vs = tools.vs_deps_dir.clone()?;
    Some((file, tools, DepsPaths::new(vs)))
}

/// Probe, apply as Just Deinterlace, and ask vspipe how many frames the
/// export script delivers, after making it render the first two.
fn script_frames(file: &PathBuf, tools: &ToolPaths, deps: &DepsPaths, tag: &str) -> u64 {
    let report = probe_file(tools, file, Options::default(), None);
    let mut config = Config { input_path: file.display().to_string(), ..Config::default() };
    apply_report(&mut config, &report, Mode::JustDeinterlace);
    let script = std::env::temp_dir().join(format!("vcg-sample-render-{tag}-{}.vpy", std::process::id()));
    std::fs::write(&script, generate_vpy(&config, deps)).unwrap();
    let vspipe = &tools.vspipe.as_ref().expect("vspipe").path;
    let run = |args: &[&str]| {
        let mut cmd = vcg_tools::run::command(vspipe);
        cmd.args(args);
        for k in tools.vspipe_env_removals() {
            cmd.env_remove(k);
        }
        for (k, v) in tools.vspipe_env() {
            cmd.env(k, v);
        }
        cmd.stdin(Stdio::null());
        let out = vcg_tools::run::run(cmd, Duration::from_secs(900)).expect("vspipe ran");
        assert!(out.success(), "vspipe {args:?} failed:\n{}", out.stderr);
        out
    };
    let path = script.display().to_string();
    // A real render, not only --info: a script can report a length and still
    // be unable to make a frame.
    run(&["-s", "0", "-e", "1", "-c", "y4m", &path, "--"]);
    let info = run(&["--info", &path]);
    let _ = std::fs::remove_file(&script);
    let text = format!("{}{}", info.stdout, info.stderr);
    text.lines()
        .find_map(|l| l.strip_prefix("Frames:").map(|n| n.trim().parse::<u64>().unwrap()))
        .unwrap_or_else(|| panic!("no frame count in:\n{text}"))
}

#[test]
fn the_dvd_sample_opens_with_all_its_frames() {
    let Some((file, tools, deps)) = sample("DVD_Video.MPG") else { return };
    let frames = script_frames(&file, &tools, &deps, "dvd");
    // 75 seconds of NTSC: 2251 frames, bobbed to twice that by the export.
    assert!(frames > 2000, "the DVD delivered {frames} frames");
}

#[test]
fn an_hd_export_leaves_nothing_beside_the_source() {
    let Some((file, tools, deps)) = sample("HD_interlaced_Sony_camcorder.MTS") else { return };
    let index = PathBuf::from(format!("{}.ffindex", file.display()));
    let before = std::fs::metadata(&index).and_then(|m| m.modified()).ok();
    let frames = script_frames(&file, &tools, &deps, "hd");
    assert!(frames > 2, "the HD clip delivered {frames} frames");
    let after = std::fs::metadata(&index).and_then(|m| m.modified()).ok();
    assert_eq!(before, after, "{} was written by the export", index.display());
}
