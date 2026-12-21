//! What the display shows of the last seconds: the audio thread writes it, the interface reads it,
//! neither waits for the other.

use crate::compress::Frame;
use nih_plug::prelude::AtomicF32;
use std::sync::atomic::{AtomicU64, Ordering};

/// Slices of sound kept per second, and for how many seconds.
pub const PER_SECOND: f64 = 240.0;
pub const SECONDS: f64 = 12.0;
pub const LENGTH: usize = (PER_SECOND * SECONDS) as usize;

/// One slice of sound, both channels together.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Slice {
    /// Lowest and highest sample that went in, then that came out.
    pub input: [f32; 2],
    pub output: [f32; 2],
    /// Mean square of what went in and of what came out.
    pub input_power: f32,
    pub output_power: f32,
    /// The deepest gain reduction, in decibels (zero or less).
    pub reduction_db: f32,
    /// The most gain given to a valley, in decibels (zero or more).
    pub lift_db: f32,
}

const FIELDS: usize = 8;

pub struct Scope {
    cells: Vec<[AtomicF32; FIELDS]>,
    /// How many slices were written since the start.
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
    fn push(&self, slice: &Slice) {
        let written = self.written.load(Ordering::Relaxed);
        let values = [
            slice.input[0],
            slice.input[1],
            slice.output[0],
            slice.output[1],
            slice.input_power,
            slice.output_power,
            slice.reduction_db,
            slice.lift_db,
        ];
        for (cell, value) in self.cells[written as usize % LENGTH].iter().zip(values) {
            cell.store(value, Ordering::Relaxed);
        }
        self.written.store(written + 1, Ordering::Release);
    }

    /// Copies the last `count` slices into `into`, oldest first; those from before the start are
    /// silent. Returns how many slices were written in all.
    pub fn read(&self, count: usize, into: &mut Vec<Slice>) -> u64 {
        let count = count.min(LENGTH);
        let written = self.written.load(Ordering::Acquire);
        into.clear();
        for back in (1..=count as u64).rev() {
            if back > written {
                into.push(Slice::default());
                continue;
            }
            let cell = &self.cells[(written - back) as usize % LENGTH];
            let value = |index: usize| cell[index].load(Ordering::Relaxed);
            into.push(Slice {
                input: [value(0), value(1)],
                output: [value(2), value(3)],
                input_power: value(4),
                output_power: value(5),
                reduction_db: value(6),
                lift_db: value(7),
            });
        }
        written
    }
}

/// Gathers the samples of the audio thread into slices.
pub struct Collector {
    /// Samples per slice, and how far the current one is.
    per_slice: f64,
    filled: f64,
    samples: u32,
    slice: Slice,
}

impl Collector {
    pub fn new(sample_rate: f64) -> Self {
        Self {
            per_slice: sample_rate / PER_SECOND,
            filled: 0.0,
            samples: 0,
            slice: Slice::default(),
        }
    }

