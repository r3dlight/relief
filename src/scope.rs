//! What the display works from. The audio thread keeps a trace of the last seconds of input, a few
//! thousand steps per second; the interface works out from it what the compressor does with the
//! controls as they are now, so the whole picture follows a control the moment it is turned.

use crate::compress::{Detector, Frame, Heard, Law, Settings, Style};
use nih_plug::prelude::AtomicF32;
use std::sync::atomic::{AtomicU64, Ordering};

/// Steps of the trace per second, and for how many seconds it is kept: what the scope shows at
/// most, and a run-up so that the gain is already settled at its left edge.
pub const PER_SECOND: f64 = 4000.0;
pub const SHOWN_SECONDS: f64 = 12.0;
pub const RUN_UP_SECONDS: f64 = 1.5;
/// The most that is ever read: the longest view and its run-up.
pub const WHOLE: usize = (PER_SECOND * (SHOWN_SECONDS + RUN_UP_SECONDS)) as usize;
/// Steps of the detector per step of the trace in [`Style::Vintage`].
const FEEDBACK_TURNS: usize = 4;
/// Half a second more than is ever asked for: the audio thread writes on while the interface reads.
pub const LENGTH: usize = (PER_SECOND * (SHOWN_SECONDS + RUN_UP_SECONDS + 0.5)) as usize;

/// One step of the input, both channels together.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Step {
    /// Lowest and highest sample.
    pub low: f32,
    pub high: f32,
    /// Mean square of the samples.
    pub power: f32,
    /// What the detector hears of it: its peak and its mean square.
    pub heard: f32,
    pub heard_power: f32,
}

const FIELDS: usize = 5;

pub struct Scope {
    cells: Vec<[AtomicF32; FIELDS]>,
    /// How many steps were written since the start.
    written: AtomicU64,
}

impl Default for Scope {
    fn default() -> Self {
        Self {
            cells: (0..LENGTH).map(|_| Default::default()).collect(),
            written: AtomicU64::new(0),
        }
    }
}

impl Scope {
    fn push(&self, step: &Step) {
        let written = self.written.load(Ordering::Relaxed);
        let values = [step.low, step.high, step.power, step.heard, step.heard_power];
        for (cell, value) in self.cells[written as usize % LENGTH].iter().zip(values) {
            cell.store(value, Ordering::Relaxed);
        }
        self.written.store(written + 1, Ordering::Release);
    }

    /// Copies the last `count` steps into `into`, oldest first; those from before the start are
    /// silent. Returns how many steps were written in all.
    pub fn read(&self, count: usize, into: &mut Vec<Step>) -> u64 {
        let count = count.min(LENGTH);
        let written = self.written.load(Ordering::Acquire);
        into.clear();
        for back in (1..=count as u64).rev() {
            if back > written {
                into.push(Step::default());
                continue;
            }
            let cell = &self.cells[(written - back) as usize % LENGTH];
            let value = |index: usize| cell[index].load(Ordering::Relaxed);
            into.push(Step {
                low: value(0),
                high: value(1),
                power: value(2),
                heard: value(3),
                heard_power: value(4),
            });
        }
        written
    }
}

/// Gathers the samples of the audio thread into steps.
pub struct Collector {
    /// Samples per step, and how far the current one is.
    per_step: f64,
    filled: f64,
    samples: u32,
    step: Step,
}

impl Collector {
    pub fn new(sample_rate: f64) -> Self {
        Self {
            per_step: sample_rate / PER_SECOND,
            filled: 0.0,
            samples: 0,
            step: Step::default(),
        }
    }

    pub fn add(&mut self, frame: &Frame, scope: &Scope) {
        let step = &mut self.step;
        if self.samples == 0 {
            *step = Step {
                low: f32::MAX,
                high: f32::MIN,
                ..Step::default()
            };
        }
        for sample in frame.input {
            step.low = step.low.min(sample);
            step.high = step.high.max(sample);
            step.power += sample * sample;
        }
        step.heard = step.heard.max(frame.heard);
        step.heard_power += frame.heard * frame.heard;
        self.samples += 1;
        self.filled += 1.0;
        if self.filled >= self.per_step {
            // A step does not last a whole number of samples: what is over goes to the next one.
            self.filled -= self.per_step;
            step.power /= (2 * self.samples) as f32;
            step.heard_power /= self.samples as f32;
            scope.push(step);
            self.samples = 0;
        }
    }
}

/// One step of the picture: what went in and what the compressor makes of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Slice {
    /// Lowest and highest sample that went in, then that comes out.
    pub input: [f32; 2],
    pub output: [f32; 2],
    /// Mean square of what went in and of what comes out.
    pub input_power: f32,
    pub output_power: f32,
    /// The gain reduction, in decibels (zero or less).
    pub reduction_db: f32,
    /// The gain given to a valley, in decibels (zero or more).
    pub lift_db: f32,
}

