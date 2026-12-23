//! The compressor: a detector, a gain computer with a soft knee, attack, hold and release, an
//! optional look-ahead, make-up gain and a dry/wet blend. Both channels always get the same gain.

/// How the level is read and how the gain comes back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Reads the peaks of the input and does exactly what the controls say.
    Clean,
    /// Reads the average level; after a long or deep reduction, part of it is let go slowly, so the
    /// level does not pump.
    Velvet,
    /// Reads the average level of its own output, as old compressors did: the reduction limits
    /// itself, the attack is rounder and the release depends on what is played.
    Vintage,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub style: Style,
    pub threshold_db: f64,
    pub ratio: f64,
    pub knee_db: f64,
    pub attack_ms: f64,
    pub release_ms: f64,
    pub hold_ms: f64,
    /// The most gain that may be taken off, in decibels.
    pub range_db: f64,
    /// The most gain given to what is under the threshold, in decibels: the valleys come up.
    pub lift_db: f64,
    pub lookahead_ms: f64,
    /// Lows below this frequency are kept out of the detector; 20 Hz or less turns it off.
    pub sidechain_hz: f64,
    pub makeup_db: f64,
    pub mix: f64,
    /// Plays what the compressor takes off instead of what it leaves.
    pub delta: bool,
    /// Lets the sound through as it came, only later by the look-ahead: to compare by ear.
    pub bypass: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            style: Style::Clean,
            threshold_db: -18.0,
            ratio: 4.0,
            knee_db: 6.0,
            attack_ms: 10.0,
            release_ms: 150.0,
            hold_ms: 0.0,
            range_db: 60.0,
            lift_db: 0.0,
            lookahead_ms: 0.0,
            sidechain_hz: 20.0,
            makeup_db: 0.0,
            mix: 1.0,
            delta: false,
            bypass: false,
        }
    }
}

pub const MAX_LOOKAHEAD_MS: f64 = 20.0;
/// Below this level the detector reads silence.
pub const FLOOR_DB: f64 = -120.0;
/// The detector of the average level looks back over this long.
const RMS_MS: f64 = 8.0;
/// A sine reads this much lower on average than at its peaks: added back, so that the threshold
/// means the same in every style.
const RMS_TO_PEAK_DB: f64 = 3.0103;
/// Make-up gain and blend glide over this long, so that turning them does not click.
const GLIDE_MS: f64 = 20.0;

/// Gain in decibels (zero or less) for a level, with `slope` decibels of gain per decibel above the
/// threshold (negative) and a knee `knee_db` wide centred on the threshold.
fn curve(level_db: f64, threshold_db: f64, knee_db: f64, slope: f64, range_db: f64) -> f64 {
    let over = level_db - threshold_db;
    let gain = if 2.0 * over <= -knee_db {
        0.0
    } else if knee_db > 0.0 && 2.0 * over < knee_db {
        slope * (over + knee_db / 2.0).powi(2) / (2.0 * knee_db)
    } else {
        slope * over
    };
    gain.max(-range_db)
}

/// The same gain, worked out from the level that comes out instead of the one that goes in: what
/// a compressor that listens to its own output has to apply to settle on [`curve`].
fn curve_fed(out_db: f64, threshold_db: f64, knee_db: f64, slope: f64, range_db: f64) -> f64 {
    if slope >= 0.0 {
        return 0.0;
    }
    // How far the output is above the foot of the knee.
    let above = out_db - threshold_db + knee_db / 2.0;
    let gain = if above <= 0.0 {
        0.0
    } else if knee_db > 0.0 && above < knee_db * (1.0 + slope / 2.0) {
        // The input level that gives this output within the knee.
        let into = (-1.0 + (1.0 + 2.0 * slope * above / knee_db).max(0.0).sqrt()) * knee_db / slope;
        above - into
    } else {
        slope / (1.0 + slope) * (out_db - threshold_db)
    };
    gain.max(-range_db)
}

/// Sound this far under the threshold gets the whole lift; further down it is given less and less,
/// so that the noise between the notes does not come up with the valleys.
const LIFT_REACH_DB: f64 = 40.0;
const LIFT_FADE_DB: f64 = 15.0;

/// Gain in decibels (zero or more) given to a level under the knee: half a decibel per decibel
/// under it, `lift_db` at most.
fn lift(level_db: f64, threshold_db: f64, knee_db: f64, lift_db: f64) -> f64 {
    if lift_db <= 0.0 {
        return 0.0;
    }
    let under = threshold_db - knee_db / 2.0 - level_db;
    let gain = (0.5 * under).clamp(0.0, lift_db);
    let beyond = under - LIFT_REACH_DB;
    gain * (1.0 - beyond / LIFT_FADE_DB).clamp(0.0, 1.0)
}

/// The gain the compressor settles at for a steady input level: what the transfer curve shows.
pub fn static_gain_db(level_db: f64, settings: &Settings) -> f64 {
    curve(
        level_db,
        settings.threshold_db,
        settings.knee_db,
        1.0 / settings.ratio.max(1.0) - 1.0,
        settings.range_db,
    ) + lift(level_db, settings.threshold_db, settings.knee_db, settings.lift_db)
}

/// Coefficient of a one-pole glide that covers 90 % of a step in `ms`.
fn glide(ms: f64, sample_rate: f64) -> f64 {
    if ms <= 0.0 {
        0.0
    } else {
        (-std::f64::consts::LN_10 / (ms * 0.001 * sample_rate)).exp()
    }
}

/// Second-order high-pass (Butterworth), for the detector only.
#[derive(Clone, Copy, Default)]
struct HighPass {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}

