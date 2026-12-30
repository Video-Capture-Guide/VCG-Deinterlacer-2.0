# VCG Deinterlacer

A Windows app for deinterlacing VHS, Hi8, MiniDV and other videotape captures
with QTGMC, the highest-quality software deinterlacer there is.

It measures your capture, tells you what it found and what it recommends doing
about it, and writes an archival master. Every recommendation can be
overridden, and every number behind one can be read.

![The workflow](crates/vcg-gui/assets/front-graphic.png)

## What it is for

A tape capture is not a finished file. The frames are interlaced, so they have
to be rebuilt into progressive ones. The capture card digitised more than the
picture, so there are black bars and a torn band at the bottom to remove. The
pixels are not square. The levels are often outside legal range, the colour
drifts, and the tape brought noise with it.

This tool does the structural work properly — once — so that what you keep is a
master you can edit, grade or archive from, rather than something you will want
to redo.

## What you can feed it

The drop zone names the formats a tape capture actually arrives as:

**AVI** · **MPG** · **MKV** · **MTS** · **DV** · **VOB**

That list is a hint, not a gate. The file picker also offers **MP4**, **MOV**,
**M2TS**, **M2T** (HDV), **MOD** and **WMV**, and a dragged file is not filtered at all, so
anything FFmpeg and VapourSynth can open will open — including a genuinely
interlaced MP4 off a DVR.

MP4 and MOV are left off the hint deliberately. They are delivery formats, and
they are this app's own output, so advertising them as inputs invites a
finished export being fed back in and deinterlaced a second time.

### Tapes with dropouts stay in sync

A dropout on a tape can lose a moment of picture while the sound carries on.
Every frame is placed at the time its timestamp gives, so the last good frame
is held across a dropout and the picture stays with the sound for the rest of
the tape. A gap in the sound alone is kept as silence for the same reason. A
jump in the clock of more than ten seconds, such as a second recording on the
same tape, is closed up in both picture and sound.

This fixes a bug a user reported in HDV and AVCHD exports: the first part of
a tape was in sync and the rest was not, and long tapes were affected most.
DVDs are unchanged, because their timestamps restart and jump.

## The three modes

You choose the mode when you pick the file, because it decides which
measurements are even worth taking.

| Mode | What it does |
|---|---|
| **Just deinterlace** | Deinterlace, fix field order, crop the blanking, square the pixels, tag the colour. Nothing else is touched. |
| **Deinterlace + auto-fix** | The above, plus whatever the analysis recommends — denoising, dehalo, levels, colour. |
| **Full control** | The above, with eleven settings pages so you decide every filter yourself. |

**Just deinterlace** exists for people producing a master to grade elsewhere —
in DaVinci Resolve, or Topaz — who want the structural work done and nothing
else altered. It is enforced by test, not by convention: a run in that mode
cannot enable a single optional filter, including when you explore in Full
control first and then switch back down.

It is also much faster to analyse. Noise, halos, colour cast and chroma
bleeding are most of the analysis time, and nothing in Just deinterlace acts on
them, so those probes are skipped — about 2 seconds instead of 13 on a short
file, and proportionally more on a long tape.

## What it measures

Everything below is measured from your actual file, with the figures shown
beside each verdict:

- **Scan type** — interlaced video, film that was telecined and should be
  inverse-telecined instead, or a home movie filmed off a projector that
  should be rebuilt at the projector's speed. Telecine is one possible answer,
  not the question.
- **Field order** — the single most consequential fact about an interlaced
  file. Fed the wrong one, QTGMC interpolates each field against the neighbour
  on the wrong side of it in time, and the result looks worse than the source.
  Most tape captures declare nothing, so it is measured from the picture.
- **Frame edges** — see automatic cropping, below.
- **Levels** — whether luma falls outside the legal 16-235 range.
- **Colour** — a consistent cast in U or V, and overall saturation.
- **Noise** — how much, and therefore how much denoising (if any) to suggest.
- **Edge halos** — oversharpening baked in by the deck or the capture chain.
  Reported on analog tape too, but only removed on DV, DVD and HD; see below.
- **Chroma bleeding** — colour smeared horizontally past its edges.
- **Audio** — how many real channels there are, so a mono recording captured as
  dual-mono, or one with a dead channel, is not silently carried through.

A measurement the app does not trust — too few usable frames, say — is never
acted on automatically, and says so.

## Automatic cropping