/// What the compressor does to a trace with the controls as they are: what the scope draws. It is
/// worked out again from the start whenever a control or the trace itself changes, and only
/// carried on by the new steps while the sound scrolls under the same controls.
#[derive(Default)]
pub struct Picture {
    /// Oldest first, the run-up left out.
    pub slices: Vec<Slice>,
    detector: Detector,
    gain: f64,
    /// The reduction of the last step, as a gain, and its lift in decibels; not numbers before the
    /// first.
    reduction: f64,
    lift_db: f64,
    /// What `slices` was worked out for: the controls, the count of steps written when the trace
    /// was read, and its length.
    settings: Option<Settings>,
    written: u64,
    length: usize,
}

impl Picture {
    /// Brings the picture up to date. `trace` is what [`Scope::read`] gave, `written` what it
    /// returned; the first `run_up` steps only settle the gain.
    pub fn update(&mut self, settings: &Settings, trace: &[Step], written: u64, run_up: usize) {
        let run_up = run_up.min(trace.len());
        let shown = trace.len() - run_up;
        let new = written.saturating_sub(self.written);
        let carried_on = self.settings.as_ref() == Some(settings)
            && self.length == trace.len()
            && self.slices.len() == shown
            && written >= self.written
            && new <= shown as u64;
        let from = if carried_on {
            // The same controls over a trace that moved on: the oldest slices go, the new steps
            // are worked out from where the gain was.
            let new = new as usize;
            self.slices.drain(..new);
            trace.len() - new
        } else {
            self.slices.clear();
            self.detector = Detector::default();
            self.gain = 1.0;
            self.reduction = f64::NAN;
            self.lift_db = f64::NAN;
            0
        };
        self.settings = Some(*settings);
        self.written = written;
        self.length = trace.len();

        // A compressor that listens to its own output is a loop: it needs smaller steps than the
        // trace has to stay as steady as it is at the rate of the sound.
        let turns = if settings.style == Style::Vintage {
            FEEDBACK_TURNS
        } else {
            1
        };
        let law = Law::new(settings, PER_SECOND * turns as f64);
        let makeup = 10f64.powf(settings.makeup_db / 20.0);
        let mix = settings.mix.clamp(0.0, 1.0);
        // The look-ahead: the sound comes this many steps after the gain that was worked out from
        // it. A compressor that listens to its own output cannot look ahead.
        let delay = if law.feedback {
            0
        } else {
            (settings.lookahead_ms.max(0.0) * 0.001 * PER_SECOND).round() as usize
        };
        for (index, step) in trace.iter().enumerate().skip(from) {
            let heard = Heard {
                peak: step.heard as f64,
                square: step.heard_power as f64,
            };
            let whole = Heard {
                peak: step.high.max(-step.low).max(0.0) as f64,
                square: step.power as f64,
            };
            let mut gain_db = 0.0;
            for _ in 0..turns {
                gain_db = self.detector.step(&law, heard, whole).0;
            }
            self.gain = 10f64.powf(gain_db / 20.0);
            // The gain moves within a step. Its extremes went out somewhere between the reduction
            // before and after; the lift is gone the moment a peak comes, so the lower one counts.
            let lift_db = self.detector.lift_db();
            let reduction = 10f64.powf((gain_db - lift_db) / 20.0);
            let between = if self.reduction.is_nan() {
                self.gain
            } else {
                (reduction + self.reduction) * 0.5 * 10f64.powf(lift_db.min(self.lift_db) / 20.0)
            };
            self.reduction = reduction;
            self.lift_db = lift_db;
            if index < run_up {
                continue;
            }
            let sound = if index >= delay {
                trace[index - delay]
            } else {
                Step::default()
            };
            let shape = |gain: f64| {
                if settings.delta {
                    1.0 - gain
                } else {
                    1.0 + (gain * makeup - 1.0) * mix
                }
            };
            let (factor, between) = if settings.bypass {
                (1.0, 1.0)
            } else {
                (shape(self.gain) as f32, shape(between) as f32)
            };
            let gain_db = if settings.bypass { 0.0 } else { gain_db };
            let ends = [sound.low * between, sound.high * between];
            self.slices.push(Slice {
                input: [sound.low, sound.high],
                output: [ends[0].min(ends[1]), ends[0].max(ends[1])],
                input_power: sound.power,
                output_power: sound.power * factor * factor,
                // Each for itself: a valley can be lifted while the gain is still on its way back.
                reduction_db: if settings.bypass {
                    0.0
                } else {
                    (gain_db - lift_db).min(0.0) as f32
                },
                lift_db: if settings.bypass { 0.0 } else { lift_db.max(0.0) as f32 },
            });
        }
    }
}

/// The whole picture of a trace at once.
pub fn simulate(settings: &Settings, trace: &[Step], run_up: usize, into: &mut Vec<Slice>) {
    let mut picture = Picture::default();
    picture.update(settings, trace, 0, run_up);
    *into = picture.slices;
}