impl HighPass {
    fn set(&mut self, hz: f64, sample_rate: f64) {
        let w = std::f64::consts::TAU * (hz / sample_rate).min(0.45);
        let (sin, cos) = w.sin_cos();
        let alpha = sin / std::f64::consts::SQRT_2;
        let a0 = 1.0 + alpha;
        self.b = [(1.0 + cos) / 2.0 / a0, -(1.0 + cos) / a0, (1.0 + cos) / 2.0 / a0];
        self.a = [-2.0 * cos / a0, (1.0 - alpha) / a0];
    }

    fn process(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

/// What one sample went through, for the meters and the display.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    /// The input as it came, and what the detector would hear of it (the louder channel, the lows
    /// left out if asked), whatever the style.
    pub input: [f32; 2],
    pub heard: f32,
    /// The input, delayed by the look-ahead: in step with `out`.
    pub dry: [f32; 2],
    pub out: [f32; 2],
    /// Gain of the compressor in decibels, make-up gain left out: below zero where it takes gain
    /// off, above where it lifts a valley.
    pub reduction_db: f32,
    /// Level the detector read, in decibels.
    pub level_db: f32,
}

/// A peak is held this long and then let go over that long, so that a wave is read at its crests
/// and not at each of its crossings of zero.
const PEAK_HOLD_MS: f64 = 3.0;
const PEAK_FALL_MS: f64 = 2.0;

/// The controls as the detector uses them, at the rate it is run at: the sample rate for the
/// sound, a few thousand steps per second for the display, which works out the same gain from a
/// trace of the input.
#[derive(Clone, Copy, Debug)]
pub struct Law {
    pub feedback: bool,
    average: bool,
    velvet: bool,
    slope: f64,
    attack: f64,
    release: f64,
    slow_attack: f64,
    slow_release: f64,
    rms: f64,
    hold: u32,
    peak_hold: u32,
    whole_hold: u32,
    peak_fall: f64,
    threshold_db: f64,
    knee_db: f64,
    range_db: f64,
    lift_db: f64,
}

impl Law {
    pub fn new(settings: &Settings, rate: f64) -> Self {
        let feedback = settings.style == Style::Vintage;
        let ratio = settings.ratio.max(1.0);
        // A loop that reacts faster than it can hear itself would flutter.
        let attack_ms = if feedback {
            settings.attack_ms.max(0.5)
        } else {
            settings.attack_ms
        };
        let ahead_ms = if feedback {
            0.0
        } else {
            settings.lookahead_ms.clamp(0.0, MAX_LOOKAHEAD_MS)
        };
        Self {
            feedback,
            average: settings.style != Style::Clean,
            velvet: settings.style == Style::Velvet,
            slope: 1.0 / ratio - 1.0,
            attack: glide(attack_ms, rate),
            release: glide(settings.release_ms, rate),
            slow_attack: glide(attack_ms * 4.0 + 5.0, rate),
            slow_release: glide(settings.release_ms * 6.0, rate),
            rms: glide(RMS_MS, rate),
            // The sound comes out later by the look-ahead: the gain waits that long before it comes
            // back, and so does the lift, or the end of each note would get both too early.
            hold: ((settings.hold_ms.max(0.0) + ahead_ms) * 0.001 * rate) as u32,
            peak_hold: (PEAK_HOLD_MS * 0.001 * rate).round() as u32,
            whole_hold: ((PEAK_HOLD_MS + ahead_ms) * 0.001 * rate).round() as u32,
            peak_fall: glide(PEAK_FALL_MS, rate),
            threshold_db: settings.threshold_db,
            knee_db: settings.knee_db,
            range_db: settings.range_db,
            lift_db: settings.lift_db,
        }
    }
}

/// The crest of a wave: up at once, held, then let go.
#[derive(Clone, Copy, Debug, Default)]
struct Crest {
    value: f64,
    hold: u32,
}

impl Crest {
    fn step(&mut self, law: &Law, peak: f64, hold: u32) -> f64 {
        if peak >= self.value {
            self.value = peak;
            self.hold = hold;
        } else if self.hold > 0 {
            self.hold -= 1;
        } else {
            self.value = peak + (self.value - peak) * law.peak_fall;
            if self.value < 1e-9 {
                self.value = 0.0;
            }
        }
        self.value
    }
}

fn decibels(amplitude: f64) -> f64 {
    (20.0 * amplitude.max(1e-12).log10()).max(FLOOR_DB)
}

/// What the detector is given for one step: the highest level during it and its mean square (for
/// a single sample, the square of the peak).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heard {
    pub peak: f64,
    pub square: f64,
}

impl Heard {
    pub fn sample(peak: f64) -> Self {
        Self {
            peak,
            square: peak * peak,
        }
    }
}

/// The part of the compressor that decides the gain: level, curve, attack, hold and release.
#[derive(Clone, Copy, Debug, Default)]
pub struct Detector {
    mean_square: f64,
    crest: Crest,
    /// The same for the input as it is, lows and all: what the lift goes by.
    whole_mean_square: f64,
    whole_crest: Crest,
    /// Gain in decibels: the one that follows the controls, and the slow one of [`Style::Velvet`].
    gain_db: f64,
    slow_db: f64,
    hold: u32,
    lift_db: f64,
}

