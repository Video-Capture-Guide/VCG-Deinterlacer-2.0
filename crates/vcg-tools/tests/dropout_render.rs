//! Dropout removal, rendered against clips made up for the purpose.
//!
//! The stage used to be a 3-frame temporal median, which removed a dropout
//! and smeared every moving edge into double and triple outlines. Its first
//! replacement left wide moving things alone but carved holes in thin ones:
//! a pole crossing a pan is background in the frames either side, so they
//! "agreed" exactly where it was. These clips pin all of it: a streak in a
//! still picture goes, and a wide bar and a thin pole sliding across the
//! frame both come out exactly as they went in.
//!
//! Needs only VapourSynth's core filters, so it runs wherever `_deps` is.

use std::process::Stdio;
use std::time::Duration;

use vcg_core::config::Config;
use vcg_core::vpy::dropout_snippet;
use vcg_tools::paths::ToolPaths;

fn beside_repo(rel: &[&str]) -> std::path::PathBuf {
    let mut p: std::path::PathBuf = [env!("CARGO_MANIFEST_DIR"), "..", ".."].iter().collect();
    p.extend(rel);
    p
}

/// Run `body` (which builds `clip`) then the dropout stage, and return the
/// largest luma change the stage made in each frame, on the 8-bit scale.
fn changes(name: &str, body: &str) -> Option<Vec<f64>> {
    let deps = beside_repo(&["..", "_deps"]);
    if !deps.is_dir() {
        eprintln!("skipped: _deps not present");
        return None;
    }
    let tools = ToolPaths::discover(Some(&deps));
    let vspipe = tools.vspipe.as_ref()?.path.clone();
    let config = Config { dropout_removal: true, ..Config::default() };
    let script = format!(
        "import sys\nimport vapoursynth as vs\ncore = vs.core\n{body}\nsrc = clip\n{stage}\n\
         diff = core.std.Expr([core.std.ShufflePlanes(c, 0, vs.GRAY) for c in (clip, src)], \"x y - abs\")\n\
         diff = core.std.PlaneStats(diff)\n\
         for n in range(diff.num_frames):\n    \
         print(\"CHANGE %d %.3f\" % (n, diff.get_frame(n).props[\"PlaneStatsMax\"] / 256.0), file=sys.stderr)\n\
         clip.set_output()\n",
        stage = dropout_snippet(&config),
    );
    let path = std::env::temp_dir().join(format!("vcg-dropout-{name}-{}.vpy", std::process::id()));
    std::fs::write(&path, script).unwrap();
    let mut cmd = vcg_tools::run::command(&vspipe);
    cmd.args(["--info", &path.display().to_string()]);
    for k in tools.vspipe_env_removals() {
        cmd.env_remove(k);
    }
    for (k, v) in tools.vspipe_env() {
        cmd.env(k, v);
    }
    cmd.stdin(Stdio::null());
    let out = vcg_tools::run::run(cmd, Duration::from_secs(120)).expect("vspipe ran");
    let _ = std::fs::remove_file(&path);
    assert!(out.success(), "{}", out.stderr);
    Some(
        out.stderr
            .lines()
            .filter_map(|l| l.strip_prefix("CHANGE "))
            .map(|l| l.split(' ').nth(1).unwrap().parse().unwrap())
            .collect(),
    )
}

/// A grey 320x240 4:2:2 16-bit frame, the format the stage sees, with a
/// `w` x `h` patch of `level` (8-bit) at (`x`, `y`). Sizes even, for 4:2:2.
const FRAME: &str = "\
def frame(x, y, w, h, level):
    base = core.std.BlankClip(width=320, height=240, format=vs.YUV422P16, color=[110*256, 128*256, 128*256], length=1)
    patch = core.std.BlankClip(width=w, height=h, format=vs.YUV422P16, color=[level*256, 128*256, 128*256], length=1)
    band = core.std.Crop(base, top=y, bottom=240-y-h)
    row = [core.std.Crop(band, right=320-x)] if x > 0 else []
    row += [patch]
    if x + w < 320:
        row += [core.std.Crop(band, left=x+w)]
    band = core.std.StackHorizontal(row)
    parts = [core.std.Crop(base, bottom=240-y)] if y > 0 else []
    parts += [band]
    if y + h < 240:
        parts += [core.std.Crop(base, top=y+h)]
    return core.std.StackVertical(parts)
