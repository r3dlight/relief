#![allow(semicolon_in_expressions_from_non_local_macros)] // nih-plug's VST3 macro
//! Relief: a compressor that shows what it does. The waveform that goes in, the one that comes out
//! and the gain taken off scroll together, with the threshold and its knee drawn over them.

pub mod compress;
mod editor;
pub mod goals;
pub mod i18n;
pub mod scope;

use compress::{Compressor, Padding, Settings, Style};
use nih_plug::prelude::*;
use nih_plug_egui::EguiState;
use scope::{Collector, Scope};
use std::num::NonZeroU32;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Set by the standalone program when asked to play something into the compressor.
pub static DEMO: AtomicBool = AtomicBool::new(false);

/// What the audio thread tells the interface besides the scope.
pub struct Meters {
    /// Deepest gain reduction since the interface last looked, in decibels; it puts zero back.
    pub reduction_db: AtomicF32,
    /// Level the detector reads, in decibels, and the gain it gets, for the dot on the curve.
    pub level_db: AtomicF32,
    pub gain_db: AtomicF32,
    /// Highest sample in and out since the interface last looked; it puts zero back.
    pub input_peak: AtomicF32,
    pub output_peak: AtomicF32,
    /// Mean square in and out over the last 300 ms, as a VU meter reads.
    pub input_power: AtomicF32,
    pub output_power: AtomicF32,
    /// Tempo of the host, zero until it gives one.
    pub bpm: AtomicF32,
}

impl Default for Meters {
    fn default() -> Self {
        Self {
            reduction_db: AtomicF32::new(0.0),
            level_db: AtomicF32::new(compress::FLOOR_DB as f32),
            gain_db: AtomicF32::new(0.0),
            input_peak: AtomicF32::new(0.0),
            output_peak: AtomicF32::new(0.0),
            input_power: AtomicF32::new(0.0),
            output_power: AtomicF32::new(0.0),
            bpm: AtomicF32::new(0.0),
        }
    }
}

#[derive(Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum StyleParam {
    Clean,
    Velvet,
    Vintage,
}

/// Note value the release lasts, when it follows the tempo.
#[derive(Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncParam {
    #[name = "Free"]
    Off,
    #[name = "1/32"]
    N32,
    #[name = "1/16"]
    N16,
    #[name = "1/8"]
    N8,
    #[name = "1/4"]
    N4,
    #[name = "1/2"]
    N2,
}

impl SyncParam {
    /// Length of the note in milliseconds at `bpm`, if the release follows the tempo.
    pub fn release_ms(self, bpm: f32) -> Option<f32> {
        let division = match self {
            SyncParam::Off => return None,
            SyncParam::N32 => 32.0,
            SyncParam::N16 => 16.0,
            SyncParam::N8 => 8.0,
            SyncParam::N4 => 4.0,
            SyncParam::N2 => 2.0,
        };
        (bpm > 0.0).then(|| (240_000.0 / bpm / division).clamp(RELEASE_MS.0, RELEASE_MS.1))
    }
}

/// How many seconds the scope shows.
#[derive(Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoomParam {
    #[name = "3 s"]
    Short,
    #[name = "6 s"]
    Medium,
    #[name = "12 s"]
    Long,
}

impl ZoomParam {
    pub fn seconds(self) -> f64 {
        match self {
            ZoomParam::Short => 3.0,
            ZoomParam::Medium => 6.0,
            ZoomParam::Long => 12.0,
        }
    }
}

const RELEASE_MS: (f32, f32) = (5.0, 2500.0);
/// Time the average level of the meters looks back over, as a VU meter does.
const METER_SECONDS: f64 = 0.3;

#[derive(Params)]
pub struct ReliefParams {
    #[persist = "editor-state"]
    editor_state: Arc<EguiState>,
    /// Interface language (`fr`, `en`); empty until the user chooses, in which case the system
    /// language is followed.
    #[persist = "language"]
    language: Arc<parking_lot::RwLock<String>>,