impl Detector {
    /// One step. `heard` is the input as the detector hears it (the lows left out if asked) and
    /// `whole` the input as it is. Returns the gain and the input level read, in decibels.
    pub fn step(&mut self, law: &Law, heard: Heard, whole: Heard) -> (f64, f64) {
        // Listening to its own output, the detector hears the input at the gain it has just set.
        let fed_db = if law.feedback { self.gain_db } else { 0.0 };
        self.mean_square = heard.square + (self.mean_square - heard.square) * law.rms + 1e-30;
        let crest = self.crest.step(law, heard.peak, law.peak_hold);
        let input_db = if law.average {
            (10.0 * self.mean_square.log10() + RMS_TO_PEAK_DB).max(FLOOR_DB)
        } else {
            decibels(crest)
        };

        let target = if law.feedback {
            curve_fed(
                input_db + fed_db,
                law.threshold_db,
                law.knee_db,
                law.slope,
                law.range_db,
            )
        } else {
            curve(input_db, law.threshold_db, law.knee_db, law.slope, law.range_db)
        };
        // At the target too: the hold starts when the level lets go, not once the gain has arrived.
        if target <= self.gain_db {
            self.gain_db = target + (self.gain_db - target) * law.attack;
            self.hold = law.hold;
        } else if self.hold > 0 {
            self.hold -= 1;
        } else {
            self.gain_db = target + (self.gain_db - target) * law.release;
        }
        // Arrived: no endless tail of ever smaller numbers.
        if (self.gain_db - target).abs() < 1e-7 {
            self.gain_db = target;
        }
        let mut gain_db = self.gain_db;
        if law.velvet {
            let half = target * 0.5;
            let coefficient = if half < self.slow_db {
                law.slow_attack
            } else {
                law.slow_release
            };
            self.slow_db = half + (self.slow_db - half) * coefficient;
            if self.slow_db > -1e-7 {
                self.slow_db = 0.0;
            }
            gain_db = gain_db.min(self.slow_db);
        }
        (gain_db + self.lift(law, whole), input_db)
    }

    /// The part of the last gain that was a lift, in decibels.
    pub fn lift_db(&self) -> f64 {
        self.lift_db
    }

    /// The gain given to a valley. It goes by the average level of the input as it is: a wave goes
    /// through zero twice a cycle and is no valley for that, and a bass kept out of the detector
    /// is none either. It comes up as slowly as the gain comes back, but is taken away the moment a
    /// peak arrives: a lifted peak never goes over the foot of the knee.
    fn lift(&mut self, law: &Law, whole: Heard) -> f64 {
        if law.lift_db <= 0.0 {
            self.lift_db = 0.0;
            return 0.0;
        }
        self.whole_mean_square = whole.square + (self.whole_mean_square - whole.square) * law.rms + 1e-30;
        let crest_db = decibels(self.whole_crest.step(law, whole.peak, law.whole_hold));
        let average_db = (10.0 * self.whole_mean_square.log10() + RMS_TO_PEAK_DB).max(FLOOR_DB);
        let target = lift(average_db, law.threshold_db, law.knee_db, law.lift_db);
        let coefficient = if target < self.lift_db { law.attack } else { law.release };
        self.lift_db = target + (self.lift_db - target) * coefficient;
        if (self.lift_db - target).abs() < 1e-7 {
            self.lift_db = target;
        }
        let room = (law.threshold_db - law.knee_db / 2.0 - crest_db).max(0.0);
        self.lift_db = self.lift_db.min(room);
        self.lift_db
    }
}

/// A delay in front of the compressor, which makes up for the look-ahead that is not used: the
/// plugin is then late by the same time whatever the look-ahead. A host only learns of a new delay
/// by restarting the processing, so the delay must not follow a control.
pub struct Padding {
    lines: [Vec<f32>; 2],
    write: usize,
}

impl Padding {
    /// Delay of the whole plugin, in samples: the longest look-ahead.
    pub fn total(sample_rate: f64) -> usize {
        (MAX_LOOKAHEAD_MS * 0.001 * sample_rate).round() as usize
    }

    pub fn new(sample_rate: f64) -> Self {
        let length = Self::total(sample_rate) + 1;
        Self {
            lines: [vec![0.0; length], vec![0.0; length]],
            write: 0,
        }
    }

    pub fn reset(&mut self) {
        for line in &mut self.lines {
            line.fill(0.0);
        }
    }

    /// Delays a block in place by `delay` samples, the longest look-ahead at most.
    pub fn process(&mut self, channels: &mut [&mut [f32]], delay: usize) {
        let count = channels.len().min(2);
        let length = channels[..count].iter().map(|channel| channel.len()).min().unwrap_or(0);
        let size = self.lines[0].len();
        let delay = delay.min(size - 1);
        for index in 0..length {
            let read = (self.write + size - delay) % size;
            for (channel, line) in channels[..count].iter_mut().zip(self.lines.iter_mut()) {
                line[self.write] = channel[index];
                channel[index] = line[read];
            }
            self.write = (self.write + 1) % size;
        }
    }
}

pub struct Compressor {
    sample_rate: f64,
    /// The detector filter of each channel.
    filters: [HighPass; 2],
    filter_hz: f64,
    detector: Detector,
    delay: [Vec<f32>; 2],
    write: usize,
    makeup: f64,
    mix: f64,
}

impl Compressor {
    pub fn new(sample_rate: f64) -> Self {
        let length = (MAX_LOOKAHEAD_MS * 0.001 * sample_rate).ceil() as usize + 2;
        Self {
            sample_rate,
            filters: [HighPass::default(); 2],
            filter_hz: 0.0,
            detector: Detector::default(),
            delay: [vec![0.0; length], vec![0.0; length]],
            write: 0,
            makeup: 1.0,
            mix: 1.0,
        }
    }

    pub fn reset(&mut self) {
        for filter in &mut self.filters {
            filter.z = [0.0; 2];
        }
        self.detector = Detector::default();
        for line in &mut self.delay {
            line.fill(0.0);
        }
        // The make-up gain and the blend start where the controls are.
        self.makeup = f64::NAN;
    }