This is the part people are most surprised by.

Other tools offer fixed presets: BT.601 crops 8 columns from each side whatever
the file looks like. A real capture card does not oblige. The horizontal
blanking it digitises lands wherever the timing of that particular card, tape
and deck put it, so the black margin is routinely wider on one side than the
other. On one capture measured here it was 14 columns on *both* sides, which
means the 8-column preset leaves blanking inside the picture.

So the crop is measured off your own frames. Three different things sit at the
edge of a tape capture, and each gets its own test:

1. **Blanking** — flat and near-black. Brightness alone cannot find it, because
   a night scene is also near-black. What separates blanking is that it carries
   no *detail*, so a line counts only when it is both dark relative to the
   picture and flat relative to the picture.
2. **The analog edge ramp** — past the blanking, the picture does not begin
   abruptly; it ramps up over a few columns of dim, smeared video. A brightness
   threshold run across this eats into genuinely dark content. What separates a
   ramp is that it *climbs steadily inward*.
3. **The head-switching band** — the torn band in the last few lines of a VHS
   frame. It is not dark, so neither test above sees it. It is found instead by
   how unlike the line above each line is, in luma and especially in chroma:
   the band is torn out of sequence with the picture and its chroma phase is
   wrecked.

The result is a recommendation, shown with its numbers, on a page where you can
nudge each edge and watch the preview. Presets and a manual crop are still
there if you would rather set it yourself.

Blanking and head-switching are always small. A dark band wider than 5% of
the frame is the programme's own letterbox or windowbox, often with subtitles
in it, and is left alone.

DV defaults to no crop, because DV uses all 720 samples as active picture.

## Deinterlacing

QTGMC runs at a deliberately **least-destructive** profile. Its only job here is
to rebuild the fields faithfully — not to clean, sharpen or stabilise, which are
separate, optional, visible steps.

| Setting | Value | Why |
|---|---|---|
| `Preset` | `Slower` | Quality baseline; higher presets give negligible visible gain |
| `TR2` | `1` | Light final temporal smoothing — the default of 2 acts as mild denoising |
| `SourceMatch` | `3` | Corrects the output back toward the original fields: the highest-fidelity mode |
| `Lossless` | `2` | Puts the real source fields back after resharpening |
| `Sharpness` | `0.1` | Effectively off; sharpening is not the deinterlacer's job |
| `Sbb` | `0` | No sharpness-limiting backblend |
| `MatchPreset` | `slow` | Accuracy for the source-match stage |
| `NoiseProcess` | `0` | QTGMC does no denoising at all |

That is **Slower, SourceMatch 3**, the default. The Check video page also offers
**Medium, SourceMatch 1, SubPel 2** for when time matters. It changes `Preset`
to `Medium` and `SourceMatch` to `1`, adds `SubPel=2`, and leaves `MatchPreset`
to the preset. Measured against known progressive frames from two standard-definition clips, it took
about 40% of Slower's deinterlacing processor time and scored about the same. A
whole HD export to H.264 took about 40% less time.

Output is **double-rate**: 50 or 59.94 progressive frames a second, one per
field, so no motion is thrown away. A film transfer is the exception — it is
not deinterlaced at all, and comes out at the film's own rate. See below.

Two QTGMC implementations ship, and you can pick either:

- **havsfunc** — `havsfunc.QTGMC`, the long-standing reference implementation.
- **vs-jetpack** — `vsdeinterlace.QTempGaussMC`, the modern rewrite.

Both are driven from the default profile above (vs-jetpack has no Medium
version), so the choice is between the two
libraries rather than between two sets of settings. Measured here they take
about the same time, and the rewrite carries slightly less fine vertical
detail. Neither benefits from a faster GPU, because the motion estimation
underneath QTGMC is CPU-only.

### Film transfers (3:2 pulldown)

Material shot on film and transferred to NTSC tape carries 3:2 pulldown: four
film frames spread over five video frames, two of them holding fields from two
different film frames. Deinterlacing that would be the wrong operation — those
fields are not a moment apart, they are whole film frames taken to pieces.

The scan reads the picture itself at several points across the whole running
time rather than the opening seconds, so a studio logo rendered at the video
rate cannot make a film transfer read as video. When it finds the pattern, the
original frames are put back together with `vivtc.VFM` and the native 23.976fps
restored. A PAL 2:2 transfer is paired back the same way and stays at 25fps,
with no decimation — there are no duplicate frames to drop.

