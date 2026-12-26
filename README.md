<img src="docs/logo.svg" alt="Relief" width="96">

# Relief

*English · [Français](README.fr.md)*

A **compressor that shows what it does**, as a CLAP and VST3 plugin for Linux. The wave that goes
in, the wave that comes out and the gain taken off scroll together; the threshold and its knee are
drawn in the wave and set there with the mouse. The whole picture is redrawn the moment a control is
turned. You compress by eye, then check by ear.

![The Relief interface](docs/relief.png)

How to use it is in the user manual: [English](docs/MANUAL.md), [French](docs/MANUEL.fr.md).

## Project status

Relief is new: this is its first version.

What has been verified so far:

- By the automated tests: the curve and its knee, the attack, hold and release times, the three
  styles at their hardest settings, the look-ahead, the detector filter, the lift of the valleys,
  the blend, listening to what is taken off, the bypass, the independence from the buffer size,
  samples that are not numbers.
- By the same tests, against the sound as really processed, sample by sample: that the wave on
  screen shows what the compressor does, and that the figures for peaks, valleys and reduction are
  right.
- The interface, on screenshots of the standalone binary, in English and in French.

**Tried by ear in one host only:** the CLAP build in Bitwig Studio on Linux, on voice, piano and
guitar tracks, where it gave the result that was wanted. The goals have been redone since, on the
grid of peaks and valleys, and have only been checked by measurement. The VST3 build and the other
hosts have not been tried. The CLAP build passes clap-validator, apart from the tests left out
under [Validation](#validation).

### What Relief will not do

- **Set the output level for you.** There is no automatic make-up gain, and the bypass does not
  match levels. The figures before › after are there to set the gain by hand.
- **Multiband, mid/side or an external detector input.** Both channels always get the same gain.
- **True-peak limiting.** The look-ahead is a plain delay and peaks are sample peaks.

## Features

**The whole wave on screen follows the controls in real time.** The plugin keeps the last seconds of
the input and works out again what the compressor does to them with the controls as they are now:
turning the threshold, the attack, the release, the ratio, the knee or the gain redraws all of the
output wave and of the reduction curve at once, not only the sound to come. With **Freeze**, the
wave stays in place and you set the controls on a fixed passage.

- **The input wave in grey, the output wave in blue on top.** Grey that sticks out of the blue is
  what the compressor took off: the shaved peaks show one by one.
- **The gain reduction in orange**, at the top, on the same time scale: how fast the gain goes down
  (attack) and comes back (release) against the notes.
- **The threshold in yellow**, with the band of the **knee** around it. Dragging up and down in the
  wave puts the threshold where the pointer is; the wheel moves it by half a decibel, Ctrl + wheel
  sets the ratio.
- **The transfer curve**, with a dot that follows the sound.
- **Peaks and valleys** over the length shown, before › after all the controls, and how far each
  goes up (green) or down (orange). They follow a control the moment it is turned. Below them, the
  reduction (mean, deepest, share of the time the compressor works).
- **A warning in the wave** when the valleys go down with the peaks: if the threshold is under the
  valleys, so that everything is turned down, it says by how much and what threshold would leave
  them alone; if the threshold is right but the gain has no time to come back, it says to shorten
  the release. With a slow attack, which is aimed at the body of the notes, it only speaks once
  the sound is nearly always above the threshold.
- **Threshold, Ratio, Knee, Attack, Release, Gain.** The ratio goes from 1:1 to 20:1 with most of
  the travel at the bottom of the scale (1.05:1, 1.2:1…) and Shift for fine setting.
- **Valleys**: raises what is under the threshold, by up to 12 dB, without touching the peaks
  (upward compression). The noise floor, far below, is not raised.
- **Mix** (parallel compression), **Hold**, **Range** (the most reduction), **Look-ahead** (up to
  20 ms, compensated by the host), **Detector filter** (keeps the lows out of the detector).
- **Three styles**: **Clean** reads the peaks and does exactly what the controls say; **Velvet**
  reads the average level and gives part of a long reduction back slowly; **Vintage** listens to its
  own output, as old compressors did.
- **Ten goals in two rows**, by what they aim at. Peaks, with a high threshold and a fast attack:
  Tame the peaks, Even out, Thicken, Farther, Limit. Valleys, with a low threshold and a slow
  attack: Punch, Less room, Closer, Groove, Glue a bus. A goal chooses the style and the controls,
  and puts the threshold from the sound measured, by the share of the time the sound spends above
  it.
- **Release at tempo**: the release lasts a note (1/32 to 1/2) at the tempo of the project.
- **Bypass**, with a 20 ms fade, and **Listen to what is taken off**.
- **Meters** in and out, peak (held 1.5 s) and average over 300 ms as a VU meter reads, and the
  reduction on its own scale. Readings and steps to the half decibel.
- The display covers 3, 6 or 12 seconds, on a linear scale or in decibels.
- **No automatic gain.**
- Interface in English and in French, following the language of the system.

## Compatibility

Relief is a CLAP and VST3 plugin, so in principle it runs in any host that loads one of these
formats. **It has only been tried in Bitwig Studio on Linux, as a CLAP plugin.** Everything else
below follows from the formats each host accepts and still has to be checked. Reports are welcome.

**Operating systems**

- **Linux x86-64** is the only system it has been run on. X11 or XWayland is required.
- **Windows x86-64** is built by the continuous integration, which also runs the tests and
  clap-validator there. Nobody has opened this build in a host or seen its window. The interface
  starts in English there, as the language of the system is read the Linux way; the **FR** / **EN**
  button works.
- **macOS** is supported by the framework the plugin is built on (nih-plug), and the code has
  nothing specific to another system, but it has never been built or run there.

**Hosts that should work**

| Host | Systems | Format |
|---|---|---|
| Bitwig Studio | Linux, Windows, macOS | CLAP or VST3 |
| Reaper | Linux, Windows, macOS | CLAP or VST3 |
| Ardour, Mixbus | Linux, Windows, macOS | VST3 |
| Qtractor, Zrythm | Linux | CLAP or VST3 |
| Renoise, Tracktion Waveform | Linux, Windows, macOS | VST3 |

**What the plugin needs from the host**

- **The tempo**, optionally, for the release at tempo. Without it the release knob is used.
- **Delay compensation.** The plugin is always 20 ms late, the longest look-ahead, whatever the
  look-ahead is set to, and reports it: the delay never changes while playing.
- Nothing else.

## Installation

### From a release

Each release on the [releases page](https://github.com/r3dlight/relief/releases/latest) carries an
archive for Linux x86-64, built on Ubuntu 22.04, with both plugins, an installation script and the
manuals. Download it, then:

```sh
tar xzf Relief-*-linux-x86_64.tar.gz
cd Relief-*-linux-x86_64
./install.sh
```

The script copies the CLAP plugin to `~/.clap`. For a host that only supports VST3, run
`./install.sh vst3` instead, which copies the VST3 plugin to `~/.vst3`. `./install.sh uninstall`
removes both. Then rescan the plugins in the host. The plugin needs X11 or XWayland, and OpenGL.

Releases after 0.1.0 also carry a zip archive for Windows x86-64, with both plugins and the
manuals. From the next release on it also holds `install.bat`: double-clicking it copies the CLAP
plugin to `%LOCALAPPDATA%\Programs\Common\CLAP`, the folder of the current user, without
administrator rights (`install.bat vst3` for the VST3 plugin, `install.bat uninstall` to remove
both). That script has never been run on a Windows machine. By hand: copy `Relief.clap` to
`C:\Program Files\Common Files\CLAP`, or the `Relief.vst3` folder to
`C:\Program Files\Common Files\VST3`: only one of the two formats.

The rest of this section is about building from source.

### Requirements

- Linux x86-64 with X11 or XWayland, and OpenGL.
- [Rust](https://rustup.rs) and Cargo, version 1.88 or later. The stable toolchain is enough
  (checked with Rust 1.100).
- The following development packages (Debian, Ubuntu, Pop!_OS names):

```sh
sudo apt install build-essential pkg-config \
    libx11-dev libx11-xcb-dev libxcursor-dev libxcb1-dev libxcb-icccm4-dev libxcb-dri2-0-dev \
    libxkbcommon-dev libgl-dev libasound2-dev libjack-jackd2-dev
```

`libasound2-dev` and `libjack-jackd2-dev` are only needed by the standalone binary.

### Building

```sh
cargo xtask bundle relief --release
```

The plugins are created in `target/bundled/`: `Relief.clap` and `Relief.vst3`.

### Installing

```sh
mkdir -p ~/.clap && cp target/bundled/Relief.clap ~/.clap/
# or, for a host that only supports VST3:
mkdir -p ~/.vst3 && cp -r target/bundled/Relief.vst3 ~/.vst3/
```

Install only one of the two formats to avoid duplicates in the host's list, then rescan plugins.

## Usage

The [user manual](docs/MANUAL.md) covers everything; in short:

1. Put Relief on a track and start playback.
2. Click a goal, or set the style and the controls yourself.
3. Drag in the wave to move the threshold; click **Freeze** to work on a fixed passage.
4. Read **Peaks** and **Valleys**: orange goes down, green goes up.
5. Set the output **Gain** by hand, then compare with **Bypass**.

| Gesture | Effect |
|---|---|
| Drag up and down in the wave | Sets the threshold where the pointer is |
| Wheel over the wave | Threshold, half a decibel per notch |
| Ctrl + wheel over the wave | Ratio |
| Drag a knob, Shift for fine | Sets it |
| Wheel over a knob | One step |
| Double-click a knob | Back to its default |

The language follows the system and can be changed with the **FR** / **EN** button; the choice is
saved with the project.

## Current limitations

- The look-ahead is a plain delay of the sound: the gain starts going down before the peak, but
  nothing guarantees it has reached the threshold in time. This is not an exact peak limiter.
- No oversampling: a very short attack with a lot of reduction can alias.
- The peaks measured are sample peaks, not true peaks between samples.
- Both channels always get the same gain; no mid/side mode, no external detector input.
- The wave on screen is worked out from a trace of the sound at 4,000 points per second. It follows
  the real processing to about a tenth of a decibel on average (measured on bursts of a low tone, a
  high tone and noise, in the three styles); it can be up to two decibels off for an instant, at
  the start of a hit, with an attack of 1 ms or more. Under 1 ms the gain moves faster than a point
  of the trace lasts: on a click, one point can be many decibels off. The meters measure the sound
  as really processed.
- The highest output peak given in **Peaks** comes from that picture: it can be up to three quarters
  of a decibel off. The other figures agree with the real output to half a decibel or better.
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
- **Valleys** takes its gain away the moment a peak passes the foot of the knee. On dense sound
  whose peaks sit just under the knee, that works as a limiter: listen before trusting it.
- The detector reads nothing above +18 dBFS.
- The plugin always delays the sound by 20 ms, even with no look-ahead. The host makes up for it
  when mixing; played through live, the delay is heard. Turning the look-ahead while playing can
  click.
- The bypass does not match levels.
- The window is redrawn continuously and cannot be resized.

## Development

### Code layout

| Path | Content |
|---|---|
| `src/compress.rs` | The compressor: curve and knee, detector (level, attack, hold, release, the three styles, the lift of the valleys), look-ahead, make-up gain, blend, bypass. |
| `src/scope.rs` | The trace of the input kept by the audio thread, the picture worked out from it for the display, and the figures (peaks, valleys, reduction, the warning). |
| `src/goals.rs` | The ten goals, what each aims at and where it puts the threshold. |
| `src/lib.rs` | The plugin: parameters, processing, meters, CLAP and VST3 export. |
| `src/editor.rs` | The interface. |
| `src/i18n.rs` | The texts, in English and in French. |
| `src/main.rs` | The standalone binary, to work on the interface without a host. |
| `docs/` | User manuals (`MANUAL.md`, `MANUEL.fr.md`), their HTML build (`build-html.sh`, `manual.css`, `links.lua`, output in `html/`), logo and screenshots. |
| `packaging/install.sh` | The installation script shipped in the release archive. |
| `xtask/` | The bundling command (`cargo xtask bundle`). |

### How it works

- **The gain** is worked out in decibels, feed-forward in Clean and Velvet: level, curve with a
  soft knee, then a one-pole glide for the attack and another for the release, each covering 90 %
  of a step in the time shown. Clean reads the crests of the wave, each held 3 ms; Velvet and
  Vintage read the average level over 8 ms.
- **Velvet** adds a slow envelope that holds on to half of a long reduction and lets go of it six
  times more slowly.
- **Vintage** feeds its own gain back into the level it reads. The curve is solved for that loop,
  so the sound settles on the same curve as in the other styles, knee included.
- **The lift of the valleys** goes by the average level of the input as it is (not of what the
  detector filter leaves), comes up at the pace of the release and is capped at once by the crest
  of the wave, so that a peak is never lifted.
- **The picture.** The audio thread writes a trace of the input, 4,000 steps per second, into a
  ring of atomic cells: no lock, no allocation. The interface reads the last 13.5 seconds and runs
  the same detector over them with the controls as they are. While nothing but time moves, only the
  new steps are worked out.
- **Nothing in the audio path allocates or locks**; a debug build aborts if it does.

### Tests

```sh
cargo test --lib
```

### Validation

The continuous integration runs [clap-validator](https://github.com/free-audio/clap-validator) on
the CLAP build, leaving out `state-invalid-random`, which feeds the plugin a megabyte of random
bytes as its state: nih-plug tries to allocate the length announced there and the process aborts.
The fault is in the framework and only shows with a damaged project file.

The three `state-reproducibility` tests are left out too. Since July 2026 the validator wants the
plugin to ask for a rescan of its parameters after a state is loaded, which nih-plug does not do.
The state itself comes back identical: the three tests pass with the validator from just before
that change.

```sh
clap-validator validate target/bundled/Relief.clap --only-failed \
  --exclude 'state-(invalid-random|reproducibility)'
```

### Continuous integration

`.github/workflows/ci.yml` runs on every push and pull request. On Linux x86-64 it checks the
formatting and the lints, runs the tests, bundles the plugins, validates the CLAP build and uploads
an archive with both plugins, the installation script, the licence, the READMEs and the HTML
manuals. On Windows x86-64 it runs the tests, bundles, validates and uploads a zip archive. Pushing
a tag such as `v0.1.0`, which must match the version in `Cargo.toml`, also publishes a release with
these archives and their checksums. The Linux build decides: if Windows fails, the release goes out
without its archive. macOS is not built: the hosted macOS machines were not available when it was
tried.

```sh
git tag v0.1.0
git push origin v0.1.0
```

### The manuals

`docs/MANUAL.md` and `docs/MANUEL.fr.md` are the sources. After changing them, rebuild the HTML
pages shipped in the release archive (requires pandoc):

```sh
docs/build-html.sh
```

### Working on the interface without a host

The standalone binary reads an environment variable to start in a given state:

```sh
RELIEF_DEMO=1      cargo run --release -- -b dummy   # a drum and a held note, compressed
RELIEF_DEMO=low    cargo run --release -- -b dummy   # threshold far too low: the warning
RELIEF_DEMO=bypass cargo run --release -- -b dummy   # bypassed
```

Without `-b dummy`, it connects to JACK or ALSA. `--dpi-scale 0.94` makes the window a little
smaller, which is how the screenshots were taken.

### Translating

All interface texts live in `src/i18n.rs`, one `Strings` structure per language. The compiler
rejects an incomplete translation. To try a language without changing the system's:

```sh
LC_ALL=fr_FR.UTF-8 RELIEF_DEMO=1 cargo run --release -- -b dummy
```

The documentation lives in files that must be kept in sync: `README.md` and `docs/MANUAL.md`
(English), `README.fr.md` and `docs/MANUEL.fr.md` (French).

### To do

- Listen to the ten goals on real tracks and refine their settings: they follow the grid of peaks
  and valleys and pass their tests on synthetic sounds, but have not been judged by ear.
- Try the VST3 build, and the plugin in hosts other than Bitwig Studio.
- A comparison at matched loudness, an exact look-ahead, oversampling, bar lines on the wave at the
  tempo of the host, an external detector input.
- Fill in the contact in `src/lib.rs` (`EMAIL`). The vendor (`r3dlight`) and the CLAP identifier
  (`org.r3dlight.relief`) are set; the identifier must not change any more, or existing projects
  will no longer find the plugin.

## Licence

Relief is distributed under the **GPL version 3 or later**. The text is in [LICENSE](LICENSE). This
choice follows from the VST3 export, because the VST3 bindings used by nih-plug are under the
GPLv3.

## Acknowledgements

- [nih-plug](https://github.com/robbert-vdh/nih-plug) by Robbert van der Helm, for the plugin
  framework and the CLAP and VST3 export.
- [egui](https://github.com/emilk/egui) and
  [egui-baseview](https://github.com/BillyDM/egui-baseview) for the interface.
- The compression charts of Musician on a Mission, for the
  grid of peaks and valleys the goals follow. The settings of each goal are Relief's own.
- D. Giannoulis, M. Massberg and J. D. Reiss, "Digital Dynamic Range Compressor Design — A Tutorial
  and Analysis", *Journal of the Audio Engineering Society*, 2012.