/// What a stretch of sound measures, for the figures beside the scope. Levels in decibels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stats {
    pub input_peak: f32,
    pub input_average: f32,
    pub output_peak: f32,
    pub output_average: f32,
    /// Mean gain reduction while the compressor works, and the deepest (zero or less).
    pub mean_reduction: f32,
    pub deepest_reduction: f32,
    /// Share of the time the compressor works, 0 to 1.
    pub working: f32,
    /// The valleys: what plays at least 6 dB under the average level. Their level as the detector
    /// reads it and the gain reduction they get on average (zero or less); `None` when the sound
    /// has none to speak of.
    pub valleys: Option<Valleys>,
    /// How the level is spread over the time the sound plays: the level, in decibels, that the
    /// sound is above for 5 % of that time, then 10 %, and so on up to 95 %.
    pub above: [f32; SHARES],
}

/// Number of levels kept in [`Stats::above`], one every 5 % of the time.
pub const SHARES: usize = 19;
/// The level is read over stretches of this many slices, 3 ms: the time the detector holds a crest
/// for. Read slice by slice, a wave would count as quiet each time it goes through zero.
const CREST_SLICES: usize = 12;
/// Steps of the scale the levels are counted on, half a decibel each, from -96 dB up.
const LEVEL_STEPS: usize = 216;
const LEVEL_FLOOR_DB: f32 = -96.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Valleys {
    pub level: f32,
    pub reduction: f32,
    /// What all the controls together do to their level, in decibels: up or down.
    pub change: f32,
}

/// What is wrong with the controls when the valleys are pulled down with the peaks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Advice {
    /// The valleys are above the foot of the knee: they are compressed as well, by `reduction`
    /// decibels. A threshold around `suggested` would leave them alone.
    ThresholdTooLow { reduction: f32, suggested: f32 },
    /// The valleys are under the threshold, but the gain has no time to come back in them.
    GainStaysDown { reduction: f32 },
    /// With a slow attack, which is aimed at the body of the notes: the sound is above the
    /// threshold nearly all the time, so the gain never comes back. A threshold around
    /// `suggested` would let it.
    NeverUnder { suggested: f32 },
}

/// Valleys pulled down by less than this are left without a word, in decibels; and by less than
/// that when it is only the release that lingers in them, as any release does a little.
const VALLEYS_SPARED_DB: f32 = -1.0;
const RELEASE_SPARED_DB: f32 = -3.0;
/// From this attack on, the compressor lets the start of the notes through and works on what
/// follows: turning the valleys down is then what it is for.
pub const SLOW_ATTACK_MS: f64 = 15.0;
/// Place in [`Stats::above`] of the level the sound is above for 90 % of the time, and for 70 %.
const NEARLY_ALWAYS: usize = 17;
const MOST_OF_THE_TIME: usize = 13;

impl Stats {
    /// The level the sound is above for this share of the time it plays (0 to 1), in decibels: a
    /// threshold put there makes the compressor work for that share of the time.
    pub fn level_above(&self, share: f32) -> f32 {
        let place = (share * 20.0 - 1.0).clamp(0.0, (SHARES - 1) as f32);
        let under = place.floor() as usize;
        let over = (under + 1).min(SHARES - 1);
        self.above[under] + (self.above[over] - self.above[under]) * (place - under as f32)
    }

    /// Says so when the compressor turns everything down, the valleys with the peaks, instead of
    /// bringing the peaks towards the valleys.
    pub fn advice(&self, settings: &Settings) -> Option<Advice> {
        if settings.attack_ms >= SLOW_ATTACK_MS {
            // Aimed at the body of the notes: it has gone too far only once the sound is hardly
            // ever under the threshold.
            let too_low =
                !settings.bypass && settings.ratio > 1.0 && settings.threshold_db as f32 <= self.above[NEARLY_ALWAYS];
            // A little above the level it is over most of the time, to the half decibel.
            let suggested = ((self.above[MOST_OF_THE_TIME] + 1.0) * 2.0).ceil() / 2.0;
            return too_low.then_some(Advice::NeverUnder {
                suggested: suggested.min(0.0),
            });
        }
        let valleys = self.valleys?;
        if valleys.reduction > VALLEYS_SPARED_DB || settings.ratio <= 1.0 {
            return None;
        }
        let foot = (settings.threshold_db - settings.knee_db / 2.0) as f32;
        Some(if valleys.level > foot {
            // The foot of the knee a little above the valleys, to the half decibel.
            let suggested = valleys.level + 1.0 + settings.knee_db as f32 / 2.0;
            Advice::ThresholdTooLow {
                reduction: valleys.reduction,
                suggested: ((suggested * 2.0).ceil() / 2.0).min(0.0),
            }
        } else if valleys.reduction > RELEASE_SPARED_DB {
            return None;
        } else {
            Advice::GainStaysDown {
                reduction: valleys.reduction,
            }
        })
    }
}

const SILENCE_DB: f32 = -120.0;
/// Mean square of a step at -70 dB: under it, a pause.
const QUIET_POWER: f32 = 1e-7;

fn decibels(amplitude: f32) -> f32 {
    (20.0 * amplitude.max(1e-6).log10()).max(SILENCE_DB)
}