**A film transfer is rarely film all the way through.** Titles, credits,
effects shots and concert inserts are routinely finished at the video rate and
cut into the same tape, and a scene change can land mid-cadence. Every frame
the field match cannot rebuild is deinterlaced on its own, before the duplicate
frames are dropped, so a part-film tape comes out whole rather than with
combing left in the video-sourced scenes. Only the flagged frames pay the cost.

**And you can overrule it.** Film or video is a measurement with a confidence
attached, not a certainty: a film transfer where every scene is busy can read
as video, and a mostly-static interlaced tape can read as film. The Check video
page asks "What kind of recording is this?", shows which the scan decided —
video camera, film transfer or home movie — and lets you change it, including
when it found nothing, behind an "Override detection" link.

### Home movies (8 mm and Super 8)

A home movie that reached tape by pointing a camcorder at a projected picture
carries no pulldown at all. The projector ran at its own speed — 18 frames a
second for Super 8, 16 for Regular 8, 24 for sound film — with no relation to
the field rate, so each film frame landed on three or four fields, and
wherever the projector changed frames during a field's exposure that field is
a blend of two film frames. Deinterlaced as video the result holds every frame
for three or four and smears at each change; treated as 3:2 it pairs fields
that never shared a film frame and then drops one frame in five of an 18 fps
picture. On a reel with enough still shots the repeated fields can even cross
the 3:2 bar and be mis-read as a telecine.

What such a transfer does have is a rhythm. In the same windows the pulldown
scan reads, every field is bobbed and its difference from the field before is
measured; the picture changes come at a steady period — 3.33 fields for 18 fps
on NTSC — and a periodogram over the change train finds that period however
many quiet changes a slow scene hides. A coherent beat at a projector speed in
a majority of windows outranks the pulldown reading. The repair is `QTGMC`
double-rate, then havsfunc's sRestore to keep one clean field per film frame
and drop the repeats and the blends.