    #[id = "style"]
    pub style: EnumParam<StyleParam>,
    #[id = "threshold"]
    pub threshold: FloatParam,
    #[id = "ratio"]
    pub ratio: FloatParam,
    #[id = "knee"]
    pub knee: FloatParam,
    #[id = "attack"]
    pub attack: FloatParam,
    #[id = "release"]
    pub release: FloatParam,
    #[id = "sync"]
    pub sync: EnumParam<SyncParam>,
    #[id = "hold"]
    pub hold: FloatParam,
    #[id = "range"]
    pub range: FloatParam,
    #[id = "lookahead"]
    pub lookahead: FloatParam,
    #[id = "sidechain"]
    pub sidechain: FloatParam,
    #[id = "lift"]
    pub lift: FloatParam,
    #[id = "makeup"]
    pub makeup: FloatParam,
    #[id = "mix"]
    pub mix: FloatParam,
    #[id = "delta"]
    pub delta: BoolParam,
    #[id = "bypass"]
    pub bypass: BoolParam,

    /// How the scope is drawn: nothing the sound depends on.
    #[id = "zoom"]
    pub zoom: EnumParam<ZoomParam>,
    #[id = "linear"]
    pub linear: BoolParam,
}

fn one_decimal(value: f32) -> String {
    let rounded = (value * 10.0).round() / 10.0;
    format!("{:.1}", rounded + 0.0)
}

fn decibels(name: &str, default: f32, min: f32, max: f32, signed: bool) -> FloatParam {
    // Half a decibel is as fine as these need to be.
    FloatParam::new(name, default, FloatRange::Linear { min, max })
        .with_step_size(0.5)
        .with_unit(" dB")
        .with_value_to_string(Arc::new(move |value| {
            let text = one_decimal(value);
            if signed && !text.starts_with('-') && text != "0.0" {
                format!("+{text}")
            } else {
                text
            }
        }))
}

/// A time in milliseconds on a scale that gives the short ones room.
fn milliseconds(name: &str, default: f32, min: f32, max: f32) -> FloatParam {
    FloatParam::new(
        name,
        default,
        FloatRange::Skewed {
            min,
            max,
            factor: FloatRange::skew_factor(-2.0),
        },
    )
    .with_unit(" ms")
    .with_value_to_string(Arc::new(|value| {
        if value < 10.0 {
            format!("{value:.2}")
        } else if value < 100.0 {
            format!("{value:.1}")
        } else {
            format!("{value:.0}")
        }
    }))
}

