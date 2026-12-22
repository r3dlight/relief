<img src="docs/logo.svg" alt="Relief" width="96">

# Relief

*English · [Français](README.fr.md)*

A **compressor that shows what it does**, as a CLAP and VST3 plugin for Linux. The wave that goes
in, the one that comes out and the gain taken off scroll together; the threshold and its knee are
drawn in the wave and set there with the mouse. Compress by sight, then check by ear.

![The interface of Relief](docs/relief.png)

## What you see

**The whole wave on screen follows the controls in real time.** The plugin keeps the last seconds
of the sound that came in and works out what the compressor does to them with the controls as they
are now: turning the threshold, the attack, the release, the ratio, the knee or the gain redraws the
whole output wave and the reduction curve at once, not only the sound to come. With **Freeze**, the
wave stays in place and you set the controls on a fixed passage.

- **The input wave in grey, the output wave in blue over it.** The grey that rises above the blue is
  what the compressor took off: shaved peaks show one by one.
- **The gain reduction in orange**, at the top, on the same time scale: how fast the gain goes down
  (attack) and comes back (release) against the notes.
- **The threshold in yellow**, with the band of the **knee** around it. Dragging up and down in the
  wave puts the threshold where the pointer is; the wheel moves it by half a decibel, Ctrl + wheel
  sets the ratio.
- **The curve** of output against input, with a dot that follows the sound.
- **Peaks and valleys** over the length shown, before › after all the controls, and how far each
  goes up (green) or down (orange): what the settings do to the highest peak, and to the valleys
  (what plays 6 dB or more under the average level). They follow a control the moment it is turned.
  Below them, the reduction (mean, deepest, share of the time the compressor works).
- **Bypass**: lets the sound through as it came in, to judge by ear; the controls stay as they are
  and the wave shows the sound untouched. The delay of the look-ahead is kept so that nothing jumps
  in time. The level is not matched: a compressed sound with make-up gain is louder or quieter than
  the bypassed one, and the ear prefers the louder.
- **The levels** in and out, peak (held 1.5 s) and average over 300 ms as a VU meter reads, and the
  reduction on a scale of its own. Read to the half decibel.
- The display covers 3, 6 or 12 seconds, on a linear scale (the wave of an audio editor) or in
  decibels (quiet sound shows), and can be **frozen** for a close look.

## The controls

- **Threshold, Ratio, Knee, Attack, Release, Gain**: the basics. The ratio runs from 1:1 to 20:1
  with a lot of travel at the low end (1.05:1, 1.2:1…) and Shift for fine setting.
- **A warning in the scope** when the valleys go down with the peaks: if the threshold is under the
  valleys, so that everything is turned down, it says by how much and what threshold would leave
  them alone; if the threshold is right but the gain has no time to come back (3 dB or more still
  off in the valleys), it says to shorten the release. Valleys are what plays 6 dB or more under
  the average level of the passage shown.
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

- **Clean**: reads the peaks of the input and does exactly what the controls say. Each crest of the
  wave is held for 3 ms, so that a steady tone gets a steady gain.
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
release times, the three styles, the look-ahead, the detector filter, the valleys, how closely the wave on screen follows the real processing, the blend,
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
- The wave on screen is worked out from a trace of the sound at 4,000 points per second. It follows
  the real processing to about a tenth of a decibel on average (measured on bursts of a low tone, a
  high tone and noise, in the three styles); it can be up to two decibels off for an instant, at
  the start of a hit, with an attack of 1 ms or more. Under 1 ms the gain moves faster than a
  point of the trace lasts: on a click, one point can be many decibels off. The
  meters measure the sound as really processed.
- A change of the detector filter only applies to the sound to come, not to the wave already on
  screen.
- The look-ahead has no effect in the Vintage style.
- The times on the knobs are exact in the Clean style only (attack and release reach 90 % of the
  way in the time shown; the release is about 4 ms longer, the time a crest is held). In Velvet the
  release is several times longer after a long reduction, by design, and the average-level
  detector does not attack in less than about 2 ms. In Vintage the loop makes the attack faster
  than the knob says, the more so the higher the ratio (about 27 ms for 100 ms at 4:1).
- With look-ahead, the gain waits that long before it comes back, so that the end of a note keeps
  its gain: the release starts later by the look-ahead.
- Valleys takes its gain away the moment a peak passes the foot of the knee. On dense sound whose
  peaks sit just under the knee, that works as a limiter: listen before trusting it.
- The detector reads nothing above +18 dBFS.
- Changing the look-ahead, or going to or from Vintage with look-ahead on, changes the latency: the
  host may interrupt the sound for an instant.
- The display is redrawn continuously.

## To do

- Try it in Bitwig Studio and tune the styles and the goals by ear.
- Validate the CLAP plugin with clap-validator.
- Level-matched comparison with and without, exact look-ahead, oversampling, bar lines on the wave
  at the tempo of the host, external detector input.

## License

GPL-3.0-or-later, see [LICENSE](LICENSE).
