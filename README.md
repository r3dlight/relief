<img src="docs/logo.svg" alt="Relief" width="96">

# Relief

*English · [Français](README.fr.md)*

A **compressor that shows what it does**, as a CLAP and VST3 plugin for Linux. The wave that goes
in, the one that comes out and the gain taken off scroll together; the threshold and its knee are
drawn in the wave and set there with the mouse. Compress by sight, then check by ear.

![The interface of Relief](docs/relief.png)

## What you see

- **The input wave in grey, the output wave in blue over it.** The grey that rises above the blue is
  what the compressor took off: shaved peaks show one by one.
- **The gain reduction in orange**, at the top, on the same time scale: how fast the gain goes down
  (attack) and comes back (release) against the notes.
- **The threshold in yellow**, with the band of the **knee** around it. Dragging up and down in the
  wave puts the threshold where the pointer is; the wheel moves it by half a decibel, Ctrl + wheel
  sets the ratio.
- **The curve** of output against input, with a dot that follows the sound.
- **Three figures** over the length shown: the peak − average gap before › after (what compression
  tightens), the average level before › after, and the reduction (mean, deepest, share of the time
  the compressor works).
- **The levels** in and out, peak (held 1.5 s) and average over 300 ms as a VU meter reads, and the
  reduction on a scale of its own. Read to the half decibel.
- The display covers 3, 6 or 12 seconds, on a linear scale (the wave of an audio editor) or in
  decibels (quiet sound shows), and can be **frozen** for a close look.

## The controls

- **Threshold, Ratio, Knee, Attack, Release, Gain**: the basics. The ratio runs from 1:1 to 20:1
  with a lot of travel at the low end (1.05:1, 1.2:1…) and Shift for fine setting.
- **Valleys**: raises what is under the threshold, by up to 12 dB, without touching the peaks
  (upward compression). The noise floor, far below, is not raised. What is raised shows in green at
  the bottom of the wave.
- **Mix**: parallel compression.
- **Hold, Range** (most reduction allowed), **Look-ahead** (up to 20 ms, made up for by the host),
  **Detector filter** (keeps the lows out of the detector).
- **Release at the tempo**: the release lasts a note (1/32 to 1/2) at the tempo of the project.
- **Hear what's cut**: plays what the compressor takes off.
- **There is no automatic gain.** The output gain is set by hand; the before › after figures are
  there to decide it.

### Three styles

- **Clean**: reads the peaks of the input and does exactly what the controls say.
- **Velvet**: reads the average level; after a long or deep reduction, part of it is given back
  slowly, so the level does not pump.
- **Vintage**: listens to its own output, as old compressors did; the attack is rounder.

### Six goals

**Tame the peaks, Even out a voice, Punch, Glue a bus, Thicken, Limit.** A goal picks the style and
the controls, and **places the threshold from the sound measured** over the length shown (between
its average level and its peaks, depending on the goal). Play the track first. These are starting
points: the gain stays yours.

## Install

Rust is needed and, to build, the X11 and OpenGL development packages of the distribution.

```sh
cargo xtask bundle relief --release      # target/bundled/Relief.clap and Relief.vst3
cp packaging/install.sh target/bundled/
target/bundled/install.sh                # the CLAP plugin, into ~/.clap
```

To see the interface without a host: `RELIEF_DEMO=1 cargo run --release -- --backend dummy`.

## State of the project

Relief is brand new. Checked by the automatic tests: the curve and its knee, the attack, hold and
release times, the three styles, the look-ahead, the detector filter, the valleys, the blend,
hearing what is cut, independence from the buffer size, invalid samples, the measures of the
display. The interface was checked on captures of the standalone binary, in French and in English.

**Not tried in a host yet, not listened to on real music yet, and no mouse gesture has been tried.**

Known limits:

- The look-ahead is a plain delay of the sound: the gain starts going down before the peak, but
  nothing guarantees it has reached the threshold in time. It is not an exact peak limiter.
- No oversampling: a very short attack with a lot of reduction can alias.
- The peaks measured are sample peaks, not true peaks between samples.
- Changing the look-ahead while playing can click.
- Both channels always get the same gain; no mid/side mode, no external detector input.
- The display is redrawn continuously.

## To do

- Try it in Bitwig Studio and tune the styles and the goals by ear.
- Validate the CLAP plugin with clap-validator.
- Level-matched comparison with and without, exact look-ahead, oversampling, bar lines on the wave
  at the tempo of the host, external detector input.

## License

GPL-3.0-or-later, see [LICENSE](LICENSE).