impl Default for ReliefParams {
    fn default() -> Self {
        let defaults = Settings::default();
        Self {
            editor_state: EguiState::from_size(editor::WIDTH, editor::HEIGHT),
            language: Arc::default(),
            style: EnumParam::new("Style", StyleParam::Clean),
            // `RELIEF_DEMO=low` starts the demonstration with far too low a threshold, to show what
            // the scope says then.
            threshold: decibels(
                "Threshold",
                if std::env::var("RELIEF_DEMO").is_ok_and(|demo| demo == "low") {
                    -42.0
                } else {
                    defaults.threshold_db as f32
                },
                -60.0,
                0.0,
                false,
            ),
            ratio: FloatParam::new(
                "Ratio",
                defaults.ratio as f32,
                FloatRange::Skewed {
                    min: 1.0,
                    max: 20.0,
                    factor: FloatRange::skew_factor(-2.0),
                },
            )
            // Two decimals where a ratio is subtle.
            .with_value_to_string(Arc::new(|value| {
                if value < 3.0 {
                    format!("{value:.2}:1")
                } else {
                    format!("{value:.1}:1")
                }
            }))
            .with_string_to_value(Arc::new(|text| text.trim().trim_end_matches(":1").trim().parse().ok())),
            knee: decibels("Knee", defaults.knee_db as f32, 0.0, 24.0, false),
            attack: milliseconds("Attack", defaults.attack_ms as f32, 0.05, 250.0),
            release: milliseconds("Release", defaults.release_ms as f32, RELEASE_MS.0, RELEASE_MS.1),
            sync: EnumParam::new("Release sync", SyncParam::Off),
            hold: FloatParam::new(
                "Hold",
                0.0,
                FloatRange::Skewed {
                    min: 0.0,
                    max: 500.0,
                    factor: FloatRange::skew_factor(-2.0),
                },
            )
            .with_unit(" ms")
            .with_value_to_string(Arc::new(|value| format!("{value:.0}"))),
            range: decibels("Range", defaults.range_db as f32, 1.0, 60.0, false),
            lookahead: FloatParam::new(
                "Look-ahead",
                0.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: compress::MAX_LOOKAHEAD_MS as f32,
                },
            )
            .with_unit(" ms")
            .with_value_to_string(Arc::new(one_decimal)),
            sidechain: FloatParam::new(
                "Detector high-pass",
                20.0,
                FloatRange::Skewed {
                    min: 20.0,
                    max: 500.0,
                    factor: FloatRange::skew_factor(-1.5),
                },
            )
            .with_unit(" Hz")
            .with_value_to_string(Arc::new(|value| format!("{value:.0}"))),
            lift: decibels("Valley lift", 0.0, 0.0, 12.0, true),
            makeup: decibels("Make-up gain", 0.0, -12.0, 24.0, true),
            mix: FloatParam::new("Mix", 1.0, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_unit(" %")
                .with_value_to_string(Arc::new(|value| format!("{:.0}", (value * 100.0).round() + 0.0)))
                .with_string_to_value(Arc::new(|text| {
                    let number: f32 = text.trim().trim_end_matches('%').trim().parse().ok()?;
                    Some(number / 100.0)
                })),
            delta: BoolParam::new("Listen to what is taken off", false),
            // `RELIEF_DEMO=bypass` starts the demonstration bypassed, to show what that looks like.
            bypass: BoolParam::new(
                "Bypass",
                std::env::var("RELIEF_DEMO").is_ok_and(|demo| demo == "bypass"),
            )
            .make_bypass(),
            zoom: EnumParam::new("Scope length", ZoomParam::Medium).non_automatable(),
            linear: BoolParam::new("Linear scope", true).non_automatable(),
        }
    }
}

impl ReliefParams {
    /// The release in milliseconds: the note value at the tempo if it follows it, the knob if not.
    pub(crate) fn release_ms(&self, bpm: f32) -> f32 {
        self.sync
            .value()
            .release_ms(bpm)
            .unwrap_or_else(|| self.release.value())
    }

    /// The controls as the compressor wants them.
    pub(crate) fn settings(&self, bpm: f32) -> Settings {
        Settings {
            style: match self.style.value() {
                StyleParam::Clean => Style::Clean,
                StyleParam::Velvet => Style::Velvet,
                StyleParam::Vintage => Style::Vintage,
            },
            threshold_db: self.threshold.value() as f64,
            ratio: self.ratio.value() as f64,
            knee_db: self.knee.value() as f64,
            attack_ms: self.attack.value() as f64,
            release_ms: self.release_ms(bpm) as f64,
            hold_ms: self.hold.value() as f64,
            range_db: self.range.value() as f64,
            lookahead_ms: self.lookahead.value() as f64,
            sidechain_hz: self.sidechain.value() as f64,
            makeup_db: self.makeup.value() as f64,
            lift_db: self.lift.value() as f64,
            mix: self.mix.value() as f64,
            delta: self.delta.value(),
            bypass: self.bypass.value(),
        }
    }
}

/// A drum on every beat and a held note that swells: something to compress when there is no host.
struct DemoSource {
    time: f64,
    noise: u32,
}

