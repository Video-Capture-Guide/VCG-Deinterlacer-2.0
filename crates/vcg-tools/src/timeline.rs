//! One clock for the picture and the sound of a tape.
//!
//! An HDV or AVCHD capture is a transport stream, and its clock jumps wherever
//! the camera started a new recording. The jumps have to be closed up. Doing
//! that separately for the picture and the sound is what put long tapes out of
//! sync: the two do not stop and start at the same instant (the picture has to
//! wait for a whole frame it can decode), so closing each one up against its
//! own last packet lost a slightly different amount every time, and the error
//! added up recording after recording.
//!
//! So the jumps are found once, from the packet times of both streams, and
//! each recording is moved as a block. The script gets the picture's places
//! and ffmpeg gets the sound's shifts, from the same map.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use vcg_core::vpy::PictureRun;

use crate::paths::ToolPaths;

/// A forward step longer than this is a new recording, not lost tape.
const CLOCK_BREAK: f64 = 10.0;
/// Steps smaller than this, either way, are ordinary jitter and reordering.
const JITTER: f64 = 0.5;
/// How far apart in the file's clock picture and sound can be read while
/// still belonging to the same moment.
const INTERLEAVE: f64 = 2.0;
/// A recording with fewer packets than this is a damaged timestamp.
const MIN_PACKETS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Packet {
    pub video: bool,
    pub pts: Option<f64>,
    pub dts: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Timeline {
    /// Where the pictures go, in output frames at the source rate.
    pub pictures: Vec<PictureRun>,
    /// Each recording's first picture, and its time in the file in ms.
    pub starts: Vec<(usize, f64)>,
    /// From this sound packet on, add this many seconds to its time.
    pub sound: Vec<(usize, f64)>,
    pub recordings: usize,
    /// Frames held because the tape lost picture there.
    pub held: usize,
    pub frames: usize,
    pub seconds: f64,
}

/// Work out the map from the packets, in file order.
pub fn build(packets: &[Packet], fps: f64) -> Option<Timeline> {
    if fps <= 0.0 {
        return None;
    }
    let period = 1.0 / fps;

    // Which recording each packet belongs to.
    let mut recording = Vec::with_capacity(packets.len());
    let mut count = 0usize;
    // Per stream (sound, picture): its recording, and its last time.
    let mut now: [Option<(usize, f64)>; 2] = [None, None];
    for p in packets {
        let (me, other) = (usize::from(p.video), usize::from(!p.video));
        let Some(t) = p.dts.or(p.pts) else {
            recording.push(now[me].map(|(r, _)| r));
            continue;
        };
        let near_other = now[other].filter(|(_, last)| (t - last).abs() < INTERLEAVE);
        let r = match now[me] {
            Some((r, last)) if (t - last).abs() <= JITTER => r,
            // The clock moved. If the other stream is already there, or never
            // left, this is the same recording as it is reading.
            Some((r, last)) => match near_other {
                Some((o, _)) => o,
                None if t > last && t - last <= CLOCK_BREAK => r,
                None => {
                    count += 1;
                    count - 1
                }
            },
            None => match now[other] {
                Some((o, last)) if (t - last).abs() <= CLOCK_BREAK => o,
                _ => {
                    count += 1;
                    count - 1
                }
            },
        };
        now[me] = Some((r, t));
        recording.push(Some(r));
    }

    // How long each recording is, over both streams together.
    let mut size = vec![0usize; count];
    let mut span = vec![(f64::INFINITY, f64::NEG_INFINITY); count];
    for (p, r) in packets.iter().zip(&recording) {
        if let (Some(r), Some(t)) = (*r, p.pts.or(p.dts)) {
            size[r] += 1;
            span[r].0 = span[r].0.min(t);
            span[r].1 = span[r].1.max(t + if p.video { period } else { 0.0 });
        }
    }
    // Lay them end to end.
    let mut shift = vec![None; count];
    let mut end = 0.0;
    for r in 0..count {
        if size[r] >= MIN_PACKETS {
            shift[r] = Some(end - span[r].0);
            end += span[r].1 - span[r].0;
        }
    }
    let begins: Vec<(f64, f64)> =
        shift.iter().zip(&span).filter_map(|(s, (from, _))| s.map(|s| (from + s, s))).collect();
    let recordings = shift.iter().flatten().count();
    let shift_of = |r: Option<usize>| r.and_then(|r| shift[r]);

    let mut times: Vec<f64> = Vec::new();
    let mut sound: Vec<(usize, f64)> = Vec::new();
    let mut sound_packets = 0usize;
    for (p, r) in packets.iter().zip(&recording) {
        if p.video {
            match (shift_of(*r), p.pts.or(p.dts)) {
                (Some(s), Some(t)) => times.push(t + s),
                // A damaged time still has a picture: next after the last.
                _ => times.push(times.last().map_or(0.0, |t| t + period)),
            }
        } else {
            if let Some(s) = shift_of(*r)
                && sound.last().is_none_or(|(_, last)| *last != s)
            {
                sound.push((sound_packets, s));
            }
            sound_packets += 1;
        }
    }
    times.sort_by(f64::total_cmp);
    // An AVCHD frame can be stored as two fields, a packet each, half a frame
    // apart. The loader returns one picture for the pair.
    let mut frames: Vec<f64> = Vec::with_capacity(times.len());
    for t in times {
        if frames.last().is_none_or(|l| t - l > 0.6 * period) {
            frames.push(t);
        }
    }

    let mut starts: Vec<(usize, f64)> = Vec::new();
    for (k, (begin, shift)) in begins.iter().enumerate() {
        let i = frames.partition_point(|t| *t < begin - 0.5 * period);
        let end = begins.get(k + 1).map_or(f64::INFINITY, |b| b.0 - 0.5 * period);
        if let Some(t) = frames.get(i).filter(|t| **t < end) {
            starts.push((i, (t - shift) * 1000.0));
        }
    }

    let mut pictures: Vec<PictureRun> = Vec::new();
    let mut next = 0usize;
    let mut held = 0usize;
    for t in &frames {
        let at = t * fps;
        // Follow on from the last picture unless the clock says a frame is
        // really missing, so timestamps rounded either side of a half do not
        // hold a frame that was never lost.
        let slot = if at - next as f64 > 0.75 { at.round() as usize } else { next };
        held += slot - next;
        match pictures.last_mut() {
            Some(run) if slot == next => run.count += 1,
            _ => pictures.push(PictureRun { slot, count: 1 }),
        }
        next = slot + 1;
    }
    if next < 2 {
        return None;
    }
    Some(Timeline {
        pictures,
        starts,
        sound,
        recordings,
        held,
        frames: next,
        seconds: next as f64 * period,
    })
}

impl Timeline {
    /// The input bitstream filter that moves the sound packets.
    pub fn sound_filter(&self) -> Option<String> {
        let mut last = 0.0;
        let mut terms = Vec::new();
        for (from, shift) in &self.sound {
            // Over TB because the unit is the container's: 90 kHz in a
            // transport stream, a millisecond in MKV.
            let step = shift - last;
            last = *shift;
            terms.push(format!("{step:.6}/TB*gte(N\\,{from})"));
        }
        (!terms.is_empty()).then(|| format!("setts=ts=TS+{}", sum(&terms)))
    }

    /// One line for the export log.
    pub fn summary(&self) -> String {
        format!(
            "shared clock: {} recording(s), {} frame(s) held across lost picture, \
             {} frames ({:.2} s) at the source rate",
            self.recordings, self.held, self.frames, self.seconds
        )
    }
}

/// Add up `terms` in pairs of pairs. ffmpeg limits how deep an expression can
/// go, and a plain `a+b+c+…` is as deep as it is long: a tape with a thousand
/// recordings was refused.
fn sum(terms: &[String]) -> String {
    match terms {
        [] => "0".into(),
        [one] => format!("({one})"),
        _ => {
            let (a, b) = terms.split_at(terms.len() / 2);
            format!("({}+{})", sum(a), sum(b))
        }
    }
}

/// Parse `ffprobe -show_entries packet=codec_type,stream_index,pts_time,dts_time`.
///
/// Only the first picture and first sound stream count: the ones exported.
fn parse(csv: &str) -> Vec<Packet> {
    let mut first: [Option<&str>; 2] = [None, None];
    csv.lines()
        .filter_map(|l| {
            let mut f = l.trim().split(',');
            let video = match f.next()? {
                "video" => true,
                "audio" => false,
                _ => return None,
            };
            let index = f.next()?;
            if *first[usize::from(video)].get_or_insert(index) != index {
                return None;
            }
            let mut time = || f.next().and_then(|t| t.parse().ok());
            Some(Packet { video, pts: time(), dts: time() })
        })
        .collect()
}

/// Read every packet's time from `file` and work out its map.
///
/// Reads the whole file once. That is a minute or so on a full tape, against
/// the hours the export takes.
pub fn read(
    tools: &ToolPaths,
    file: &Path,
    fps: f64,
    stop: &AtomicBool,
) -> Result<Timeline, String> {
    let ffprobe = tools.ffprobe_path().ok_or("ffprobe was not found")?;
    let mut cmd = crate::run::command(ffprobe);
    cmd.args(["-v", "error", "-show_entries"]);
    cmd.arg("packet=codec_type,stream_index,pts_time,dts_time");
    cmd.args(["-of", "csv=p=0"]);
    cmd.arg(file);
    let out = crate::run::run_until_stopped(cmd, stop).map_err(|e| e.to_string())?;
    if stop.load(Ordering::Relaxed) {
        return Err("stopped".into());
    }
    if !out.success() {
        return Err(format!("ffprobe could not read the packet times: {}", out.stderr.trim()));
    }
    build(&parse(&out.stdout), fps).ok_or_else(|| "the file has no usable packet times".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FPS: f64 = 30_000.0 / 1001.0;

    /// A recording: picture from `v.0` to `v.1`, sound from `a.0` to `a.1`,
    /// interleaved by time.
    fn recording(v: (f64, f64), a: (f64, f64)) -> Vec<Packet> {
        let mut out = Vec::new();
        for (video, (from, to), step) in [(true, v, 1.0 / FPS), (false, a, 0.024)] {
            let n = ((to - from) / step).round() as usize;
            out.extend((0..n).map(|i| {
                let t = Some(from + i as f64 * step);
                Packet { video, pts: t, dts: t }
            }));
        }
        out.sort_by(|x, y| x.pts.unwrap().total_cmp(&y.pts.unwrap()));
        out
    }

    /// Sound shift in force at the end, and the picture's, for the last recording.
    fn last_shifts(packets: &[Packet], t: &Timeline) -> (f64, f64) {
        let last = packets.iter().rfind(|p| p.video).unwrap().pts.unwrap();
        ((t.frames - 1) as f64 / FPS - last, t.sound.last().unwrap().1)
    }

    /// The bug: picture and sound restart at different moments in each new
    /// recording, and the difference must not add up.
    #[test]
    fn ragged_joins_do_not_add_up() {
        for jump in [70.0, 0.0] {
            let mut packets = Vec::new();
            for i in 0..12 {
                let at = 1.0 + f64::from(i) * jump;
                packets.extend(recording((at + 0.3, at + 8.0), (at, at + 7.8)));
            }
            let t = build(&packets, FPS).unwrap();
            assert_eq!(t.recordings, 12, "jump {jump}");
            let (picture, sound) = last_shifts(&packets, &t);
            assert!((picture - sound).abs() < 0.04, "jump {jump}: {picture} against {sound}");
        }
    }

    #[test]
    fn a_dropout_is_held_even_when_only_the_picture_is_lost() {
        // Fifteen seconds of picture gone, longer than a clock break, while
        // the sound ran on: the tape's clock never moved.
        let mut packets = recording((1.0, 10.0), (1.0, 40.0));
        packets.extend(recording((25.0, 40.0), (1.0, 1.0)));
        packets.sort_by(|x, y| x.pts.unwrap().total_cmp(&y.pts.unwrap()));
        let t = build(&packets, FPS).unwrap();
        assert_eq!(t.recordings, 1);
        assert!((t.seconds - 39.0).abs() < 0.1, "{}", t.seconds);
        assert_eq!(t.sound.len(), 1);
    }

    #[test]
    fn a_clean_tape_is_one_run_and_a_field_pair_is_one_picture() {
        let clean = recording((1.0, 9.0), (1.0, 9.0));
        let t = build(&clean, FPS).unwrap();
        assert_eq!((t.pictures.len(), t.held, t.recordings), (1, 0, 1));

        let mut fields = Vec::new();
        for p in &clean {
            fields.push(*p);
            if p.video {
                let half = p.pts.map(|t| t + 0.5 / FPS);
                fields.push(Packet { video: true, pts: half, dts: half });
            }
        }
        assert_eq!(build(&fields, FPS).unwrap().pictures, t.pictures);
    }

    #[test]
    fn one_damaged_time_is_not_a_recording() {
        let mut packets = recording((1.0, 9.0), (1.0, 9.0));
        let i = packets.iter().position(|p| p.video && p.pts > Some(5.0)).unwrap();
        packets[i].pts = Some(50_000.0);
        packets[i].dts = Some(50_000.0);
        let t = build(&packets, FPS).unwrap();
        assert_eq!(t.recordings, 1);
        assert!((t.seconds - 8.0).abs() < 0.1, "{}", t.seconds);
    }

    /// The bundled ffmpeg has to accept the filter for any tape.
    #[test]
    fn ffmpeg_takes_a_filter_for_two_thousand_recordings() {
        let deps: std::path::PathBuf =
            [env!("CARGO_MANIFEST_DIR"), "..", "..", "..", "_deps"].iter().collect();
        let tools = ToolPaths::discover(Some(&deps));
        let Some(ffmpeg) = tools.ffmpeg_path() else { return };
        // Every shift cancels the one before, bar the last: half a second.
        let mut t = build(&recording((1.0, 9.0), (1.0, 9.0)), FPS).unwrap();
        t.sound = (0..2001).map(|i| (i / 10, if i % 2 == 0 { 0.5 } else { -3.0 })).collect();
        let base = std::env::temp_dir().join(format!("vcg-filter-{}", std::process::id()));
        let (wav, txt) = (base.with_extension("wav"), base.with_extension("txt"));
        std::fs::write(&txt, t.sound_filter().unwrap()).unwrap();
        let ff = |args: &[&str]| {
            let mut cmd = crate::run::command(ffmpeg);
            cmd.args(["-hide_banner", "-loglevel", "error", "-y"]).args(args);
            let out = crate::run::run(cmd, std::time::Duration::from_secs(60)).unwrap();
            assert!(out.success(), "{}", out.stderr.chars().take(300).collect::<String>());
            out.stdout
        };
        let (w, f) = (wav.display().to_string(), txt.display().to_string());
        ff(&["-f", "lavfi", "-i", "sine=d=20", &w]);
        let last = ff(&["-copyts", "-/bsf:a:0", &f, "-i", &w, "-c", "copy", "-f", "framecrc", "-"]);
        let plain = ff(&["-copyts", "-i", &w, "-c", "copy", "-f", "framecrc", "-"]);
        let time = |s: &str| -> f64 {
            s.lines().last().unwrap().split(',').nth(2).unwrap().trim().parse().unwrap()
        };
        assert_eq!(time(&last) - time(&plain), 22_050.0);
        let _ = (std::fs::remove_file(wav), std::fs::remove_file(txt));
    }

    #[test]
    fn reads_ffprobes_lines() {
        let p = parse("video,0,1.5,1.4\naudio,1,1.2,1.2\naudio,2,9,9\ndata,3,1,1\nvideo,0,N/A,N/A\n");
        assert_eq!(p.len(), 3);
        assert_eq!(p[0], Packet { video: true, pts: Some(1.5), dts: Some(1.4) });
        assert_eq!(p[2].pts, None);
    }
}