impl Stats {
    /// `None` when nothing but silence went in.
    pub fn of(slices: &[Slice]) -> Option<Stats> {
        let mut peaks = [0f32; 2];
        let mut powers = [0f64; 2];
        let mut sounding = 0usize;
        let (mut reduced, mut reduction, mut deepest) = (0usize, 0f64, 0f32);
        for slice in slices {
            peaks[0] = peaks[0].max(slice.input[1]).max(-slice.input[0]);
            peaks[1] = peaks[1].max(slice.output[1]).max(-slice.output[0]);
            // The pauses are left out of the average level: it is the level of what plays.
            if slice.input_power > QUIET_POWER {
                sounding += 1;
                powers[0] += slice.input_power as f64;
                powers[1] += slice.output_power as f64;
            }
            if slice.reduction_db < -0.1 {
                reduced += 1;
                reduction += slice.reduction_db as f64;
            }
            deepest = deepest.min(slice.reduction_db);
        }
        if peaks[0] < 1e-4 || sounding == 0 {
            return None;
        }
        // The valleys: a second pass, now that the average is known.
        let low = (powers[0] / sounding as f64 * 0.25) as f32;
        let (mut count, mut power, mut power_out, mut pulled) = (0usize, 0f64, 0f64, 0f64);
        for slice in slices {
            if slice.input_power > QUIET_POWER && slice.input_power < low {
                count += 1;
                power += slice.input_power as f64;
                power_out += slice.output_power as f64;
                pulled += slice.reduction_db as f64;
            }
        }
        let valleys = (count * 20 >= sounding).then(|| Valleys {
            // As the detector reads it: a sine reads 3 dB lower on average than at its peaks.
            level: decibels((power / count as f64).sqrt() as f32) + 3.0103,
            reduction: (pulled / count as f64) as f32,
            change: (10.0 * (power_out / power).max(1e-12).log10()) as f32,
        });
        let average = |power: f64| decibels((power / sounding.max(1) as f64).sqrt() as f32);
        // The spread of the level: how many stretches of sound reach each step of the scale.
        let mut counts = [0u32; LEVEL_STEPS];
        let mut stretches = 0u32;
        for stretch in slices.chunks(CREST_SLICES) {
            let power = stretch.iter().map(|slice| slice.input_power).sum::<f32>() / stretch.len() as f32;
            if power <= QUIET_POWER {
                continue;
            }
            let crest = stretch
                .iter()
                .fold(0f32, |crest, slice| crest.max(slice.input[1]).max(-slice.input[0]));
            let step = ((decibels(crest) - LEVEL_FLOOR_DB) * 2.0).round();
            counts[(step.max(0.0) as usize).min(LEVEL_STEPS - 1)] += 1;
            stretches += 1;
        }
        let mut above = [decibels(peaks[0]); SHARES];
        let (mut step, mut louder) = (LEVEL_STEPS, 0u32);
        for (index, level) in above.iter_mut().enumerate() {
            // Down the scale until this share of the stretches is at or above the step.
            let wanted = (stretches as f32 * (index + 1) as f32 * 0.05).ceil() as u32;
            while louder < wanted && step > 0 {
                step -= 1;
                louder += counts[step];
            }
            *level = LEVEL_FLOOR_DB + step as f32 * 0.5;
        }
        Some(Stats {
            input_peak: decibels(peaks[0]),
            input_average: average(powers[0]),
            output_peak: decibels(peaks[1]),
            output_average: average(powers[1]),
            mean_reduction: if reduced > 0 {
                (reduction / reduced as f64) as f32
            } else {
                0.0
            },
            deepest_reduction: deepest,
            working: reduced as f32 / slices.len() as f32,
            valleys,
            above,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compress::Compressor;

    fn frame(sample: f32) -> Frame {
        Frame {
            input: [sample, sample],
            heard: sample.abs(),
            ..Frame::default()
        }
    }

    #[test]
    fn a_step_keeps_the_extremes_and_the_power() {
        let scope = Scope::default();
        let mut collector = Collector::new(4.0 * PER_SECOND);
        for sample in [0.5, -1.0, 0.0, 0.5] {
            collector.add(&frame(sample), &scope);
        }
        let mut steps = Vec::new();
        assert_eq!(scope.read(1, &mut steps), 1);
        assert_eq!(
            steps,
            [Step {
                low: -1.0,
                high: 0.5,
                power: 0.375,
                heard: 1.0,
                heard_power: 0.375,
            }]
        );
    }

    #[test]
    fn the_steps_keep_time_at_any_sample_rate() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            let scope = Scope::default();
            let mut collector = Collector::new(rate);
            for _ in 0..(rate as usize * 3) {
                collector.add(&frame(0.1), &scope);
            }
            let mut steps = Vec::new();
            let written = scope.read(4, &mut steps);
            assert!((written as f64 - 3.0 * PER_SECOND).abs() <= 1.0, "{rate}: {written}");
        }
    }

    #[test]
    fn the_last_steps_come_oldest_first_and_the_ring_turns_over() {
        let scope = Scope::default();
        let mut collector = Collector::new(PER_SECOND);
        let mut steps = Vec::new();
        collector.add(&frame(0.5), &scope);
        scope.read(3, &mut steps);
        assert_eq!(steps[0], Step::default());
        assert_eq!(steps[2].high, 0.5);
        for index in 0..LENGTH + 5 {
            collector.add(&frame(index as f32), &scope);
        }
        scope.read(2, &mut steps);
        assert_eq!(steps[0].high, (LENGTH + 3) as f32);
        assert_eq!(steps[1].high, (LENGTH + 4) as f32);
        scope.read(LENGTH * 2, &mut steps);
        assert_eq!(steps.len(), LENGTH);
    }

    /// Bursts of a tone at uneven levels, a second and a half of them.
    fn bursts() -> Vec<f32> {
        (0..72_000)
            .map(|n| {
                let time = n as f64 / 48_000.0;
                let since = time % 0.25;
                let level = [0.9, 0.3, 0.6, 0.15][(time / 0.25) as usize % 4];
                (level * (-since * 9.0).exp() * (std::f64::consts::TAU * 220.0 * time).sin()) as f32
            })
            .collect()
    }

    /// The trace of a signal and what the compressor really made of it, step by step: the deepest
    /// gain and the highest output sample.
    fn through(settings: &Settings, input: &[f32]) -> (Vec<Step>, Vec<(f32, f32)>) {
        let scope = Scope::default();
        let mut collector = Collector::new(48_000.0);
        let mut compressor = Compressor::new(48_000.0);
        compressor.reset();
        let mut output = input.to_vec();
        let mut real = vec![(0f32, 0f32); input.len() / 12];
        let mut index = 0;
        compressor.process(settings, &mut [&mut output[..]], |frame| {
            collector.add(frame, &scope);
            let slot = &mut real[index / 12];
            *slot = (slot.0.min(frame.reduction_db), slot.1.max(frame.out[0].abs()));
            index += 1;
        });
        let mut trace = Vec::new();
        scope.read(real.len(), &mut trace);
        (trace, real)
    }

    /// The same bursts, of a high tone or of noise.
    fn bright_bursts(noise: bool) -> Vec<f32> {
        let mut seed = 12345u32;
        bursts()
            .iter()
            .enumerate()
            .map(|(n, &low)| {
                let time = n as f64 / 48_000.0;
                let envelope = low as f64 / (std::f64::consts::TAU * 220.0 * time).sin().abs().max(1e-9);
                let level = envelope.abs().min(0.9);
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let wave = if noise {
                    (seed >> 8) as f64 / (1u32 << 23) as f64 - 1.0
                } else {
                    (std::f64::consts::TAU * 3000.0 * time).sin()
                };
                (level * wave) as f32
            })
            .collect()
    }

    #[test]
    fn the_picture_shows_what_the_compressor_does() {
        for (input, kind) in [
            (bursts(), "low"),
            (bright_bursts(false), "high"),
            (bright_bursts(true), "noise"),
        ] {
            for style in [Style::Clean, Style::Velvet, Style::Vintage] {
                for (attack_ms, release_ms, lookahead_ms) in [(10.0, 150.0, 0.0), (1.0, 40.0, 0.0), (30.0, 400.0, 5.0)]
                {
                    let settings = Settings {
                        style,
                        threshold_db: -24.0,
                        ratio: 4.0,
                        attack_ms,
                        release_ms,
                        lookahead_ms,
                        makeup_db: 3.0,
                        sidechain_hz: 150.0,
                        ..Settings::default()
                    };
                    let (trace, real) = through(&settings, &input);
                    let mut picture = Vec::new();
                    simulate(&settings, &trace, 0, &mut picture);
                    assert_eq!(picture.len(), real.len());
                    // After the first quarter of a second, the gain agrees to a tenth of a decibel on
                    // the whole. At the worst moment it is further off: a step of the picture lasts
                    // several samples and a very short attack moves the gain within one.
                    let mut worst = (0f32, 0f32);
                    let mut total = 0f32;
                    for (slice, &(gain, peak)) in picture.iter().zip(&real).skip(1000) {
                        let off = (slice.reduction_db - gain).abs();
                        total += off;
                        worst.0 = worst.0.max(off);
                        let shown = slice.output[1].max(-slice.output[0]);
                        worst.1 = worst.1.max((shown - peak).abs());
                    }
                    let mean = total / (picture.len() - 1000) as f32;
                    let context = format!(
                        "{kind} {style:?} {attack_ms} {release_ms}: mean {mean} dB, worst {} dB",
                        worst.0
                    );
                    assert!(mean < 0.15, "{context}");
                    assert!(worst.0 < 2.0, "{context}");
                    assert!(worst.1 < 0.25, "{context}: {}", worst.1);
                    assert!(picture.iter().any(|slice| slice.reduction_db < -6.0));
                }
            }
        }
    }

    #[test]
    fn a_hit_after_a_lifted_valley_is_not_drawn_higher_than_it_is() {
        let input = bursts();
        for style in [Style::Clean, Style::Velvet, Style::Vintage] {
            let settings = Settings {
                style,
                threshold_db: -12.0,
                attack_ms: 3.0,
                release_ms: 50.0,
                lift_db: 12.0,
                ..Settings::default()
            };
            let (trace, real) = through(&settings, &input);
            let mut picture = Vec::new();
            simulate(&settings, &trace, 0, &mut picture);
            let drawn = picture
                .iter()
                .skip(1000)
                .fold(0f32, |peak, slice| peak.max(slice.output[1]));
            let heard = real.iter().skip(1000).fold(0f32, |peak, &(_, out)| peak.max(out));
            assert!((drawn - heard).abs() < 0.08, "{style:?}: drawn {drawn}, heard {heard}");
        }
    }

    #[test]
    fn the_picture_holds_at_the_hardest_settings() {
        let input = bursts();
        for style in [Style::Clean, Style::Velvet, Style::Vintage] {
            for sidechain_hz in [20.0, 400.0] {
                let settings = Settings {
                    style,
                    threshold_db: -40.0,
                    ratio: 20.0,
                    attack_ms: 0.05,
                    release_ms: 5.0,
                    sidechain_hz,
                    lift_db: 12.0,
                    ..Settings::default()
                };
                let (trace, real) = through(&settings, &input);
                let mut picture = Vec::new();
                simulate(&settings, &trace, 0, &mut picture);
                let total: f32 = picture
                    .iter()
                    .zip(&real)
                    .skip(1000)
                    .map(|(slice, &(gain, _))| (slice.reduction_db + slice.lift_db - gain).abs())
                    .sum();
                let mean = total / (picture.len() - 1000) as f32;
                assert!(mean < 1.0, "{style:?} {sidechain_hz}: {mean}");
            }
        }
    }

    #[test]
    fn the_picture_follows_the_controls_on_the_same_trace() {
        let (trace, _) = through(&Settings::default(), &bursts());
        let mut picture = Vec::new();
        let peak = |picture: &[Slice]| picture.iter().fold(0f32, |peak, slice| peak.max(slice.output[1]));
        let deepest = |picture: &[Slice]| picture.iter().fold(0f32, |low, slice| low.min(slice.reduction_db));
        let base = Settings {
            threshold_db: -20.0,
            ..Settings::default()
        };
        simulate(&base, &trace, 0, &mut picture);
        let (plain_peak, plain_deepest) = (peak(&picture), deepest(&picture));
        // A lower threshold takes more off; a faster attack catches more of the peaks.
        simulate(
            &Settings {
                threshold_db: -40.0,
                ..base
            },
            &trace,
            0,
            &mut picture,
        );
        assert!(deepest(&picture) < plain_deepest - 6.0);
        simulate(&Settings { attack_ms: 0.1, ..base }, &trace, 0, &mut picture);
        assert!(peak(&picture) < plain_peak * 0.8);
        // The gain raises the whole wave, the blend brings the untouched one back.
        simulate(&Settings { makeup_db: 6.0, ..base }, &trace, 0, &mut picture);
        assert!((peak(&picture) / plain_peak - 1.995).abs() < 0.01);
        simulate(&Settings { mix: 0.0, ..base }, &trace, 0, &mut picture);
        assert!(picture.iter().all(|slice| slice.input == slice.output));
        // A longer release keeps the gain down between the hits.
        let resting = |picture: &[Slice]| picture[1900].reduction_db;
        simulate(
            &Settings {
                release_ms: 30.0,
                ..base
            },
            &trace,
            0,
            &mut picture,
        );
        let short = resting(&picture);
        simulate(
            &Settings {
                release_ms: 1500.0,
                ..base
            },
            &trace,
            0,
            &mut picture,
        );
        assert!(resting(&picture) < short - 2.0, "{} {short}", resting(&picture));
        // Carried on step by step while the sound scrolls, the picture is the same as worked out
        // at once; a control that moves starts it again.
        let mut scrolling = Picture::default();
        let window = 2000;
        for end in (window..trace.len()).step_by(37) {
            scrolling.update(&base, &trace[end - window..end], end as u64, 400);
        }
        let end = (window..trace.len()).step_by(37).next_back().unwrap();
        simulate(&base, &trace[..end], end - window + 400, &mut picture);
        assert_eq!(scrolling.slices.len(), picture.len());
        for (carried, whole) in scrolling.slices.iter().zip(&picture) {
            assert!((carried.reduction_db - whole.reduction_db).abs() < 0.05);
        }
        let louder = Settings { makeup_db: 6.0, ..base };
        scrolling.update(&louder, &trace[end - window..end], end as u64, 400);
        simulate(&louder, &trace[end - window..end], 400, &mut picture);
        assert_eq!(scrolling.slices, picture);
        // The run-up is worked through but not shown.
        simulate(&base, &trace, 1000, &mut picture);
        assert_eq!(picture.len(), trace.len() - 1000);
    }
}

#[cfg(test)]
mod stats_tests {
    use super::*;

