## New in 2.0.12

**HDV tapes holding several recordings stay in sync.** A user reported that
sound still drifted on long HDV captures with 2.0.11. Where one recording ends
and another begins, the tape's clock jumps, and the picture and the sound were
each closed up by a slightly different amount, so every join added to the
error. Each join is now found once and applied to both.

**A second choice of QTGMC settings, for when time matters.** The Check video
page now names the default, **Slower, SourceMatch 3**, and offers **Medium,
SourceMatch 1, SubPel 2** beside it. An HD test export took about 40% less
time with Medium, and on two standard-definition clips the picture measured
about as close to the original. Try it on a short piece of your own tape first.
The default has not changed.

**H.264 can be encoded on the graphics card.** Choose it under H.264 on the
Export page, which tries your card and says whether it works. Exports take
roughly 15 to 20% less time, or about a quarter less with Medium. Files can be
larger: one HD test came out more than twice the size. QTGMC itself still runs
on the processor. The progress page, the finished page and the log name the
card that did the work, and if it cannot be used the export runs on the
processor and says why. Tested on an NVIDIA card; Intel and AMD cards are
supported but have not been tested.

**Fixes.** An export where FFmpeg stops with an error is now reported as
failed. The settings table on the About page lines up again.

## New in 2.0.11

**HDV and AVCHD tapes stay in sync across dropouts.** A user reported that
exports of long HDV tapes were in sync for the first part and then drifted.
When a dropout lost a moment of picture, the frames after it were moved up to
close the gap while the sound carried on, so everything after the dropout
played early. Each frame is now placed at the time its timestamp gives: the
last good frame is held across a dropout, and a gap in the sound alone is
kept as silence. A jump of more than ten seconds in the tape's clock, such as
a second recording on the same tape, is closed up in both picture and sound.
DVDs are unchanged.

**HDV files appear in the file picker.** `.m2t` files can now be chosen as
well as dragged in.

## New in 2.0.10

**Choose the size of a ProRes export.** ProRes was always HQ, about 50 GB an
hour. The Export page now offers LT (about 23 GB an hour), 422 and HQ.
Measured on Hi8 captures, LT stays at 44-46 dB against the source and is
plenty for a family archive.

**Analog tape is treated as its own kind of source.** VHS, Video8 and Hi8
captures get choices of their own; DV, DVD and HD keep theirs.

- Heavy denoising is offered on analog tape only. Elsewhere it removed no
  more noise than Moderate and cost more of the picture, so it is left off
  the Noise page there (a Heavy in an older settings file becomes Moderate).
- Noise on tape is flagged sooner, so tapes that were called clean but
  visibly were not now get a moderate clean-up.
- Halo removal is no longer offered on analog tape. Measured more closely,
  tape halos sit hard against the edge, where a dehaloer cannot reach them
  without softening the edge itself; no setting removed more than a few
  percent. The Check video page still reports them and says why they are
  left alone. This replaces the 2.0.9 note about Video8.

**Previews now show the moment and the crop you chose.** On double-rate
video, the Settings pages showed a moment at half the time you picked (a
different scene from the Check page), and none of them applied your crop.
Both are fixed. The Crop and Trim pictures are now deinterlaced too, so
moving things no longer show comb lines there.

**Dropout removal no longer touches moving picture.** It blended every moving
edge with the frames either side, giving double outlines on anything moving
and softening tapes that had no dropouts at all. It now mends only short,
wide streaks that flash against both neighbouring frames where nothing is
moving.

**Film transfers that open nearly still are recognised.** A telecined tape
whose repeated fields fell short of the detection bar was deinterlaced as
video even when its 3:2 rhythm had been found. The rhythm now counts, and
such tapes are inverse-telecined.

**Colour and levels.**

- Auto colour now takes away half of a measured colour cast rather than all
  of it, so warm indoor light stays warm instead of turning skin grey-blue.
- Levels: Stretch no longer pulls highlights down that were already bright,
  and the clamp to legal range now runs last, after resizing, upscaling and
  grain.
- HD camcorder exports (AVCHD, HDV) are tagged BT.709. They were tagged
  BT.601.

**Fixes.**

- DVD files exported a single frame and stopped. They now open with all
  their frames.
- AVCHD and HDV exports no longer leave an index file beside the source.
- Trims on 1080i footage were cut at twice the time picked. They are now cut
  where you set them, sound included.
- Letterboxed and windowboxed tapes had their black bands (and the subtitles
  in them) cropped off. Bands wider than 5% of the frame are now left alone.

## New in 2.0.9