impl DemoSource {
    fn next(&mut self, sample_rate: f64) -> f32 {
        const BEAT: f64 = 0.5;
        self.time += 1.0 / sample_rate;
        let beat = (self.time / BEAT) as u64;
        let since = self.time - beat as f64 * BEAT;
        // Kicks of uneven strength, a snare on every other beat, a note that comes and goes.
        let strength = [0.95, 0.55, 0.8, 0.4][(beat % 4) as usize];
        let kick = strength
            * (-since * 14.0).exp()
            * (std::f64::consts::TAU * (48.0 + 60.0 * (-since * 30.0).exp()) * since).sin();
        self.noise = self.noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let hiss = (self.noise >> 8) as f64 / 8_388_608.0 - 1.0;
        let snare = if beat % 2 == 1 {
            0.45 * (-since * 22.0).exp() * hiss
        } else {
            0.0
        };
        let swell = 0.02 + 0.09 * (0.5 - 0.5 * (std::f64::consts::TAU * self.time / 3.7).cos());
        let note = swell
            * ((std::f64::consts::TAU * 196.0 * self.time).sin()
                + 0.4 * (std::f64::consts::TAU * 392.0 * self.time).sin());
        (kick + snare + note) as f32
    }
}

pub struct Relief {
    params: Arc<ReliefParams>,
    meters: Arc<Meters>,
    scope: Arc<Scope>,
    compressor: Compressor,
    padding: Padding,
    collector: Collector,
    /// Mean square in and out, over [`METER_SECONDS`].
    powers: [f32; 2],
    demo: DemoSource,
    sample_rate: f64,
}

impl Default for Relief {
    fn default() -> Self {
        Self {
            params: Arc::new(ReliefParams::default()),
            meters: Arc::new(Meters::default()),
            scope: Arc::new(Scope::default()),
            compressor: Compressor::new(48_000.0),
            padding: Padding::new(48_000.0),
            collector: Collector::new(48_000.0),
            powers: [0.0; 2],
            demo: DemoSource { time: 0.0, noise: 1 },
            sample_rate: 48_000.0,
        }
    }
}