    #[test]
    fn silence_measures_nothing() {
        assert_eq!(Stats::of(&[Slice::default(); 10]), None);
        assert_eq!(Stats::of(&[]), None);
    }

    #[test]
    fn a_stretch_is_measured_in_and_out() {
        let loud = Slice {
            input: [-1.0, 0.5],
            output: [-0.5, 0.25],
            input_power: 0.25,
            output_power: 0.0625,
            reduction_db: -6.0,
            lift_db: 0.0,
        };
        let quiet = Slice {
            input: [-0.1, 0.1],
            output: [-0.1, 0.1],
            input_power: 0.0,
            output_power: 0.0,
            reduction_db: 0.0,
            lift_db: 0.0,
        };
        let stats = Stats::of(&[loud, quiet, quiet, loud]).unwrap();
        assert!(stats.input_peak.abs() < 1e-4);
        assert!((stats.output_peak + 6.0206).abs() < 1e-3);
        // Mean square 0.25 in while it plays, a quarter of it out: the pauses do not count.
        assert!((stats.input_average + 6.0206).abs() < 1e-3);
        assert!((stats.output_average + 12.0412).abs() < 1e-3);
        assert_eq!(
            (stats.mean_reduction, stats.deepest_reduction, stats.working),
            (-6.0, -6.0, 0.5)
        );
    }
    /// A second of a note that goes from loud to quiet, measured with these controls.
    fn measured(settings: &Settings) -> Stats {
        let input: Vec<f32> = (0..96_000)
            .map(|n| {
                let time = n as f64 / 48_000.0;
                let level = if time % 0.5 < 0.1 { 0.8 } else { 0.08 };
                (level * (std::f64::consts::TAU * 440.0 * time).sin()) as f32
            })
            .collect();
        let scope = Scope::default();
        let mut collector = Collector::new(48_000.0);
        let mut compressor = crate::compress::Compressor::new(48_000.0);
        compressor.reset();
        let mut output = input.clone();
        compressor.process(settings, &mut [&mut output[..]], |frame| collector.add(frame, &scope));
        let mut trace = Vec::new();
        scope.read(8000, &mut trace);
        let mut picture = Vec::new();
        simulate(settings, &trace, 2000, &mut picture);
        Stats::of(&picture).unwrap()
    }