**Film dirt removal for 8 mm and Super 8 home movies.** A new Film dirt step
in Full control takes off dust and specks that sit on one film frame and not
the frames either side of it, with Light, Normal and Strong settings. It
works on the rebuilt film frames, matches the brightness of flickering
frames before comparing them, leaves thin detail and lines running across the
picture (brick mortar, siding, rails) alone, and passes through any frame
that would need more than 5% replaced. Marks that stay put from frame to
frame, such as a scratch, are not touched. On a dusty reel, Normal repaired
about 0.05% of each frame. It is off unless you choose it.

**Silent film plays at its true speed by default.** For 16 and 18 fps film,
the finished file now runs at the film's own speed, so movement looks
natural; the file comes out slightly longer or shorter than the tape and
any sound is stretched to match. The Check video page explains the choice,
24 fps sound film keeps the tape's length, and a projector speed typed by
hand that is far from the measured one is flagged. A loaded settings file no
longer carries a hand-picked speed onto another tape.

**Dehalo was working on the wrong pixels, and now removes halos.** Its mask
pointed the repair at the edges and fine texture instead of the band beside
them, softening texture and leaving the halo. On a Video8 tape, Strong now
removes most of the white outline and leaves texture alone.

**The halo check measures the halo.** It looked in the wrong place and counted
leaves and twigs, so no dehalo setting ever changed its verdict. It now
measures the bright rim just past an edge between two even areas: a Video8
tape with obvious outlines reads Strong, MiniDV Moderate, and film, DVD and
HD camcorder files clean.

**Previews show every filter you have chosen.** Each settings page's After
picture is now the finished video at that moment, with all your filters in
the order the export applies them; Before is the same with only that page's
setting left out.

**Previews of large captures appear.** Every preview used to re-read the whole
file before showing a frame, which on a large capture took longer than a
preview is allowed, leaving the pages empty. The first preview of a video now
reads it once and keeps an index; the ones after it take seconds. While a
preview is being made, the picture says what it is doing, with a moving bar.

**Export page.** Add to queue and Export now look like buttons, and adding to
the queue takes you to the queue so you can see it has started.

**Fixes.** An export with Film dirt on a cropped picture came out all black
and reported success; both are fixed, and an export whose frames fail now
stops and says so.

## New in 2.0.8

**Exports of long captures could lose their sound, and now cannot.** Reading
the sound out of a capture means reading the whole file, and that step had a
45-second limit. On a large capture on a slow disk it ran out, and the export
carried on and wrote a video with no sound track, reporting that the source
had none. The limit is gone — the step runs until it finishes or you press
Stop — and if the sound of a tape that has some cannot be read, the export
now stops and says so instead of finishing silent. If you exported a long
capture with an earlier version, check that it has its sound.

**8 mm and Super 8 home movies: the frame rebuild now works as described.**
The step that picks one clean frame per film frame was not making any choices:
it needs the fields in order, VapourSynth no longer guarantees that, and the
result was plain decimation — real film frames dropped, others shown twice,
and blended frames kept. The choices are now made up front, in order, before
the export starts ("Finding the film frames…"), which adds one read of the
tape. On 20 seconds of a Super 8 transfer: 186 of 203 film frames kept with 9
repeats and 7 blends before; 203 of 203 with none now.

**Home movies are rebuilt at the speed the projector really ran at.**
Projectors rarely turn at their marked speed — reels measured here ran at
18.6 to 19.0 against a nominal 18 — and rebuilding at exactly 18 threw away a
real frame every second or two. The scan's measurement is now used, shown on
the Check video page, and can be typed over.

**Choose the frame rate of a rebuilt home movie.** The measured rate (every
film frame once — the default), 29.97 or 25 fps for a standard editing
timeline, or the exact nominal rate, which plays the film at the speed it was
shot at and stretches the sound to match. Files exported at the measured rate
have an unusual frame rate such as 18.61 fps; that is intended.

The export log's "scan:" line now says what was found on a home movie instead
of "film, pulldown removed".

## New in 2.0.7

**8 mm and Super 8 home movies are now recognised and rebuilt properly.**

A home movie that reached tape by pointing a camcorder at a projected picture
is neither video nor a film transfer. The projector ran at its own speed — 18
frames a second for Super 8, 16 for Regular 8, 24 for sound film — with no
relation to the tape's field rate, so each film frame landed on three or four
fields, with a blurred one wherever the projector changed frames mid-exposure.
Deinterlaced as video, every frame is held for three or four and smears at
each change; treated as a 3:2 film transfer it comes out worse.

The scan now looks for that rhythm and, when it finds it, rebuilds every
field and keeps one clean frame per film frame, so the file comes out at the
projector's own speed. On a Super 8 tape measured here: 240 fields in, 72
distinct frames out, no duplicate and no blend among them. The speed is 18
unless the scan measured 16, and 16, 18 and 24 can all be set by hand.