    /// Delay of the output behind the input of the compressor, in samples, for these settings.
    /// [`Padding`] adds what is missing to the longest look-ahead.
    pub fn latency(&self, settings: &Settings) -> usize {
        // A compressor that listens to its own output cannot look ahead: no use delaying it.
        if settings.style == Style::Vintage {
            return 0;
        }
        let samples = (settings.lookahead_ms.clamp(0.0, MAX_LOOKAHEAD_MS) * 0.001 * self.sample_rate).round();
        (samples as usize).min(self.delay[0].len() - 1)
    }

    /// Compresses a block in place. `channels` holds one or two channels of the same length;
    /// `each` is given every sample for the meters and the display.
    pub fn process(&mut self, settings: &Settings, channels: &mut [&mut [f32]], mut each: impl FnMut(&Frame)) {
        let count = channels.len().min(2);
        if count == 0 {
            return;
        }
        let length = channels[..count].iter().map(|channel| channel.len()).min().unwrap_or(0);
        let rate = self.sample_rate;

        let filtered = settings.sidechain_hz > 20.5;
        if filtered && settings.sidechain_hz != self.filter_hz {
            for filter in &mut self.filters {
                filter.set(settings.sidechain_hz, rate);
            }
        }
        self.filter_hz = settings.sidechain_hz;

        let law = Law::new(settings, rate);
        let delay = self.latency(settings);
        let size = self.delay[0].len();
        let makeup_target = 10f64.powf(settings.makeup_db / 20.0);
        // Bypassed, the blend glides to the sound as it came: no click, and no jump in time.
        let mix_target = if settings.bypass {
            0.0
        } else {
            settings.mix.clamp(0.0, 1.0)
        };
        if self.makeup.is_nan() {
            self.makeup = makeup_target;
            self.mix = mix_target;
        }
        let smooth = glide(GLIDE_MS, rate);

        for index in 0..length {
            let mut input = [0.0f32; 2];
            for (channel, slot) in channels[..count].iter().zip(input.iter_mut()) {
                let sample = channel[index];
                // A sample that is not a number would stay in the detector for ever.
                *slot = if sample.is_finite() { sample } else { 0.0 };
            }
            if count == 1 {
                input[1] = input[0];
            }

            // The detector: the louder channel, the lows left out if asked. The filter hears the
            // input, never the output: the moves of the gain would come back through it as highs.
            let (mut peak, mut whole_peak, mut whole_square) = (0.0f64, 0.0f64, 0.0f64);
            for track in 0..count {
                // No louder than +18 dB for the detector: a wild sample would hold it down for long.
                let sample = (input[track] as f64).clamp(-8.0, 8.0);
                let heard = if filtered {
                    self.filters[track].process(sample)
                } else {
                    sample
                };
                peak = peak.max(heard.abs());
                whole_peak = whole_peak.max(sample.abs());
                whole_square += sample * sample / count as f64;
            }
            let whole = Heard {
                peak: whole_peak,
                square: whole_square,
            };
            let (gain_db, level_db) = self.detector.step(&law, Heard::sample(peak), whole);
            let gain = 10f64.powf(gain_db / 20.0);

            self.makeup = makeup_target + (self.makeup - makeup_target) * smooth;
            self.mix = mix_target + (self.mix - mix_target) * smooth;
            if (self.mix - mix_target).abs() < 1e-6 {
                self.mix = mix_target;
            }

            // The sound itself, later by the look-ahead: the gain is already down when a peak comes.
            let read = (self.write + size - delay) % size;
            let mut frame = Frame {
                input,
                heard: peak as f32,
                // Bypassed, the detector goes on, to be ready, but nothing is taken off.
                reduction_db: if settings.bypass { 0.0 } else { gain_db as f32 },
                level_db: level_db as f32,
                ..Frame::default()
            };
            for track in 0..2 {
                self.delay[track][self.write] = input[track];
                let dry = self.delay[track][read] as f64;
                let pressed = dry * gain;
                frame.dry[track] = dry as f32;
                frame.out[track] = if settings.delta && !settings.bypass {
                    (dry - pressed) as f32
                } else if self.mix == 0.0 {
                    dry as f32
                } else {
                    (dry + (pressed * self.makeup - dry) * self.mix) as f32
                };
            }
            self.write = (self.write + 1) % size;
            for (track, channel) in channels[..count].iter_mut().enumerate() {
                channel[index] = frame.out[track];
            }
            each(&frame);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f64 = 48_000.0;

    fn sine(db: f64, hz: f64, seconds: f64) -> Vec<f32> {
        let amplitude = 10f64.powf(db / 20.0);
        (0..(seconds * RATE) as usize)
            .map(|n| (amplitude * (std::f64::consts::TAU * hz * n as f64 / RATE).sin()) as f32)
            .collect()
    }

    fn peak_db(samples: &[f32]) -> f64 {
        20.0 * samples
            .iter()
            .fold(0f32, |peak, sample| peak.max(sample.abs()))
            .max(1e-9)
            .log10() as f64
    }

    /// Runs a mono signal through and returns the output with the reduction at each sample.
    fn run(settings: &Settings, input: &[f32]) -> (Vec<f32>, Vec<f32>) {
        let mut compressor = Compressor::new(RATE);
        compressor.reset();
        let mut output = input.to_vec();
        let mut reduction = Vec::with_capacity(input.len());
        compressor.process(settings, &mut [&mut output[..]], |frame| {
            reduction.push(frame.reduction_db)
        });
        (output, reduction)
    }

    #[test]
    fn the_curve_leaves_what_is_under_the_knee_and_follows_the_ratio_above() {
        let settings = Settings {
            threshold_db: -20.0,
            ratio: 4.0,
            knee_db: 6.0,
            ..Settings::default()
        };
        assert_eq!(static_gain_db(-40.0, &settings), 0.0);
        assert_eq!(static_gain_db(-23.0, &settings), 0.0);
        // 20 dB over the threshold come out 5 dB over it.
        assert!((static_gain_db(0.0, &settings) + 15.0).abs() < 1e-9);
        // The knee joins both parts without a step, and bends one way only.
        let mut last = 0.0;
        let mut last_step = 0.0;
        for tenth in -260..-140 {
            let gain = static_gain_db(tenth as f64 / 10.0, &settings);
            let step = gain - last;
            assert!(step <= 1e-12 && step > -0.08, "step {step} at {tenth}");
            assert!(step <= last_step + 1e-12);
            (last, last_step) = (gain, step);
        }
        let hard = Settings {
            knee_db: 0.0,
            ..settings
        };
        assert_eq!(static_gain_db(-20.0, &hard), 0.0);
        assert!((static_gain_db(-16.0, &hard) + 3.0).abs() < 1e-9);
        let limited = Settings {
            range_db: 6.0,
            ..settings
        };
        assert_eq!(static_gain_db(0.0, &limited), -6.0);
    }

    #[test]
    fn a_steady_tone_settles_on_the_curve_in_every_style() {
        for style in [Style::Clean, Style::Velvet, Style::Vintage] {
            let settings = Settings {
                style,
                threshold_db: -24.0,
                ratio: 3.0,
                knee_db: 0.0,
                attack_ms: 5.0,
                release_ms: 400.0,
                ..Settings::default()
            };
            let (output, reduction) = run(&settings, &sine(-6.0, 1000.0, 2.0));
            // 18 dB over a 3:1 threshold: 12 dB off, the peaks at -18 dB.
            let settled = reduction[reduction.len() - 100] as f64;
            assert!((settled + 12.0).abs() < 0.7, "{style:?}: {settled} dB");
            let tail = peak_db(&output[output.len() - 4800..]);
            assert!((tail + 18.0).abs() < 0.7, "{style:?}: {tail} dB");
        }
    }

    #[test]
    fn quiet_sound_goes_through_untouched() {
        let input = sine(-40.0, 440.0, 0.5);
        for style in [Style::Clean, Style::Velvet, Style::Vintage] {
            let (output, _) = run(
                &Settings {
                    style,
                    ..Settings::default()
                },
                &input,
            );
            assert_eq!(output, input, "{style:?}");
        }
    }

    #[test]
    fn attack_and_release_take_the_time_they_say() {
        let settings = Settings {
            threshold_db: -30.0,
            ratio: 20.0,
            knee_db: 0.0,
            attack_ms: 20.0,
            release_ms: 200.0,
            ..Settings::default()
        };
        // A loud second, then a quiet one, under the threshold.
        let mut input = sine(0.0, 2000.0, 1.0);
        input.extend(sine(-50.0, 2000.0, 1.0));
        let (_, reduction) = run(&settings, &input);
        let full = reduction[RATE as usize - 10];
        let at = |ms: f64| reduction[(ms * 0.001 * RATE) as usize];
        // 90 % of the way soon after the attack time (the detector only sees the top of each cycle
        // for part of it), not long before.
        assert!(
            at(45.0) < 0.9 * full && at(10.0) > 0.9 * full,
            "{} {} {full}",
            at(10.0),
            at(45.0)
        );
        assert!(at(1000.0 + 215.0) > 0.1 * full && at(1000.0 + 100.0) < 0.1 * full);
    }

    #[test]
    fn hold_keeps_the_gain_down_before_the_release() {
        let base = Settings {
            threshold_db: -30.0,
            ratio: 10.0,
            attack_ms: 1.0,
            release_ms: 50.0,
            ..Settings::default()
        };
        let mut input = sine(-3.0, 1000.0, 0.3);
        input.extend(vec![0.0; (0.3 * RATE) as usize]);
        let (_, without) = run(&base, &input);
        let (_, with) = run(&Settings { hold_ms: 100.0, ..base }, &input);
        let later = (0.38 * RATE) as usize;
        assert!(without[later] > -1.0, "{}", without[later]);
        assert!(with[later] < -15.0, "{}", with[later]);
        assert!(with[(0.58 * RATE) as usize] > -1.0);
    }

    #[test]
    fn the_look_ahead_delays_the_sound_and_tames_the_first_peak() {
        let base = Settings {
            threshold_db: -20.0,
            ratio: 20.0,
            knee_db: 0.0,
            attack_ms: 2.0,
            ..Settings::default()
        };
        let mut input = vec![0.0; 4800];
        input.extend(sine(0.0, 1000.0, 0.2));
        let (direct, _) = run(&base, &input);
        let ahead = Settings {
            lookahead_ms: 5.0,
            ..base
        };
        let compressor = Compressor::new(RATE);
        assert_eq!(compressor.latency(&ahead), 240);
        assert_eq!(compressor.latency(&base), 0);
        let (delayed, _) = run(&ahead, &input);
        assert!(delayed[..4800 + 239].iter().all(|&sample| sample == 0.0));
        assert!(
            peak_db(&delayed) < peak_db(&direct) - 6.0,
            "{} {}",
            peak_db(&delayed),
            peak_db(&direct)
        );
    }

    #[test]
    fn velvet_lets_go_of_a_long_reduction_more_slowly() {
        let base = Settings {
            threshold_db: -30.0,
            ratio: 8.0,
            attack_ms: 5.0,
            release_ms: 100.0,
            ..Settings::default()
        };
        let mut input = sine(-3.0, 500.0, 2.0);
        input.extend(sine(-60.0, 500.0, 1.0));
        let (_, clean) = run(&base, &input);
        let (_, velvet) = run(
            &Settings {
                style: Style::Velvet,
                ..base
            },
            &input,
        );
        let later = (2.3 * RATE) as usize;
        assert!(clean[later] > -0.5, "{}", clean[later]);
        assert!(velvet[later] < -3.0, "{}", velvet[later]);
        assert!(velvet[velvet.len() - 1] > -1.5);
    }

    #[test]
    fn vintage_stays_steady_at_the_hardest_settings() {
        let settings = Settings {
            style: Style::Vintage,
            threshold_db: -40.0,
            ratio: 20.0,
            knee_db: 0.0,
            attack_ms: 0.05,
            release_ms: 5.0,
            ..Settings::default()
        };
        let (output, reduction) = run(&settings, &sine(0.0, 100.0, 1.0));
        assert!(output.iter().all(|sample| sample.is_finite() && sample.abs() <= 1.0));
        let tail = &reduction[reduction.len() - 9600..];
        let (low, high) = tail
            .iter()
            .fold((0f32, -200f32), |(low, high), &r| (low.min(r), high.max(r)));
        assert!(low > -45.0 && high < -25.0, "{low} {high}");
    }

    #[test]
    fn the_detector_filter_keeps_the_lows_from_pulling_the_gain_down() {
        let base = Settings {
            threshold_db: -30.0,
            ratio: 4.0,
            ..Settings::default()
        };
        let filtered = Settings {
            sidechain_hz: 300.0,
            ..base
        };
        let low = sine(-6.0, 40.0, 1.0);
        let (_, open) = run(&base, &low);
        let (_, kept_out) = run(&filtered, &low);
        assert!(open[40_000] < -10.0);
        assert!(kept_out[40_000] > -0.5, "{}", kept_out[40_000]);
        let (_, high) = run(&filtered, &sine(-6.0, 3000.0, 1.0));
        assert!(high[40_000] < -15.0);
    }

    #[test]
    fn both_channels_get_the_same_gain() {
        let loud = sine(-3.0, 700.0, 0.5);
        let quiet = sine(-40.0, 300.0, 0.5);
        let (mut left, mut right) = (loud.clone(), quiet.clone());
        let mut compressor = Compressor::new(RATE);
        compressor.reset();
        compressor.process(&Settings::default(), &mut [&mut left[..], &mut right[..]], |_| {});
        for index in (12_000..24_000).step_by(97) {
            if loud[index].abs() > 0.01 && quiet[index].abs() > 0.001 {
                let (a, b) = (left[index] / loud[index], right[index] / quiet[index]);
                assert!((a - b).abs() < 1e-3 && a < 0.6, "{a} {b}");
            }
        }
    }

    #[test]
    fn make_up_and_blend_do_what_they_say() {
        let input = sine(-6.0, 1000.0, 1.0);
        let base = Settings {
            threshold_db: -26.0,
            ratio: 4.0,
            knee_db: 0.0,
            ..Settings::default()
        };
        let (plain, _) = run(&base, &input);
        let (louder, _) = run(&Settings { makeup_db: 6.0, ..base }, &input);
        let tail = |samples: &[f32]| peak_db(&samples[40_000..]);
        assert!((tail(&louder) - tail(&plain) - 6.0).abs() < 0.05);
        let (dry, _) = run(&Settings { mix: 0.0, ..base }, &input);
        assert_eq!(dry, input);
        let (half, _) = run(&Settings { mix: 0.5, ..base }, &input);
        assert!(tail(&half) > tail(&plain) + 3.0 && tail(&half) < tail(&input));
    }

    #[test]
    fn the_lift_raises_the_valleys_and_leaves_the_rest() {
        let settings = Settings {
            threshold_db: -20.0,
            knee_db: 0.0,
            lift_db: 6.0,
            attack_ms: 5.0,
            release_ms: 50.0,
            ..Settings::default()
        };
        assert_eq!(static_gain_db(-26.0, &settings), 3.0);
        assert_eq!(static_gain_db(-40.0, &settings), 6.0);
        assert_eq!(static_gain_db(-20.0, &settings), 0.0);
        // Far under the threshold the lift fades out: the noise floor stays where it is.
        assert_eq!(static_gain_db(-80.0, &settings), 0.0);
        assert!(static_gain_db(-66.0, &settings) < 4.0);
        let (lifted, _) = run(&settings, &sine(-40.0, 1000.0, 1.0));
        assert!((peak_db(&lifted[40_000..]) + 34.0).abs() < 0.2);
        // Above the threshold nothing changes: the same as without the lift.
        let loud = sine(-6.0, 1000.0, 1.0);
        let (with, _) = run(&settings, &loud);
        let (without, _) = run(
            &Settings {
                lift_db: 0.0,
                ..settings
            },
            &loud,
        );
        assert!((peak_db(&with[40_000..]) - peak_db(&without[40_000..])).abs() < 0.05);
        let (silence, gain) = run(&settings, &vec![0.0; 4800]);
        assert!(silence.iter().all(|&sample| sample == 0.0) && gain.iter().all(|&value| value == 0.0));
    }

    #[test]
    fn delta_plays_what_was_taken_off() {
        let input = sine(-6.0, 1000.0, 0.5);
        let base = Settings {
            threshold_db: -30.0,
            ..Settings::default()
        };
        let (kept, _) = run(&base, &input);
        let (taken, _) = run(
            &Settings {
                delta: true,
                makeup_db: 9.0,
                ..base
            },
            &input,
        );
        for index in (0..input.len()).step_by(53) {
            assert!((kept[index] + taken[index] - input[index]).abs() < 1e-6);
        }
        let (nothing, _) = run(&Settings { delta: true, ..base }, &sine(-50.0, 1000.0, 0.2));
        assert!(nothing.iter().all(|&sample| sample == 0.0));
    }

    #[test]
    fn the_result_does_not_depend_on_the_block_size() {
        let input = sine(-4.0, 333.0, 0.4);
        for style in [Style::Clean, Style::Velvet, Style::Vintage] {
            let settings = Settings {
                style,
                lookahead_ms: 3.0,
                sidechain_hz: 120.0,
                hold_ms: 10.0,
                ..Settings::default()
            };
            let (whole, _) = run(&settings, &input);
            let mut compressor = Compressor::new(RATE);
            compressor.reset();
            let mut pieces = input.clone();
            for block in pieces.chunks_mut(37) {
                compressor.process(&settings, &mut [block], |_| {});
            }
            assert_eq!(pieces, whole, "{style:?}");
        }
    }

    #[test]
    fn samples_that_are_not_numbers_do_not_stay() {
        let mut input = sine(-6.0, 500.0, 0.5);
        input[100] = f32::NAN;
        input[200] = f32::INFINITY;
        for style in [Style::Clean, Style::Velvet, Style::Vintage] {
            let (output, reduction) = run(
                &Settings {
                    style,
                    sidechain_hz: 100.0,
                    ..Settings::default()
                },
                &input,
            );
            assert!(output.iter().all(|sample| sample.is_finite()), "{style:?}");
            assert!(reduction.iter().all(|value| value.is_finite()));
        }
    }
    /// Lowest and highest gain over the last part of a run.
    fn gain_range(reduction: &[f32], from: f64) -> (f32, f32) {
        reduction[(from * RATE) as usize..]
            .iter()
            .fold((f32::MAX, f32::MIN), |(low, high), &gain| {
                (low.min(gain), high.max(gain))
            })
    }

    #[test]
    fn vintage_stays_steady_behind_the_detector_filter() {
        // A bass under the filter, the hardest ratio: the gain must not swing.
        for (ratio, attack_ms, release_ms, sidechain_hz) in [(20.0, 1.0, 50.0, 200.0), (4.0, 10.0, 150.0, 500.0)] {
            let settings = Settings {
                style: Style::Vintage,
                threshold_db: -30.0,
                ratio,
                attack_ms,
                release_ms,
                sidechain_hz,
                ..Settings::default()
            };
            let (_, reduction) = run(&settings, &sine(-3.0, 60.0, 1.0));
            let (low, high) = gain_range(&reduction, 0.5);
            assert!(high - low < 1.5, "{ratio}:1 {attack_ms} ms: {low} to {high}");
        }
    }

    #[test]
    fn clean_reads_the_crests_of_a_wave_whatever_its_pitch() {
        // 13.5 dB to take off: a high tone, a low one and a slow release must all get there.
        for hz in [300.0, 3000.0, 9000.0] {
            for (attack_ms, release_ms) in [(10.0, 150.0), (30.0, 90.0), (100.0, 50.0)] {
                let settings = Settings {
                    threshold_db: -24.0,
                    ratio: 4.0,
                    knee_db: 0.0,
                    attack_ms,
                    release_ms,
                    ..Settings::default()
                };
                let (_, reduction) = run(&settings, &sine(-6.0, hz, 1.5));
                let (low, high) = gain_range(&reduction, 1.0);
                assert!(
                    low > -13.6 && high < -13.2,
                    "{hz} Hz {attack_ms}/{release_ms}: {low} to {high}"
                );
            }
        }
    }

    #[test]
    fn a_lifted_valley_gives_way_to_a_peak_at_once() {
        for style in [Style::Clean, Style::Velvet, Style::Vintage] {
            for attack_ms in [10.0, 30.0, 100.0] {
                let settings = Settings {
                    style,
                    threshold_db: -20.0,
                    lift_db: 12.0,
                    attack_ms,
                    ..Settings::default()
                };
                let mut input = sine(-40.0, 440.0, 1.0);
                input.extend(sine(-1.0, 440.0, 0.3));
                let (output, _) = run(&settings, &input);
                assert!(peak_db(&output) < -0.9, "{style:?} {attack_ms}: {}", peak_db(&output));
            }
        }
    }

    #[test]
    fn a_bass_kept_out_of_the_detector_is_not_lifted() {
        for style in [Style::Clean, Style::Velvet, Style::Vintage] {
            let settings = Settings {
                style,
                threshold_db: -10.0,
                lift_db: 12.0,
                sidechain_hz: 300.0,
                ..Settings::default()
            };
            let (output, _) = run(&settings, &sine(-3.0, 60.0, 1.0));
            assert!(peak_db(&output) < -2.9, "{style:?}: {}", peak_db(&output));
        }
    }

    #[test]
    fn the_lift_is_the_same_in_every_style() {
        // 12 dB under the foot of the knee: half of it comes back.
        for style in [Style::Clean, Style::Velvet, Style::Vintage] {
            let settings = Settings {
                style,
                threshold_db: -20.0,
                knee_db: 0.0,
                lift_db: 12.0,
                ..Settings::default()
            };
            let (_, reduction) = run(&settings, &sine(-32.0, 440.0, 2.0));
            let (low, high) = gain_range(&reduction, 1.5);
            assert!(low > 5.8 && high < 6.2, "{style:?}: {low} to {high}");
        }
    }
    #[test]
    fn vintage_settles_on_the_curve_with_any_knee() {
        for (ratio, knee_db) in [
            (20.0, 24.0),
            (8.0, 12.0),
            (4.0, 12.0),
            (2.0, 12.0),
            (1.5, 6.0),
            (4.0, 0.0),
        ] {
            for level_db in [-40.0, -30.0, -24.0, -18.0, -6.0, 0.0] {
                let settings = Settings {
                    style: Style::Vintage,
                    threshold_db: -24.0,
                    ratio,
                    knee_db,
                    ..Settings::default()
                };
                let (_, reduction) = run(&settings, &sine(level_db, 1000.0, 1.5));
                let (low, high) = gain_range(&reduction, 1.2);
                let expected = static_gain_db(level_db, &settings) as f32;
                assert!(
                    (low - expected).abs() < 0.2 && (high - expected).abs() < 0.2,
                    "{ratio}:1 knee {knee_db} at {level_db}: {low} to {high}, curve {expected}"
                );
            }
        }
    }

    #[test]
    fn with_look_ahead_the_end_of_a_note_keeps_its_gain() {
        // A loud burst, then a quiet tail: the gain must not come back while the burst is still
        // on its way out, nor the lift come up under it.
        for (style, lift_db) in [(Style::Clean, 0.0), (Style::Clean, 12.0), (Style::Velvet, 12.0)] {
            let settings = Settings {
                style,
                threshold_db: -20.0,
                ratio: 4.0,
                knee_db: 0.0,
                attack_ms: 1.0,
                release_ms: 5.0,
                lookahead_ms: 20.0,
                lift_db,
                ..Settings::default()
            };
            let mut input = sine(-6.0, 1000.0, 0.5);
            input.extend(sine(-50.0, 1000.0, 0.3));
            let (output, _) = run(&settings, &input);
            // The last 20 ms of the burst, as they come out.
            let end = (0.5 * RATE) as usize + (0.02 * RATE) as usize;
            let last = peak_db(&output[end - (0.018 * RATE) as usize..end - 48]);
            let steady = peak_db(&output[(0.3 * RATE) as usize..(0.4 * RATE) as usize]);
            assert!(
                (last - steady).abs() < 0.5,
                "{style:?} lift {lift_db}: {last} against {steady}"
            );
        }
    }

    #[test]
    fn a_wild_sample_does_not_hold_the_gain_down_for_long() {
        for style in [Style::Clean, Style::Velvet, Style::Vintage] {
            let settings = Settings {
                style,
                ..Settings::default()
            };
            let mut input = vec![0.0f32; 4800];
            input[100] = 3e38;
            input.extend(sine(-30.0, 1000.0, 1.0));
            let (_, reduction) = run(&settings, &input);
            // Velvet lets go slowly by design.
            let floor = if style == Style::Velvet { -3.0 } else { -0.5 };
            let gain = reduction[(0.6 * RATE) as usize];
            assert!(gain > floor, "{style:?}: {gain}");
        }
    }
    #[test]
    fn the_whole_is_late_by_the_same_time_whatever_the_look_ahead() {
        let total = Padding::total(RATE);
        assert_eq!(total, 960);
        let input = sine(-6.0, 440.0, 0.5);
        for style in [Style::Clean, Style::Velvet, Style::Vintage] {
            for lookahead_ms in [0.0, 0.1, 3.0, 12.5, 20.0] {
                // Bypassed, what comes out is the sound itself: its delay can be read exactly.
                let settings = Settings {
                    style,
                    lookahead_ms,
                    bypass: true,
                    ..Settings::default()
                };
                let mut compressor = Compressor::new(RATE);
                compressor.reset();
                let mut padding = Padding::new(RATE);
                let mut output = input.clone();
                // In blocks of an odd length, as a host may give them.
                for block in output.chunks_mut(113) {
                    padding.process(&mut [&mut *block], total - compressor.latency(&settings));
                    compressor.process(&settings, &mut [&mut *block], |_| {});
                }
                assert!(output[..total].iter().all(|&sample| sample == 0.0));
                assert_eq!(
                    output[total..],
                    input[..input.len() - total],
                    "{style:?} {lookahead_ms}"
                );
            }
        }
    }

    #[test]
    fn bypassed_the_sound_comes_out_as_it_came() {
        let base = Settings {
            threshold_db: -30.0,
            makeup_db: 6.0,
            lift_db: 6.0,
            lookahead_ms: 5.0,
            ..Settings::default()
        };
        for settings in [
            base,
            Settings { delta: true, ..base },
            Settings {
                style: Style::Vintage,
                ..base
            },
        ] {
            let settings = Settings {
                bypass: true,
                ..settings
            };
            let input = sine(-6.0, 440.0, 0.5);
            let mut compressor = Compressor::new(RATE);
            compressor.reset();
            let delay = compressor.latency(&settings);
            let mut output = input.clone();
            let mut reduced = 0f32;
            compressor.process(&settings, &mut [&mut output[..]], |frame| {
                reduced = reduced.min(frame.reduction_db)
            });
            assert_eq!(output[delay..], input[..input.len() - delay]);
            assert_eq!(reduced, 0.0);
        }
    }

    #[test]
    fn going_in_and_out_of_bypass_does_not_click() {
        let on = Settings {
            threshold_db: -30.0,
            ..Settings::default()
        };
        let input = sine(-6.0, 100.0, 0.6);
        let mut compressor = Compressor::new(RATE);
        compressor.reset();
        let mut output = input.clone();
        let (first, rest) = output.split_at_mut(14_400);
        compressor.process(&on, &mut [first], |_| {});
        compressor.process(&Settings { bypass: true, ..on }, &mut [rest], |_| {});
        // No step from one sample to the next larger than the wave itself makes at full level.
        let step = output
            .windows(2)
            .fold(0f32, |most, pair| most.max((pair[1] - pair[0]).abs()));
        assert!(step < 0.008, "{step}");
        assert_eq!(output[28_000..], input[28_000..]);
    }
}