    #[test]
    fn a_threshold_under_the_valleys_is_pointed_out() {
        // Peaks at -2 dB, valleys at -22 dB.
        let settings = Settings {
            threshold_db: -36.0,
            release_ms: 40.0,
            ..Settings::default()
        };
        let stats = measured(&settings);
        let Some(Advice::ThresholdTooLow { reduction, suggested }) = stats.advice(&settings) else {
            panic!("{:?}", stats.advice(&settings));
        };
        assert!(reduction < -6.0, "{reduction}");
        // Peaks and valleys both go down.
        let valleys = stats.valleys.unwrap();
        assert!((valleys.change - valleys.reduction).abs() < 0.5, "{valleys:?}");
        assert!(
            stats.output_peak - stats.input_peak < -6.0 && valleys.change < -6.0,
            "{stats:?}"
        );
        // Bypassed, nothing moves and nothing is said.
        let bypassed = Settings {
            bypass: true,
            ..settings
        };
        let untouched = measured(&bypassed);
        assert_eq!(untouched.output_peak, untouched.input_peak);
        assert!(untouched.valleys.unwrap().change.abs() < 1e-4);
        assert_eq!(untouched.advice(&bypassed), None);
        assert!((-19.0..=-16.0).contains(&suggested), "{suggested}");
        // With the threshold where it says, nothing is said any more.
        let better = Settings {
            threshold_db: suggested as f64,
            ..settings
        };
        assert_eq!(measured(&better).advice(&better), None);
    }