";

fn assert_untouched(c: &[f64], what: &str) {
    assert_eq!(c.len(), 8, "{what}");
    for (n, v) in c.iter().enumerate() {
        assert!(*v < 0.5, "{what}: frame {n} changed by {v}: {c:?}");
    }
}

#[test]
fn a_streak_in_a_still_picture_is_removed() {
    // Eight still frames; frame 4 has a bright streak 120 wide and 4 high,
    // the shape a tape dropout has, that the others do not.
    let body = format!(
        "{FRAME}\nstill = frame(100, 100, 60, 40, 110)\nhit = frame(100, 100, 120, 4, 235)\n\
         clip = still * 4 + hit + still * 3\n"
    );
    let Some(c) = changes("streak", &body) else { return };
    assert_eq!(c.len(), 8);
    // The streak frame is mended back to grey: a change of the full 125.
    assert!(c[4] > 120.0, "streak left in place: {c:?}");
    for (n, v) in c.iter().enumerate().filter(|(n, _)| *n != 4) {
        assert!(*v < 0.5, "still frame {n} changed by {v}: {c:?}");
    }
}

#[test]
fn a_bar_sliding_across_the_frame_comes_out_untouched() {
    // A bright bar moving 30 pixels a frame: the median smeared it into a
    // ghost either side; nothing here may change at all.
    let body = format!(
        "{FRAME}\nclip = frame(10, 100, 60, 40, 220)\n\
         for n in range(1, 8):\n    clip = clip + frame(10 + 30 * n, 100, 60, 40, 220)\n"
    );
    let Some(c) = changes("motion", &body) else { return };
    assert_untouched(&c, "a wide moving bar");
}

#[test]
fn a_thin_pole_crossing_the_frame_comes_out_untouched() {
    // A dark pole 4 wide and 160 high, moving 12 pixels a frame, as a lamp
    // post does across a pan. The frames either side are background exactly
    // where it is, which is the case that carved holes in the parade.
    let body = format!(
        "{FRAME}\nclip = frame(20, 40, 4, 160, 20)\n\
         for n in range(1, 8):\n    clip = clip + frame(20 + 12 * n, 40, 4, 160, 20)\n"
    );
    let Some(c) = changes("pole", &body) else { return };
    assert_untouched(&c, "a thin moving pole");
}

#[test]
fn a_photographers_flash_is_kept() {
    // One frame of a still picture lit up over a large area, as a camera
    // flash at a wedding does. The frames either side agree everywhere, and
    // a filter that only asks "is it new in this frame?" erases the flash.
    let body = format!(
        "{FRAME}\nstill = frame(40, 40, 200, 140, 110)\nflash = frame(40, 40, 200, 140, 230)\n\
         clip = still * 4 + flash + still * 3\n"
    );
    let Some(c) = changes("flash", &body) else { return };
    assert_untouched(&c, "a camera flash");
}

#[test]
fn a_patch_that_only_differs_from_the_neighbouring_frames_is_kept() {
    // Film frames an eighteenth of a second apart differ in places while
    // agreeing with each other. A patch brighter than both neighbours but
    // like the rows above and below it is picture, not a dropout line.
    let body = format!(
        "{FRAME}\nlow = frame(100, 100, 40, 6, 60)\nhigh = frame(100, 100, 40, 6, 100)\n\
         base = core.std.BlankClip(width=320, height=240, format=vs.YUV422P16, color=[100*256, 128*256, 128*256], length=1)\n\
         clip = low * 4 + base + low * 3\n"
    );
    let Some(c) = changes("patch", &body) else { return };
    assert_untouched(&c, "a patch matching its own rows");
}