**The Check video page asks one plain question.** "Film or video" was three
chips with the operation and the frame rate packed into each label, followed
by paragraphs that belonged to whichever chip was lit. It is now "What kind of
recording is this?" with a row for each answer — video camera, film transfer,
home movie — each saying in a sentence what it is and what happens to it. The
follow-up questions, projector speed or frames per second, sit inside the row
you chose, and the longer explanation is one click away under "How this
works". In Full control, the test results behind the choice of deinterlacing
tool are folded away the same way.

**Trim to the exact frame.** The bar on the Trim page gets you near a frame
and no nearer: on a 22-minute tape one pixel of it is about fifty frames. The
left and right arrow keys now move the playhead one frame at a time, and
holding Shift moves it one second. There are Previous frame and Next frame
buttons for the same thing, and the frame number is shown beside them. Click
the bar roughly where you want, step to the frame, then press Start here or
End here.

## New in 2.0.6

**An export that finished could hang anyway, and now does not.**

On some captures the export reached the end, wrote a complete and correct
video file, and then never finished: no log appeared beside it, the progress
page stayed on the last frame, and Force end process had no effect either.
Waiting did not help, because nothing was still working — the two programs
that do the encoding were deadlocked against each other, and the app was
waiting on one of them with no way to give up.

Which captures it happened to looked arbitrary, and was not. It needed a
source whose sound stops a fraction of a second before its picture, which is
ordinary in a tape capture and was true of one file here by a sixth of a
second. The export then ended on the sound rather than the picture, FFmpeg
stopped reading while VapourSynth still had frames to hand it, and the pipe
between them was left half-closed. Whether that showed up as a hang or not
came down to buffering, so the same file could export cleanly to one format
and hang on another.

Both halves are fixed. The pipe is now released as soon as it is handed over,
so the program feeding it always learns when nobody is reading, and the waits
at the end of an export can no longer be unbounded — a render that will not
end is stopped rather than waited on forever.

**The picture now decides how long the file is.** When the sound runs short of
the picture, the shortfall becomes silence at the end and every captured frame
is kept. Previously the video was trimmed back to the length of the audio
instead, which on that same capture threw away the last ten frames. This also
removes a check that could reject a perfectly good export: a capture whose
sound was several seconds short of its picture would have been failed as "the
render did not finish".

## New in 2.0.5

**Film transfers now come out clean, and you can overrule the film check.**

A tape made from film carries 3:2 pulldown — four film frames spread over
five video frames — and the app has always detected that and removed it,
restoring the original 23.976fps. What it did not do was finish the job. A
film transfer is rarely film all the way through: titles, credits, effects
shots and concert inserts are routinely finished at the video rate and cut
into the same tape, and a scene change can land mid-cadence. The field match
flags every frame it cannot rebuild from one film frame's two fields, and
those frames were going out still combed — on a telecined music video,
15% of them, spread evenly over the whole running time. That is what showed
up as stepping on a film transfer that was otherwise correct. Those frames
are now deinterlaced individually, before the duplicate frames are dropped.
Only the flagged frames pay the cost, so a transfer that really is film all
through runs as fast as it did.

**And if the check gets it wrong, you can now say so.** Film or video is a
measurement with a confidence attached, not a certainty: a film transfer
where every scene is busy can read as video, and a mostly-static interlaced
tape can read as film. The Check video page now shows which it decided and
lets you change it — straight away when it found a pulldown, and behind an
"Override detection" link when it did not, which is the case where someone
who knows their own tape previously had no way to correct it. Your choice
sticks, including when you switch modes, and the page tells you when it is
yours rather than the scan's.

## New in 2.0.4

**An export queue.** Line up as many tapes as you like and leave them: they
export one at a time, in order, and you can set the next one up while one is
running. Each job is a *snapshot* — the file, the settings, the mode and the
measured findings are copied when you add it — so changing anything in the
wizard afterwards belongs to the next video, never to one already queued.
The queue has its own page, reachable from the sidebar at any time: what is
running with live progress, what is waiting with how long each should take,
and what has finished with its size and a link straight to the folder. Jobs
can be reordered, copied or removed, and removing the one that is running
stops it and moves on to the next.

Time estimates are measured rather than guessed. The cost per second of
source comes from jobs your machine has actually finished, so until one has,
the page says "measuring" instead of inventing a number.