    #[test]
    fn a_gain_that_stays_down_in_the_valleys_is_pointed_out() {
        let settings = Settings {
            threshold_db: -12.0,
            release_ms: 2000.0,
            ..Settings::default()
        };
        let stats = measured(&settings);
        assert!(
            matches!(stats.advice(&settings), Some(Advice::GainStaysDown { .. })),
            "{stats:?}"
        );
        let faster = Settings {
            release_ms: 60.0,
            ..settings
        };
        assert_eq!(measured(&faster).advice(&faster), None);
    }
    #[test]
    fn a_slow_attack_is_only_warned_once_the_sound_is_never_under_the_threshold() {
        // Peaks at -2 dB for a fifth of the time, valleys at -22 dB.
        let aimed_at_the_body = Settings {
            threshold_db: -20.0,
            attack_ms: 30.0,
            release_ms: 300.0,
            ..Settings::default()
        };
        // The valleys are held down, which is what a slow attack is for: nothing is said.
        let stats = measured(&aimed_at_the_body);
        assert!(stats.valleys.unwrap().reduction < -3.0, "{stats:?}");
        assert_eq!(stats.advice(&aimed_at_the_body), None);
        // The same controls with a fast attack flatten everything, and that is said.
        let fast = Settings {
            attack_ms: 1.0,
            ..aimed_at_the_body
        };
        assert!(measured(&fast).advice(&fast).is_some());
        // Under the valleys, the sound is always above the threshold: too far, even so.
        let too_low = Settings {
            threshold_db: -30.0,
            ..aimed_at_the_body
        };
        let Some(Advice::NeverUnder { suggested }) = measured(&too_low).advice(&too_low) else {
            panic!("{:?}", measured(&too_low).advice(&too_low));
        };
        assert!((-22.0..=-20.0).contains(&suggested), "{suggested}");
        // With the threshold where it says, nothing is said any more.
        let better = Settings {
            threshold_db: suggested as f64,
            ..too_low
        };
        assert_eq!(measured(&better).advice(&better), None);
        let bypassed = Settings {
            bypass: true,
            ..too_low
        };
        assert_eq!(measured(&bypassed).advice(&bypassed), None);
    }