impl Plugin for Relief {
    const NAME: &'static str = "Relief";
    const VENDOR: &'static str = "r3dlight";
    const URL: &'static str = "https://github.com/r3dlight/relief";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
    ];

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        editor::create(self.params.clone(), self.meters.clone(), self.scope.clone())
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        context: &mut impl InitContext<Self>,
    ) -> bool {
        self.sample_rate = buffer_config.sample_rate as f64;
        self.compressor = Compressor::new(self.sample_rate);
        self.compressor.reset();
        self.padding = Padding::new(self.sample_rate);
        self.collector = Collector::new(self.sample_rate);
        // Always the longest look-ahead, whatever the control says: the delay of a plugin must not
        // change while it runs. [`Padding`] makes up for the look-ahead that is not used.
        context.set_latency_samples(Padding::total(self.sample_rate) as u32);
        true
    }

    fn reset(&mut self) {
        self.compressor.reset();
        self.padding.reset();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        if let Some(bpm) = context.transport().tempo {
            self.meters.bpm.store(bpm as f32, Ordering::Relaxed);
        }
        let settings = self.params.settings(self.meters.bpm.load(Ordering::Relaxed));

        let channels = buffer.as_slice();
        if DEMO.load(Ordering::Relaxed) {
            for index in 0..channels.first().map_or(0, |channel| channel.len()) {
                let sample = self.demo.next(self.sample_rate);
                for channel in channels.iter_mut() {
                    channel[index] = sample;
                }
            }
        }

        // The sound is late by the longest look-ahead in all: what the look-ahead does not use here.
        let unused = Padding::total(self.sample_rate).saturating_sub(self.compressor.latency(&settings));
        self.padding.process(channels, unused);

        let (collector, scope) = (&mut self.collector, &*self.scope);
        let (mut reduction, mut input_peak, mut output_peak) = (0f32, 0f32, 0f32);
        let mut last = (compress::FLOOR_DB as f32, 0f32);
        let mut powers = self.powers;
        let weight = 1.0 - (-1.0 / (METER_SECONDS * self.sample_rate)).exp() as f32;
        self.compressor.process(&settings, channels, |frame| {
            collector.add(frame, scope);
            reduction = reduction.min(frame.reduction_db);
            input_peak = input_peak.max(frame.dry[0].abs()).max(frame.dry[1].abs());
            output_peak = output_peak.max(frame.out[0].abs()).max(frame.out[1].abs());
            // The loudest moment of the block: a wave read at any other is on its way through zero.
            if frame.level_db >= last.0 {
                last = (frame.level_db, frame.reduction_db);
            }
            let square = |pair: [f32; 2]| (pair[0] * pair[0] + pair[1] * pair[1]) / 2.0;
            powers[0] += (square(frame.dry) - powers[0]) * weight;
            powers[1] += (square(frame.out) - powers[1]) * weight;
        });
        // No endless tail of ever smaller numbers once the sound has stopped.
        self.powers = powers.map(|power| if power < 1e-20 { 0.0 } else { power });

        let meters = &self.meters;
        // The interface takes these and puts zero back, so that nothing is missed between two of
        // its frames.
        if reduction < meters.reduction_db.load(Ordering::Relaxed) {
            meters.reduction_db.store(reduction, Ordering::Relaxed);
        }
        if input_peak > meters.input_peak.load(Ordering::Relaxed) {
            meters.input_peak.store(input_peak, Ordering::Relaxed);
        }
        if output_peak > meters.output_peak.load(Ordering::Relaxed) {
            meters.output_peak.store(output_peak, Ordering::Relaxed);
        }
        meters.input_power.store(self.powers[0], Ordering::Relaxed);
        meters.output_power.store(self.powers[1], Ordering::Relaxed);
        meters.level_db.store(last.0, Ordering::Relaxed);
        meters.gain_db.store(last.1, Ordering::Relaxed);

        // The gain comes back after the sound has stopped.
        ProcessStatus::Tail((self.sample_rate * 3.0) as u32)
    }
}

impl ClapPlugin for Relief {
    const CLAP_ID: &'static str = "org.r3dlight.relief";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Compressor that shows the waveform going in, the one coming out and the gain it takes off");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Compressor,
        ClapFeature::Stereo,
        ClapFeature::Mono,
    ];
}

impl Vst3Plugin for Relief {
    const VST3_CLASS_ID: [u8; 16] = *b"ReliefCompressor";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Fx, Vst3SubCategory::Dynamics];
}

// Left out when the crate is used as a library by a program that holds several plugins: each
// would otherwise define the same entry points.
#[cfg(feature = "export")]
nih_export_clap!(Relief);
#[cfg(feature = "export")]
nih_export_vst3!(Relief);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_synced_release_lasts_its_note_and_stays_in_range() {
        assert_eq!(SyncParam::N8.release_ms(120.0), Some(250.0));
        assert_eq!(SyncParam::N4.release_ms(100.0), Some(600.0));
        assert_eq!(SyncParam::Off.release_ms(120.0), None);
        // Without a tempo the knob is used.
        assert_eq!(SyncParam::N8.release_ms(0.0), None);
        assert_eq!(SyncParam::N2.release_ms(30.0), Some(RELEASE_MS.1));
        let params = ReliefParams::default();
        assert_eq!(params.release_ms(120.0), 150.0);
    }

    #[test]
    fn the_controls_start_where_the_compressor_does() {
        assert_eq!(ReliefParams::default().settings(0.0), Settings::default());
    }

    #[test]
    fn the_demo_stays_within_full_scale() {
        let mut demo = DemoSource { time: 0.0, noise: 1 };
        let peak = (0..480_000).fold(0f32, |peak, _| peak.max(demo.next(48_000.0).abs()));
        assert!(peak > 0.7 && peak < 1.0, "{peak}");
    }
}