sRestore is not simply called on the picture. It only works when it is given
the fields strictly in order, and current VapourSynth no longer guarantees
that — called directly it quietly degrades to plain decimation, dropping real
frames and keeping blends. So its choices are made first: the tape is read
once from start to end, in order, on a cheap bob of the captured fields, and
the export then takes the chosen fields from the QTGMC output by lookup. That
adds one read of the tape before the first frame appears ("Finding the film
frames…").

The film is rebuilt at the speed the projector actually ran at, which is
rarely its nameplate speed: reels measured here ran at 18.6 to 19.0 against a
nominal 18. Rebuilt at exactly 18, such a reel loses a real frame every second
or two. Measured on 20 seconds of a Super 8 transfer running at 18.66: every
one of 203 film frames kept, none repeated, no blends.

The Check video page shows the measured speed and lets you type another. It
also asks what frame rate to write the file at:

- **The measured rate** (18.61 fps, say) — every film frame once, same length
  as the tape, sound in step. The default.
- **29.97 fps** (25 on PAL) — the same frames, each held for one or two video
  frames. Same length, sound in step, and ready for a standard editing
  timeline.
- **The nominal rate** (exactly 18) — the film at the speed it was shot at.
  The file runs a few percent longer or shorter than the tape and the sound is
  stretched to match, so this is for reels with no sound worth keeping.

The nominal speed is 18 unless the scan measured 16, and 16, 18 and 24 can all
be set by hand. A Regular 8 reel the projector ran at 18 was recorded 12% fast
on the tape; that is baked in, and the true pace is restored by slowing the
finished file in an editor rather than by choosing 16 here, which would drop
one real frame in nine.

## Optional corrections and enhancements

In Full control each of these is a page of its own, with a before/after
preview:

**Trim** · **Levels** · **Colour tint** · **Noise** · **Halos** ·
**Colour bleeding** · **Upscale** · **Audio** · **Watermark** · **Dithering** ·
**Film grain**

Every before/after preview is the finished video at the moment you choose,
cropped as you chose, with all your other filters applied: Before leaves out
only that page's setting.

Trim cuts the leader and the tail off a capture. Drag the two ends of the bar
to get close, then step the playhead with the left and right arrow keys — one
frame a press, one second with Shift held — and set the start or the end
where it stands.

A note on denoising, since it is the one most often asked about: QTGMC performs
none. When the Noise step is enabled it runs *after* the deinterlacer, on the
progressive frames. BM3D is the tool, and the script picks the fastest build
present on your machine — CUDA on an NVIDIA card, otherwise an AVX2 build about
four times quicker than the original, then the original, then KNLMeansCL, then
SMDegrain. Luma and chroma are both denoised, in two passes: luma with a
temporal radius, chroma spatially only, at half again the luma strength.
Chroma noise is a first-class VHS defect — colour is recorded as a
"colour-under" subcarrier down at 629 kHz, and it arrives soft *and* noisy.
Those are independent facts, and the softness is a reason to filter chroma
harder rather than leave it alone: there is little detail there to lose. The
chroma pass skips temporal matching, which is what smears colour.

**Analog tape is treated as its own kind of source.** A VHS, Video8 or Hi8
capture through a capture card is noisier than DV, DVD or HD, and gets
different choices:

- **Heavy denoising is offered on analog tape only.** On DV, DVD and HD it
  removed no more noise than Moderate and cost more of the picture; on Video8
  it took out about a third of the noise against a quarter for Moderate.
- **Light noise is suggested sooner on tape**, at a lower measured noise level,
  because a moderate pass there removes about 30% of the noise for 1-3% of the
  detail.
- **Halo removal is not offered on analog tape.** Tape halos are narrow bright
  rims hard against the edge, exactly the pixels a dehaloer has to protect to
  keep the edge itself. Measured on a Video8 tape, no setting removed more than
  a few percent of them, and the one filter that did more softened the picture
  and left a dark outline in place of the bright one. The Check video page
  still reports the outlines, and says why they are left alone.

Dropout removal mends only real tape dropouts: a short, wide streak that
flashes against both the frames either side, in a part of the picture that is
not moving. Moving edges are left alone, so a pan or a parade does not pick
up double outlines.

## Output formats

Figures measured on two SD captures at 640x480 double-rate.

| | Codec | Bit rate | Per hour | Use it for |
|---|---|---|---|---|
| **Best for editing** | ProRes 422 HQ, 10-bit 4:2:2, in .mov | 103-110 Mbps | about 50 GB | An edit master. What editing software expects, and fast to scrub. Visually lossless, but a DCT codec. LT and 422 are smaller choices; see below. |
| **Highest quality** | FFV1 version 3, 8-bit 4:2:2, in .mkv | 71-83 Mbps | about 35 GB | Keeping. Mathematically lossless, and the archival community's choice. Smaller than ProRes HQ, which surprises people. |
| **Best for sharing** | H.264 High, 8-bit 4:2:0, in .mp4, x264 at CRF 18 | 2.7-3.3 Mbps | about 1.5 GB | Sending to someone. Plays anywhere; gives up the most. |

**All three formats are dithered on the way out.** The pipeline processes at
16-bit whatever the source was, so the deinterlacer and the filters have
precision to work in. Writing the file reduces that to the codec's depth — 10
bits for ProRes, 8 for FFV1 and H.264 — and error diffusion spreads the
rounding error so that a smooth gradient does not come out as visible bands.
The 8-bit formats discard more and need it most, but it applies to ProRes as
well. Ordered dithering, or none at all, are options on the Dithering page.

ProRes comes in three sizes, chosen on the Export page: **HQ** (about 50 GB
an hour), **422**, and **LT** (about 23 GB an hour). Measured on Hi8 captures,
LT stays at 44-46 dB against the source, which is plenty for a family archive.

H.264 can be encoded on the **graphics card** (NVIDIA, Intel or AMD) instead of
the processor. Choose it under H.264 on the Export page, which tries your card
with a test clip and says whether it works.

- **For:** exports take roughly 15 to 20% less time with QTGMC Slower, or about
  a quarter less with Medium. The gain is modest because
  QTGMC, the deinterlacer, is most of the work and runs only on the processor.
- **Against:** files are larger for the same quality. With an NVIDIA card, two SD
  clips came out the same size and an HD clip 2.3 times larger. Results vary by card.
- **Is it being used?** The progress page, the finished page and the log all name
  the card. If it cannot be used, the export runs on the processor and says why.
  In Task Manager, look at the GPU's **Video Encode** graph; a low figure there,
  with the processor near 100%, is normal.

Sound is carried through as uncompressed 16-bit PCM in the two master formats,
and re-encoded to AAC only for H.264.

A capture's sound often stops a fraction of a second before its picture does,
and something has to decide which of the two the file is as long as. The
picture decides: every frame you captured is kept, and a shortfall in the
sound becomes silence at the end. The reverse would quietly discard frames to
match — on one 58.66-second capture here, the last ten.

Colour is tagged rather than converted — BT.601 primaries, `smpte170m` for NTSC
or `bt470bg` for PAL. An HD camcorder file (AVCHD, HDV) is BT.709 already and
is tagged so. The one conversion is upscaling SD to HD: an HD-sized frame is
read as BT.709 by players, so in that case the pixels really are converted, and
the tags follow them.

Each format's page carries the full detail behind these summaries, including
the trade that actually matters between the two masters — FFV1 is lossless but
8-bit, where ProRes is 10-bit through a DCT.

## What travels with the file

### Say what the recording actually is

Before you export, you can tell the app what is on the tape, and it writes that
*into the finished video* rather than into a note beside it:

| | |
|---|---|
| **What's on it** | "Grandma Jones at the 1998 Christmas party" |
| **When** | `1998-12-25` — the date of the event, not the date you digitised it |
| **Where** | "Toronto, Canada" |

This is for anyone digitising a family archive. A box of unlabelled tapes
becomes a folder of unlabelled files unless somebody writes down what they
were, and the person who knows is the person doing the capture — not whoever
opens the folder in thirty years. Putting it in the file means it survives
copying, emailing, re-muxing and being moved between drives, and it shows up in
Windows Explorer, in MediaInfo, in a player's info panel, and in a search
across the drive. A sidecar text file does none of that past the first time
someone reorganises.

All three fields are optional, and anything left blank writes nothing. The date
accepts a bare year or a year and month, so somebody who knows only that it was
the summer of 1998 is not forced to invent a day.

Written as `title`, `creation_time` plus `date`, and `location` — including the
Apple-style location key, so that .mov and .mp4 files read it as well as .mkv.

### And what was done to it

A restored tape outlives the memory of how it was restored, so the settings go
with it three ways, kept separate from the description above — a search for
"Christmas 1998" should not have to wade through deinterlacer settings:

- **A one-line summary in the file's own metadata** — survives copying,
  emailing and re-muxing, and is readable in MediaInfo or ffprobe without this
  app.
- **A JSON sidecar** — the complete configuration, which is what to reach for
  when you want to treat the next tape from the same deck identically.
- **A log** — what the tools actually said, for when something looks wrong.

The generated VapourSynth script is saved too, so the render is reproducible by
hand.

All three are written from the same configuration the render used, so none of
them can describe a setting that was not applied.

## Installing

Download the release, unzip it anywhere, and run the exe.

On first run it fetches a 158 MiB support payload containing FFmpeg, a portable
VapourSynth with its plugins, and the deinterlacing and denoising libraries.
The download is checked against a byte count and a SHA-256 compiled into the
app, extracted to a staging directory, and only swapped into place once it is
complete and verified — so a failed update cannot leave you without a working
install. Nothing is installed into your system Python, and no shell is spawned
to do it.

Requires 64-bit Windows 10 or 11.

## Building from source

```sh
cargo run --release -p vcg-gui
```

Or `run.cmd`, which builds the release binary if it is missing and launches it.

```sh
cargo test                  # the full suite
cargo clippy --all-targets  # clean, and kept clean in CI
```

The payload can be managed on its own:

```sh
cargo run --release -p vcg-deps --bin vcg-deps -- status --deps <DIR>
cargo run --release -p vcg-deps --bin vcg-deps -- install --deps <DIR>
```

`status` exits non-zero when the payload is not ready, so it can gate a script.

There is also a command-line prober that runs the same analysis and prints what
it found:

```sh
cargo run --release -p vcg-tools --bin vcg-probe -- "path/to/tape.avi"
cargo run --release -p vcg-tools --bin vcg-probe -- --quick "path/to/tape.avi"
```

## Built on

[QTGMC / havsfunc](https://github.com/HomeOfVapourSynthEvolution/havsfunc) ·
[vs-jetpack](https://github.com/Jaded-Encoding-Thaumaturgy/vs-jetpack) ·
[VapourSynth](https://www.vapoursynth.com/) ·
[FFmpeg](https://ffmpeg.org/) ·
[BM3DCUDA](https://github.com/WolframRhodium/VapourSynth-BM3DCUDA) ·
[egui](https://github.com/emilk/egui)

---

By [VideoCaptureGuide](https://videocaptureguide.com/).
