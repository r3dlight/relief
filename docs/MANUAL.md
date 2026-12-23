<img src="logo.svg" alt="Relief" width="96">

# Relief user manual

*[Version française](MANUEL.fr.md)*

Relief is a compressor that shows what it does. The wave that goes in, the wave that comes out and
the gain taken off scroll together, and the whole picture is redrawn the moment a control is
turned. You set the compression by eye, then check it by ear.

![The Relief interface](relief.png)

This manual covers how to use the plugin. To install it, or to build it, see the
[README](https://github.com/r3dlight/relief#installation).

## Contents

1. [In five minutes](#in-five-minutes)
2. [The window](#the-window)
3. [Reading the wave](#reading-the-wave)
4. [The controls](#the-controls)
5. [The three styles](#the-three-styles)
6. [The goals](#the-goals)
7. [Peaks, valleys and reduction](#peaks-valleys-and-reduction)
8. [When the threshold is too low](#when-the-threshold-is-too-low)
9. [Raising the valleys](#raising-the-valleys)
10. [Comparing by ear](#comparing-by-ear)
11. [The meters](#the-meters)
12. [Release in time with the song](#release-in-time-with-the-song)
13. [Gesture cheat sheet](#gesture-cheat-sheet)
14. [Recipes](#recipes)
15. [Frequently asked questions](#frequently-asked-questions)
16. [Compatible hosts and systems](#compatible-hosts-and-systems)
17. [Known limitations](#known-limitations)

## In five minutes

1. Put Relief on a track and open its window. Start playback: the wave scrolls.
2. Click a **goal** (Tame the peaks, Even out, Punch…). It chooses a style and the controls,
   and puts the threshold where it belongs in the sound that is playing.
3. Drag up and down **in the wave** to move the threshold. Grey that sticks out of the blue is what
   the compressor takes off.
4. Click **Freeze** to work on a fixed passage: every control you turn redraws the same peaks.
5. Read **Peaks** and **Valleys** beside the wave: they say how far each goes up or down.
6. Set the output **Gain** yourself, then click **Bypass** to compare by ear.

There is no automatic gain anywhere: the output level is always yours to set.

## The window

From top to bottom:

- **Top bar.** The style (**Clean**, **Velvet**, **Vintage**), the length shown (**3 s**, **6 s**,
  **12 s**), the scale of the wave (**Lin** or **dB**), **Freeze**, and the language switch
  (**FR** / **EN**).
- **The wave**, on the left: input, output, gain reduction, threshold and knee.
- **The curve**, on the right: output level against input level, with a dot that follows the sound.
- **The figures**, under the curve: peaks, valleys and reduction over the length shown.
- **The goals**, in two rows (peaks, valleys), and **Bypass** at their end.
- **The controls**: eight large knobs, four small ones.
- **Release at tempo**, **Listen to what is taken off**, and the **meters**.
- **Help bar**: a reminder of the gestures.

## Reading the wave

- **Grey: the input. Blue, on top: the output.** Where grey sticks out of the blue, gain was taken
  off. Where blue sticks out of the grey, gain was added (make-up gain, or the valleys raised).
- **Orange, at the top: the gain reduction**, on its own scale in decibels (0 to -24). It shows how
  fast the gain goes down (attack) and comes back (release) against the notes.
- **Green, at the bottom: the gain given to the valleys**, when **Valleys** is above zero.
- **Yellow line: the threshold**, with the band of the **knee** around it.

**The whole wave follows the controls.** Relief keeps the last seconds of the input and works out
again what the compressor does to them with the controls as they are now. Turning the threshold,
the ratio, the knee, the attack, the release or the gain redraws all of the output wave and of the
reduction curve at once, not only the sound to come.

**Freeze** stops the scrolling. The sound goes on, but the picture stays on the same passage, and is
still redrawn at every control you touch: the way to see what a setting does to the same peaks. The
length shown can still be changed while frozen.

**Lin** shows the wave as an audio editor does. **dB** shows levels in decibels, so quiet sound is
visible too; the wave then looks much fuller.

## The controls

All levels move in steps of half a decibel. Hold **Shift** for fine setting; double-click a knob to
bring it back to its default.

| Control | Range | What it does |
|---|---|---|
| **Threshold** | -60 to 0 dB | The level above which gain is taken off. Also set by dragging in the wave. |
| **Ratio** | 1:1 to 20:1 | How much is taken off above the threshold. Most of the travel is at the bottom of the scale (1.05:1, 1.2:1, 1.5:1…) for subtle settings. |
| **Knee** | 0 to 24 dB | Width of the zone around the threshold where the ratio comes in gradually. |
| **Attack** | 0.05 to 250 ms | Time the gain takes to go down. Short: peaks are caught. Long: the start of each note gets through. |
| **Release** | 5 to 2500 ms | Time the gain takes to come back. |
| **Valleys** | 0 to 12 dB | Raises what is under the threshold. See [Raising the valleys](#raising-the-valleys). |
| **Gain** | -12 to +24 dB | Output gain, set by hand. |
| **Mix** | 0 to 100 % | Blend of the compressed sound with the sound as it came (parallel compression). |
| **Hold** | 0 to 500 ms | Time the gain waits before it starts to come back. |
| **Range** | 1 to 60 dB | The most gain that may be taken off. |
| **Look-ahead** | 0 to 20 ms | The gain is already going down when a peak arrives. The plugin always delays the sound by 20 ms, whatever this control says; the host compensates. |
| **Det. filter** | off, 20 to 500 Hz | Keeps the lows out of the detector, so that a bass or a kick does not pull the gain down. |

Attack and release are the time the gain takes to cover 90 % of the way.

## The three styles

- **Clean** reads the peaks of the input and does exactly what the controls say. Precise: to tame
  peaks, add punch or limit. The times on the knobs are exact in this style.
- **Velvet** reads the average level. After a long or deep reduction, part of it is given back
  slowly, so the level does not pump. For a voice, a bass. The release is several times longer than
  the knob says after a long reduction: that is the point of the style.
- **Vintage** listens to its own output, as old compressors did. The attack is rounder, and faster
  than the knob says, the more so the higher the ratio. The look-ahead has no effect in this style.

In every style the threshold means the same thing, and the sound settles on the curve drawn on the
right.

## The goals

A goal is a starting point. It chooses the style and the controls, and **puts the threshold from
the sound measured** over the length shown. Let the track play a few seconds first. The output gain
is never touched, and the mix goes back to 100 %.

The goals come in two rows, by what they aim at. This is the usual grid of compression: the speed
of the attack and where the threshold sits decide what the compressor works on.

- **Peaks**: a high threshold and a fast attack. The gain goes down in short spikes at the start of
  the notes and comes back; what follows is left alone.
- **Valleys**: a low threshold and a slow attack. The start of each note goes through, then the
  gain is down for more than half the note, and comes back before the next.

The two other corners of the grid are left out on purpose: a fast attack with a low threshold
flattens everything, and a slow attack with a high threshold does nothing.

The threshold is put by the share of the time the sound spends above it, which is what one looks
for when setting a threshold by hand: 5 to 35 % for the peaks, 55 to 70 % for the valleys.

| Goal | Style | Ratio | Attack / release | Time above the threshold | For |
|---|---|---|---|---|---|
| **Tame the peaks** | Clean | 4:1 | 1 / 60 ms | 15 % | Headroom: catching what sticks out and letting go at once. |
| **Even out** | Velvet | 3:1 | 3 / 300 ms | 20 % | The loud moments are caught at once and given back slowly: a voice, a bass. Lows under 90 Hz kept out of the detector. |
| **Thicken** | Clean | 8:1 | 0.5 / 40 ms | 35 % | The starts are flattened hard, the body is untouched. Bring the gain up until **Peaks** is back where it was: the body has grown. |
| **Farther** | Clean | 6:1, wide knee | 0.2 / 100 ms | 25 % | The starts are rounded off, as distance does: the sound moves back. |
| **Limit** | Clean | 20:1 | 0.3 / 80 ms, look-ahead 3 ms | 5 % | Nothing gets past. |
| **Punch** | Clean | 4:1 | 30 / 250 ms | 60 % | The hit goes through, then the body is held down for long. |
| **Less room** | Clean | 6:1 | 15 / 400 ms | 70 % | As Punch, harder and longer: what rings after the hit is turned down. Bring the gain up until **Peaks** is back where it was. |
| **Closer** | Clean | 2.5:1, wide knee | 40 / 200 ms | 55 % | As Punch, gently: the starts stand out a little, the sound moves forward. |
| **Groove** | Clean | 4:1 | 30 / 60 ms | 60 % | The body is pulled down and comes back at once: the level moves with the rhythm. Try the release at tempo. |
| **Glue a bus** | Vintage | 2:1, wide knee | 30 / 100 ms | 55 % | A few decibels: the tracks of the group move together. Lows under 100 Hz kept out. |

The figures in the table are starting points chosen for Relief; only the grid itself is common
practice. A goal stays lit as long as its controls are untouched; the threshold may be moved freely.

## Peaks, valleys and reduction

Under the curve, three lines measured over the length shown:

- **Peaks**: the highest peak before › after all the controls, output gain included, then how far
  it moved.
- **Valleys**: the level of the valleys before › after, then how far they moved. The valleys are
  what plays 6 dB or more under the average level of the passage. A sound with no valleys to speak
  of shows a dash.
- **Reduction**: the mean gain reduction while the compressor works, the deepest, and the share of
  the time it works.

The figure in colour is the one to watch: **orange when it goes down, green when it goes up**, grey
when it does not move. They are measured again the moment a control moves.

Compression in the usual sense brings the peaks down and leaves the valleys alone; with make-up
gain, or with **Valleys**, the valleys come up. If both lines are orange by about the same amount,
the compressor is only turning everything down.

Peaks are the highest crest; valleys are an average level, raised by 3 dB so that it can be
compared with the threshold. Compare the changes, not the two levels with each other.

## When the threshold is too low

![The warning in the scope when the threshold sits under the valleys](relief-low.png)

With a fast attack, the compressor is aimed at the peaks. When the valleys go down with them, a
line in orange says so at the bottom of the wave:

- **"Threshold too low: the valleys are turned down too (-16.5 dB). Try around -21.0 dB."** The
  threshold sits under the valleys, so everything is compressed and nothing is evened out. The
  figure is how much the valleys lose; the threshold suggested would leave them alone.
- **"The gain does not come back in the valleys: shorten the release or the hold."** The threshold
  is right, but the gain is still 3 dB or more down in the valleys because it has no time to come
  back between two peaks.

With a slow attack, 15 ms or more, the compressor is aimed at the body of the notes: turning the
valleys down is then what it is for, and neither line is shown. One thing is still going too far:

- **"Threshold too low: the sound is nearly always above it, the reduction never comes back to
  zero. Try around -24.0 dB."** The sound is above the threshold 90 % of the time or more. The
  threshold suggested lets it go under for a good quarter of the time.

Relief only says so; it never moves a control by itself.

## Raising the valleys

**Valleys** gives gain to what is under the threshold: half a decibel per decibel under the foot of
the knee, up to the value of the knob. The noise floor, 40 dB and more under the threshold, is not
raised. The gain given shows in green at the bottom of the wave, and the transfer curve bends
upward on its left.

The gain comes up as slowly as the release, and is taken away the moment a peak arrives, so a
lifted valley never pushes a peak higher.

To make the quiet parts bigger and the peaks smaller at once: threshold in the upper part of the
wave so that only the peaks are caught, **Valleys** at 3 to 9 dB, then read **Peaks** (orange) and
**Valleys** (green).

## Comparing by ear

- **Bypass** lets the sound through as it came in. The controls stay as they are, the wave shows
  the sound untouched and "BYPASS" is written at the top of it. Going in and out is a 20 ms fade,
  with no click. The 20 ms delay of the plugin is kept, so nothing jumps in time.

  ![Relief bypassed](relief-bypass.png)

- **Listen to what is taken off** plays what the compressor removes instead of what it leaves:
  silence when it does nothing, clicks when it only catches the starts of notes.

The level is not matched between bypass and the compressed sound, since nothing is set
automatically. The ear nearly always prefers the louder of two sounds: set the output **Gain** so
that both are as loud before you judge.

## The meters

- **Input** and **Output**: the bar is the average level over 300 ms, as a VU meter reads; the
  white mark is the peak, held 1.5 s. The figures give both, to the half decibel.
- **Reduction**: the deepest reduction, held 1.5 s, and the one right now.

The meters measure the sound as really processed, not the picture.

## Release in time with the song

**Release at tempo** makes the release last a note value at the tempo of the project: 1/32, 1/16,
1/8, 1/4 or 1/2. The gain is back at rest when the next note comes, and breathes with the song.
**Free** gives the knob back. Without a tempo from the host, the knob is used.

## Gesture cheat sheet

| Gesture | Effect |
|---|---|
| Drag up and down in the wave | Sets the threshold where the pointer is |
| Wheel over the wave | Threshold, half a decibel per notch |
| Ctrl + wheel over the wave | Ratio |
| Drag a knob up and down | Sets it |
| Shift + drag | Fine setting |
| Wheel over a knob | One step |
| Double-click a knob | Back to its default |
| Hover a control | Its explanation |

## Recipes

- **A voice that jumps out on some words.** Goal **Even out**. Move the threshold until the
  reduction works on the loud words only, 3 to 6 dB. Check that **Valleys** stays grey.
- **A snare with no snap.** Goal **Punch**. Lengthen the attack until the first spike of each hit
  comes through the blue untouched, then shorten the release until the gain is back before the next
  hit.
- **Too much room on the drums.** Goal **Less room**, then bring the gain up until **Peaks** reads
  what it read before: the hits are where they were, what rings after them is lower.
- **A bass with notes of uneven level.** Style **Velvet**, ratio 3:1 to 4:1, attack 20 ms, release
  150 to 250 ms.
- **A mix bus to hold together.** Goal **Glue a bus**. Aim for 1 to 3 dB of reduction; use
  **Release at tempo** at 1/4 or 1/2.
- **A thicker sound.** Goal **Thicken**, then bring the gain up until **Peaks** reads what it read
  before.
- **An instrument to push back or bring forward.** Goals **Farther** and **Closer**.
- **Quiet parts up, peaks down.** See [Raising the valleys](#raising-the-valleys).

## Frequently asked questions

**Why is there no automatic gain?** On purpose. An automatic make-up gain makes the compressed
sound louder, and louder sounds better whatever the settings. The figures before › after are there
to set the gain by hand.

**The wave on screen and the meters do not say quite the same.** The wave is worked out from a
trace of the input at 4,000 points per second; the meters measure the real output. They agree to
about a tenth of a decibel on average. See [Known limitations](#known-limitations).

**The picture did not change when I moved the detector filter.** A change of the detector filter
only applies to the sound to come, not to the wave already on screen.

**The sound is late when I play through the plugin.** Relief always delays the sound by 20 ms, the
longest look-ahead, so that its delay never changes while playing. The host makes up for it on
recorded tracks; on an instrument played live through the plugin it is heard.

**The peak after compression goes down less than the reduction says.** With a slow attack, the
highest peak of the output is the start of the hit, which gets through before the gain is down.

**My release does not last what the knob says.** The times are exact in the **Clean** style only.
See [The three styles](#the-three-styles).

## Compatible hosts and systems

Relief is a CLAP and VST3 plugin for Linux x86-64, with X11 or XWayland and OpenGL. **It has only
been tried in Bitwig Studio, as a CLAP plugin.** It should load in any host that accepts one of the
two formats: Reaper, Ardour, Qtractor, Zrythm, Renoise, Tracktion Waveform. See the
[README](https://github.com/r3dlight/relief#compatibility) for the details.

The plugin needs nothing special from the host. It uses the tempo, if the host gives one, for the
release at tempo, and it reports its delay, always 20 ms.

## Known limitations

- It has only been listened to in Bitwig Studio, on voice, piano and guitar, and that was before
  the goals were redone on the grid of peaks and valleys: as they are now, the goals have only
  been checked by measurement on synthetic notes, drums and voice. Take them as a starting point.
- The look-ahead is a plain delay of the sound: the gain starts going down before the peak, but
  nothing guarantees it has arrived in time. This is not an exact peak limiter.
- No oversampling: a very short attack with a lot of reduction can alias.
- Peaks are sample peaks, not true peaks between samples.
- Both channels always get the same gain; no mid/side mode, no external detector input.
- The wave on screen follows the real processing to about a tenth of a decibel on average. It can
  be up to two decibels off for an instant at the start of a hit with an attack of 1 ms or more,
  and many decibels off on a single point with an attack under 1 ms.
- The highest output peak shown in **Peaks** can be up to three quarters of a decibel off.
- With look-ahead, the release starts later by the look-ahead.
- **Valleys** takes its gain away the moment a peak passes the foot of the knee. On dense sound
  whose peaks sit just under the knee it works as a limiter: listen before trusting it.
- The detector reads nothing above +18 dBFS.
- The bypass does not match levels.
- The window is redrawn continuously, and cannot be resized.