**Colour is now denoised, not just brightness.** Tape chroma noise was
neither measured nor removed, and the app explained why in terms that were
backwards — it said tape chroma is "already soft" so filtering it costs more
than it saves. Softness means there is little detail there to lose, which
makes chroma cheap and safe to filter; VHS records colour as a subcarrier
near 629 kHz and it arrives soft *and* noisy, which are independent facts.

The noise check could not see chroma at all: its indicator, temporal
outliers, does not move when only the colour is noisy — measured, it sits
unchanged while chroma noise is raised from nothing to severe. Inter-frame
colour difference is now read as well, judged against the luma so that scene
movement cancels out, and calibrated against real captures. Denoising runs
as two passes — brightness with a temporal radius, colour spatially only, at
half again the strength — which is both the correct treatment, since
matching colour blocks across frames is what smears them, and the cheaper
one.

## Fixed in 2.0.4

**A queue left running overnight could stop between videos.** Three tapes
queued at bedtime, and the third had not started by morning; opening the app
set it going again. The interface only redraws when something asks it to, and
finished jobs are collected during a redraw — so with nobody at the machine,
a render finished into a channel nobody was reading, was never marked done,
and never handed over to the next job. The log told the story exactly: 693
minutes elapsed against 37 minutes of actual encoding. Workers now wake the
interface themselves when they finish, which does not depend on the window
being visible — Windows stops redrawing a minimised one, which is precisely
the state an unattended batch is in.

**The Queue card in the sidebar was cut off**, showing "Fi" where its status
should be, and it only appeared once something was in the queue — so the one
place that says what is waiting was invisible exactly when you went looking
for it. It is now always there and reads correctly.

**Gaps in the middle of sentences, again.** The same defect as 2.0.3 and from
the same cause: an edit stripped the line-continuations out of five sentences
on the Export page and left each line's indentation inside the words. All are
single-spaced now, and the whole interface is checked for it.

**Waiting for the preview is no longer a dead end.** That render takes a
minute or two, and a line of grey text saying "Preparing preview" was being
read as a hang. There is now a moving bar and a line saying roughly how long
it takes and that the rest of the page is ready to read meanwhile.

## Fixed in 2.0.3

**Gaps in the middle of sentences.** Explanatory text on the Export, Check
video, Trim and About pages had long gaps mid-line that looked like badly
justified type. Nothing was being justified — the spaces were real, baked into
the text itself when an earlier edit stripped the line-continuations out of
those sentences and left each line's indentation inside the words. Fifteen
paragraphs across five pages were affected; all are now single-spaced.

**A failed export now says what went wrong.** Three separate things were
hiding the reason:

- The error box showed FFmpeg's complaint and not VapourSynth's. Both were
  captured, joined into one string with VapourSynth first, and then trimmed to
  the *last* 1200 characters — so the half that explained the failure was
  always the half discarded. Each is now kept and labelled separately.
- "All source loaders failed" didn't say why any of them failed. Each
  loader's own error is now reported, which distinguishes an unreadable file
  from a missing component.
- **A log was never written when an export failed**, even with the log option
  ticked, because the writer gave up whenever there was no finished file to
  describe. A failure now always writes one — `<name>.failed.log.txt` beside
  where the video would have gone — whatever that checkbox says, since a
  failure is the case where there is otherwise no record at all.

## Fixed in 2.0.2

**The components now actually download by themselves on first run.** They
never did. The app could only *check* whether FFmpeg and VapourSynth were
present and say "not ready" if they weren't — the download lived solely in a
command-line tool that wasn't even in the release zip. A new user got a
working window with no way to make it work, while the About page told them it
downloads on first run. It does now: the Welcome page fetches the payload
automatically with a progress bar, picks the tools up when it finishes without
needing a restart, and offers Try again if it fails.

## Fixed in 2.0.1

**The app would not start on some Intel graphics.** It crashed before the
window appeared, with nothing shown and nothing written down — the kind of
failure where a user can only report that "nothing happened". The cause was
Intel's Vulkan driver faulting during startup on HD Graphics 630; the
interface now draws through Direct3D 12 instead, which does not load that
driver at all.

If a graphics backend ever does fail, the app now remembers and tries the next
one on the following launch, so a machine with a broken driver fails at most
once. Setting `WGPU_BACKEND` to `dx12`, `vulkan` or `opengl` forces a
particular one. A crash or a failed start also now writes
`%LOCALAPPDATA%\vcg-deinterlacer\last-error.txt` and says so, instead of
vanishing.

---

**A new version of VCG Deinterlacer, rebuilt from scratch in Rust.**

Version 1.8 was a single large Python program. This is a native Windows
application: it starts immediately, unpacks nothing to a temp folder on launch,
and installs nothing into your Python. It also does a good deal more than the
version before it.