    /// The figures of the card against the same things measured on the sound as really processed,
    /// sample by sample.
    #[test]
    fn the_figures_agree_with_the_sound_as_processed() {
        let mut seed = 7u32;
        let input: Vec<f32> = (0..144_000)
            .map(|n| {
                let time = n as f64 / 48_000.0;
                let since = time % 0.4;
                let level = [0.9, 0.5, 0.7][(time / 0.4) as usize % 3] * (-since * 12.0).exp() + 0.03;
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let noise = (seed >> 8) as f64 / (1u32 << 23) as f64 - 1.0;
                (level * (0.7 * (std::f64::consts::TAU * 330.0 * time).sin() + 0.3 * noise)) as f32
            })
            .collect();
        let base = Settings {
            threshold_db: -24.0,
            ratio: 4.0,
            ..Settings::default()
        };
        let cases = [
            base,
            Settings { makeup_db: 6.0, ..base },
            Settings { lift_db: 12.0, ..base },
            Settings {
                lift_db: 12.0,
                release_ms: 600.0,
                ..base
            },
            Settings {
                style: Style::Velvet,
                lift_db: 6.0,
                ..base
            },
            Settings {
                style: Style::Vintage,
                makeup_db: 3.0,
                ..base
            },
            Settings {
                threshold_db: -45.0,
                ..base
            },
            Settings { mix: 0.5, ..base },
            Settings {
                lookahead_ms: 5.0,
                attack_ms: 1.0,
                ..base
            },
        ];
        for settings in cases {
            let scope = Scope::default();
            let mut collector = Collector::new(48_000.0);
            let mut compressor = crate::compress::Compressor::new(48_000.0);
            compressor.reset();
            let mut output = input.clone();
            let mut gains = Vec::new();
            compressor.process(&settings, &mut [&mut output[..]], |frame| {
                collector.add(frame, &scope);
                gains.push(frame.reduction_db);
            });
            let mut trace = Vec::new();
            scope.read(12_000, &mut trace);
            let mut picture = Vec::new();
            simulate(&settings, &trace, 2000, &mut picture);
            let stats = Stats::of(&picture).unwrap();

            // The same on the samples: the last two and a half seconds, the output set back by the
            // look-ahead so that it faces its input.
            let delay = compressor.latency(&settings);
            let from = 24_000;
            let dry = &input[from..input.len() - delay];
            let wet = &output[from + delay..];
            let db = |x: f64| 20.0 * x.max(1e-9).log10();
            let peak = |samples: &[f32]| db(samples.iter().fold(0f32, |most, x| most.max(x.abs())) as f64);
            let context = format!("{settings:?}");
            assert!((stats.input_peak as f64 - peak(dry)).abs() < 0.05, "{context}");
            assert!(
                (stats.output_peak as f64 - peak(wet)).abs() < 0.75,
                "peaks out {} against {}: {context}",
                stats.output_peak,
                peak(wet)
            );
            // Valleys: steps of twelve samples under a quarter of the mean power.
            let power = |samples: &[f32]| samples.iter().map(|x| (x * x) as f64).sum::<f64>() / samples.len() as f64;
            let mean = power(dry);
            let (mut low_in, mut low_out, mut count) = (0.0, 0.0, 0);
            for (a, b) in dry.as_chunks::<12>().0.iter().zip(wet.as_chunks::<12>().0) {
                if power(a) < mean * 0.25 && power(a) > 1e-7 {
                    low_in += power(a);
                    low_out += power(b);
                    count += 1;
                }
            }
            let valleys = stats.valleys.unwrap();
            let level = 10.0 * (low_in / count as f64).log10() + 3.0103;
            let change = 10.0 * (low_out / low_in).log10();
            assert!(
                (valleys.level as f64 - level).abs() < 0.3,
                "valleys {} against {level}: {context}",
                valleys.level
            );
            assert!(
                (valleys.change as f64 - change).abs() < 0.5,
                "valleys change {} against {change}: {context}",
                valleys.change
            );
            // Reduction: the deepest, and the mean while the gain is down.
            let gains = &gains[from..];
            let deepest = gains.iter().fold(0f32, |low, &gain| low.min(gain));
            let down: Vec<f32> = gains.iter().copied().filter(|&gain| gain < -0.1).collect();
            let mean_down = down.iter().sum::<f32>() / down.len().max(1) as f32;
            println!(
                "deepest {} / {deepest}, mean {} / {mean_down}, share {} / {}",
                stats.deepest_reduction,
                stats.mean_reduction,
                stats.working,
                down.len() as f32 / gains.len() as f32
            );
            // With a lift the meter of the plugin reads both together; the card keeps them apart.
            if settings.lift_db == 0.0 {
                assert!((stats.deepest_reduction - deepest).abs() < 0.5, "deepest: {context}");
                assert!((stats.mean_reduction - mean_down).abs() < 0.5, "mean: {context}");
            }
        }
    }
}
