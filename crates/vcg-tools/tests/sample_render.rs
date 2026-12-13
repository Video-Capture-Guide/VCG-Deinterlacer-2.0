//! Loading the sample sources, rendered.
//!
//! The text tests in vcg-core prove what the loader says; these prove what it
//! does on the files that showed the faults: a DVD program stream that opened
//! as one frame, and an AVCHD clip whose loader left an index beside it.
//!
//! Needs the bundled `_deps` and the samples beside the repository. A machine
//! with neither skips; a machine with the samples folder but not the file
//! fails, so a rename cannot quietly turn these into no-ops.

use std::path::{Path, PathBuf};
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
fn script_frames(file: &Path, tools: &ToolPaths, deps: &DepsPaths, tag: &str) -> u64 {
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

/// A Settings preview is of the moment asked for, cropped as chosen.
///
/// The DV sample is a pan, so a frame from another moment is plainly a
/// different picture. The preview used to show double-rate video at half
/// the time, and to leave the crop out.
#[test]
fn a_settings_preview_shows_the_moment_asked_for_and_the_crop() {
    use vcg_core::config::CropPreset;
    use vcg_core::vpy::PreviewStage;
    use vcg_tools::preview::{frame_at, stage_frame, Image, StageRequest};

    let Some((file, tools, deps)) = sample("DV25_NTSC.avi") else { return };
    let report = probe_file(&tools, &file, Options::default(), None);
    let info = report.info.expect("video info");
    let mut config = Config { input_path: file.display().to_string(), ..Config::default() };
    apply_report(&mut config, &report, Mode::EnhanceManually);
    assert!(config.double_rate, "the sample should be bobbed, which is the case that went wrong");
    let (w, h) = (info.width as usize, info.height as usize);
    let at = info.duration * 0.45;

    let preview = |config: &Config, out: (usize, usize)| {
        stage_frame(StageRequest {
            tools: &tools,
            deps: &deps,
            config,
            file: &file,
            info: &info,
            stage: PreviewStage::Levels,
            apply: false,
            at,
            out,
        })
        .expect("the preview renders")
    };
    let luma = |img: &Image| -> Vec<f64> {
        img.rgb.chunks(3).map(|p| 0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64).collect()
    };
    let diff = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f64>() / a.len() as f64;

    // The moment: nearer the raw frame at that time than at half of it.
    let shown = luma(&preview(&config, (w, h)));
    let same = luma(&frame_at(&tools, &config, &file, &info, at, w).unwrap());
    let half = luma(&frame_at(&tools, &config, &file, &info, at / 2.0, w).unwrap());
    let (d_same, d_half) = (diff(&shown, &same), diff(&shown, &half));
    assert!(d_same * 2.0 < d_half, "preview differs by {d_same:.1} from its moment and {d_half:.1} from half of it");

    // The crop: 40 columns off the left turn the left edge into what was
    // 40 columns in, not a squeezed copy of the old edge.
    let mut cropped = config.clone();
    cropped.crop_preset = Some(CropPreset::Manual);
    (cropped.crop_left, cropped.crop_right, cropped.crop_top, cropped.crop_bottom) = (40, 0, 0, 0);
    let out = (w - 40, h);
    let cut = luma(&preview(&cropped, out));
    let col = |img: &[f64], width: usize, x: usize| (0..h).map(|y| img[y * width + x]).collect::<Vec<_>>();
    let edge = col(&cut, out.0, 4);
    assert!(
        diff(&edge, &col(&shown, w, 44)) < diff(&edge, &col(&shown, w, 4)),
        "the cropped preview's left edge is not the picture 40 columns in"
    );
}

/// The Crop and Trim pictures of an interlaced tape are deinterlaced.
///
/// They were grabbed woven, and the comb on anything moving read as a fault
/// in the video on the page right after the one that said it would be fixed.
#[test]
fn the_crop_page_picture_is_deinterlaced() {
    use vcg_core::config::FieldOrder;
    use vcg_tools::preview::{comb_score, frame_at};

    let Some((file, tools, _)) = sample("DV25_NTSC.avi") else { return };
    let report = probe_file(&tools, &file, Options::default(), None);
    let info = report.info.expect("video info");
    let mut config = Config { input_path: file.display().to_string(), ..Config::default() };
    apply_report(&mut config, &report, Mode::EnhanceManually);
    assert_ne!(config.field_order, FieldOrder::Progressive);
    let (w, h) = (info.width as usize, info.height as usize);
    let at = info.duration * 0.45;

    let comb = |config: &Config| {
        let img = frame_at(&tools, config, &file, &info, at, w).expect("frame");
        assert_eq!((img.width, img.height), (w, h), "the crop guides need native pixels");
        let luma: Vec<u8> = img.rgb.chunks(3)
            .map(|p| (0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64) as u8)
            .collect();
        comb_score(&luma, w, h)
    };
    let woven = comb(&Config { field_order: FieldOrder::Progressive, ..config.clone() });
    let shown = comb(&config);
    assert!(shown * 3.0 < woven, "comb {shown:.4} on the page against {woven:.4} woven");
}