## Download

Download **`VCG-Deinterlacer-{{VERSION}}-Windows-x64.zip`** from the Assets list
below, unzip it anywhere, and run **VCG Deinterlacer.exe**.

> Not the two **Source code** downloads. GitHub adds those to every release
> automatically and they contain the source only — no application.

On first run the app downloads the support payload it needs — FFmpeg and a
portable VapourSynth with its plugins, about 158 MiB. That download is checked
against a byte count and a SHA-256 built into the app, and is extracted to a
staging folder and only swapped into place once it is complete, so an
interrupted download cannot leave you without a working install.

The exe is **not code-signed**, so Windows SmartScreen and Microsoft Defender
will warn about it the first time you run it. The SHA-256 of the zip is
attached as `checksum.txt` if you want to check what you downloaded.

Requires 64-bit Windows 10 or 11.

## What it does

Deinterlaces VHS, Hi8, MiniDV and other tape captures with QTGMC, the
highest-quality software deinterlacer there is. It measures your capture, tells
you what it found and what it recommends doing about it, and writes an archival
master. Every recommendation can be overridden, and every number behind one can
be read.

## What the app does, introduced in 2.0

**Automatic cropping, measured off your own frames.** Other tools crop a fixed
number of columns — BT.601 takes 8 from each side whatever the file looks like.
Real capture-card blanking is rarely symmetric; on one capture measured here it
was 14 columns on *both* sides, so the preset would have left blanking inside
the picture. Three different things sit at the frame edge and each is now
detected separately: flat black blanking, the analog edge ramp that climbs
inward past it, and the torn head-switching band along the bottom of a VHS
frame, which is not dark and which brightness-based cropping cannot see at all.

**Field order is measured, not assumed.** It is the single most consequential
fact about an interlaced file — fed the wrong one, QTGMC interpolates each
field against the neighbour on the wrong side of it in time and the result
looks worse than the source. Most tape captures declare nothing, so it is now
measured from the picture and shown so you can overrule it.

**A least-destructive QTGMC profile.** QTGMC's only job here is to rebuild the
fields faithfully. Cleaning, sharpening and stabilising are separate, optional,
visible steps rather than things that happen quietly inside the deinterlacer.
Output is double-rate — 50 or 59.94 progressive frames a second, one per field
— so no motion is discarded.

**Three modes.** *Just deinterlace* does the structural work and nothing else,
for a master you intend to grade in Resolve or Topaz; it is enforced by test,
so it cannot enable an optional filter even if you explored the settings first
and then switched back. *Auto-fix* applies what the analysis recommends. *Full
control* gives you eleven settings pages with before/after previews.

**Two QTGMC implementations.** Either havsfunc or vs-jetpack's modern rewrite,
driven from the same settings, so the choice is between the libraries rather
than between two different configurations.

**Real BM3D denoising.** Block-matching in three dimensions, running after the
deinterlacer on progressive frames, picking the fastest build present on your
machine — CUDA on an NVIDIA card, otherwise an AVX2 build about four times
quicker than the reference one.

**Say what the recording is.** Before exporting you can record what is on the
tape, when it was recorded and where, and it is written *into the finished
video* rather than into a note beside it. It survives copying, emailing and
re-muxing, and shows up in Explorer, in MediaInfo and in a search across the
drive. For anyone digitising a family archive, this is the difference between a
folder of files and an archive someone else can still make sense of later.

**What was done to the file travels with it.** A one-line summary in the file's
own metadata, a JSON sidecar with the complete configuration for treating the
next tape from the same deck identically, a log of what the tools actually
said, and the generated VapourSynth script so the render can be reproduced by
hand. All four come from the same configuration the render used, so none of them
can describe a setting that was not applied.

**Everything measured is shown.** Scan type, field order, frame edges, levels,
colour cast and saturation, noise, edge halos, chroma bleeding and how many
real audio channels there are — each with the figures behind the verdict, and a
measurement the app does not trust is never acted on automatically.

**Three output formats, with figures measured rather than guessed.** ProRes 422
HQ at 103–110 Mbps for editing, FFV1 at 71–83 Mbps for keeping — mathematically
lossless, and *smaller* than the ProRes — and H.264 at CRF 18 for sharing. The
pipeline processes at 16-bit and dithers down to each codec's depth with error
diffusion, so banding from the deinterlacer's own arithmetic does not reach the
file.

**An About page and an update check.** Every setting the app uses, with the
reason for each, in one place — plus a button that asks GitHub whether there is
a newer version.

See the [README](https://github.com/Video-Capture-Guide/VCG-Deinterlacer-2.0#readme)
for the full detail on any of this.