    pub fn add(&mut self, frame: &Frame, scope: &Scope) {
        let slice = &mut self.slice;
        if self.samples == 0 {
            *slice = Slice {
                input: [f32::MAX, f32::MIN],
                output: [f32::MAX, f32::MIN],
                ..Slice::default()
            };
        }
        for track in 0..2 {
            slice.input = [
                slice.input[0].min(frame.dry[track]),
                slice.input[1].max(frame.dry[track]),
            ];
            slice.output = [
                slice.output[0].min(frame.out[track]),
                slice.output[1].max(frame.out[track]),
            ];
            slice.input_power += frame.dry[track] * frame.dry[track];
            slice.output_power += frame.out[track] * frame.out[track];
        }
        slice.reduction_db = slice.reduction_db.min(frame.reduction_db);
        slice.lift_db = slice.lift_db.max(frame.reduction_db);
        self.samples += 1;
        self.filled += 1.0;
        if self.filled >= self.per_slice {
            // A slice does not last a whole number of samples: what is over goes to the next one.
            self.filled -= self.per_slice;
            let count = (2 * self.samples) as f32;
            slice.input_power /= count;
            slice.output_power /= count;
            scope.push(slice);
            self.samples = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(dry: f32, out: f32, reduction_db: f32) -> Frame {
        Frame {
            dry: [dry, dry],
            out: [out, out],
            reduction_db,
            level_db: 0.0,
        }
    }

    #[test]
    fn a_slice_keeps_the_extremes_the_power_and_the_deepest_reduction() {
        let scope = Scope::default();
        let mut collector = Collector::new(960.0);
        for (dry, out, reduction) in [
            (0.5, 0.25, -6.0),
            (-1.0, -0.5, -3.0),
            (0.0, 0.0, 0.0),
            (0.5, 0.25, -1.0),
        ] {
            collector.add(&frame(dry, out, reduction), &scope);
        }
        let mut slices = Vec::new();
        assert_eq!(scope.read(1, &mut slices), 1);
        assert_eq!(
            slices,
            [Slice {
                input: [-1.0, 0.5],
                output: [-0.5, 0.25],
                input_power: 0.375,
                output_power: 0.09375,
                reduction_db: -6.0,
                lift_db: 0.0,
            }]
        );
    }

    #[test]
    fn the_slices_keep_time_at_any_sample_rate() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            let scope = Scope::default();
            let mut collector = Collector::new(rate);
            for _ in 0..(rate as usize * 3) {
                collector.add(&frame(0.1, 0.1, 0.0), &scope);
            }
            let mut slices = Vec::new();
            let written = scope.read(4, &mut slices);
            assert!((written as f64 - 3.0 * PER_SECOND).abs() <= 1.0, "{rate}: {written}");
        }
    }

    #[test]
    fn the_last_slices_come_oldest_first_and_the_ring_turns_over() {
        let scope = Scope::default();
        let mut collector = Collector::new(PER_SECOND);
        let mut slices = Vec::new();
        collector.add(&frame(0.5, 0.5, 0.0), &scope);
        scope.read(3, &mut slices);
        assert_eq!(slices[0], Slice::default());
        assert_eq!(slices[2].input, [0.5, 0.5]);
        for index in 0..LENGTH + 5 {
            collector.add(&frame(index as f32, 0.0, 0.0), &scope);
        }
        scope.read(2, &mut slices);
        assert_eq!(slices[0].input[1], (LENGTH + 3) as f32);
        assert_eq!(slices[1].input[1], (LENGTH + 4) as f32);
        scope.read(LENGTH * 2, &mut slices);
        assert_eq!(slices.len(), LENGTH);
    }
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
}

const SILENCE_DB: f32 = -120.0;

fn decibels(amplitude: f32) -> f32 {
    (20.0 * amplitude.max(1e-6).log10()).max(SILENCE_DB)
}

impl Stats {
    /// `None` when nothing but silence went in.
    pub fn of(slices: &[Slice]) -> Option<Stats> {
        let mut peaks = [0f32; 2];
        let mut powers = [0f64; 2];
        let (mut reduced, mut reduction, mut deepest) = (0usize, 0f64, 0f32);
        for slice in slices {
            peaks[0] = peaks[0].max(slice.input[1]).max(-slice.input[0]);
            peaks[1] = peaks[1].max(slice.output[1]).max(-slice.output[0]);
            powers[0] += slice.input_power as f64;
            powers[1] += slice.output_power as f64;
            if slice.reduction_db < -0.1 {
                reduced += 1;
                reduction += slice.reduction_db as f64;
            }
            deepest = deepest.min(slice.reduction_db);
        }
        if peaks[0] < 1e-4 || slices.is_empty() {
            return None;
        }
        let average = |power: f64| decibels((power / slices.len() as f64).sqrt() as f32);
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
        })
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
        // Mean square 0.125 in, a quarter of it out.
        assert!((stats.input_average + 9.0309).abs() < 1e-3);
        assert!((stats.output_average + 15.0515).abs() < 1e-3);
        assert_eq!(
            (stats.mean_reduction, stats.deepest_reduction, stats.working),
            (-6.0, -6.0, 0.5)
        );
    }
}
