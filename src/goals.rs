//! Starting points by what the compression is for. A goal sets the style and the controls, and
//! puts the threshold where it belongs in the sound that is playing.
//!
//! The goals follow the usual grid of compression by what it aims at. Aimed at the peaks, the
//! threshold is high and the attack fast: the gain goes down in short spikes at the start of the
//! notes, and comes back. Aimed at the valleys, the threshold is low and the attack slow: the gain
//! is down through at least half of each note, and still comes back before the next. A fast attack
//! with a low threshold flattens everything, and a slow attack with a high threshold does nothing:
//! no goal goes there.

use crate::compress::Style;
use crate::scope::Stats;

/// What a goal works on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim {
    /// The start of the notes: what sticks out.
    Peaks,
    /// What follows the start: the body and the tail of the notes.
    Valleys,
}

pub struct Goal {
    pub aim: Aim,
    pub style: Style,
    pub ratio: f32,
    pub knee_db: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub lookahead_ms: f32,
    pub sidechain_hz: f32,
    /// Share of the time the sound plays that it spends above the threshold, 0 to 1: the threshold
    /// goes to the level that gives it.
    pub share: f32,
}

pub const COUNT: usize = 10;
/// The goals come in two rows of this many: the peaks, then the valleys.
pub const ROW: usize = 5;

/// A goal aimed at the peaks keeps the sound above the threshold for less than this share of the
/// time; a goal aimed at the valleys, for more.
pub const HALF: f32 = 0.5;

/// In the order of the names in [`crate::i18n::Strings::goals`].
pub const GOALS: [Goal; COUNT] = [
    // Headroom: only what sticks out is caught, at once, and let go at once.
    Goal {
        aim: Aim::Peaks,
        style: Style::Clean,
        ratio: 4.0,
        knee_db: 6.0,
        attack_ms: 1.0,
        release_ms: 60.0,
        lookahead_ms: 0.0,
        sidechain_hz: 20.0,
        share: 0.15,
    },
    // Even out: the loud moments are caught at once and given back slowly, so that the level of a
    // performance stays where it is put.
    Goal {
        aim: Aim::Peaks,
        style: Style::Velvet,
        ratio: 3.0,
        knee_db: 6.0,
        attack_ms: 3.0,
        release_ms: 300.0,
        lookahead_ms: 0.0,
        sidechain_hz: 90.0,
        share: 0.2,
    },
    // Thicken: the starts are flattened hard and let go at once. The body is untouched: the gain
    // that brings the peaks back where they were makes it louder.
    Goal {
        aim: Aim::Peaks,
        style: Style::Clean,
        ratio: 8.0,
        knee_db: 6.0,
        attack_ms: 0.5,
        release_ms: 40.0,
        lookahead_ms: 0.0,
        sidechain_hz: 20.0,
        share: 0.35,
    },
    // Farther: the starts are rounded off, as distance does.
    Goal {
        aim: Aim::Peaks,
        style: Style::Clean,
        ratio: 6.0,
        knee_db: 9.0,
        attack_ms: 0.2,
        release_ms: 100.0,
        lookahead_ms: 0.0,
        sidechain_hz: 20.0,
        share: 0.25,
    },
    // Limit: nothing gets past, the look-ahead sees the peaks coming.
    Goal {
        aim: Aim::Peaks,
        style: Style::Clean,
        ratio: 20.0,
        knee_db: 2.0,
        attack_ms: 0.3,
        release_ms: 80.0,
        lookahead_ms: 3.0,
        sidechain_hz: 20.0,
        share: 0.05,
    },
    // Punch: the slow attack lets the hit through, then the body is held down for long.
    Goal {
        aim: Aim::Valleys,
        style: Style::Clean,
        ratio: 4.0,
        knee_db: 3.0,
        attack_ms: 30.0,
        release_ms: 250.0,
        lookahead_ms: 0.0,
        sidechain_hz: 20.0,
        share: 0.6,
    },
    // Less room: as Punch, harder and for longer: what rings after the hit is turned down.
    Goal {
        aim: Aim::Valleys,
        style: Style::Clean,
        ratio: 6.0,
        knee_db: 3.0,
        attack_ms: 15.0,
        release_ms: 400.0,
        lookahead_ms: 0.0,
        sidechain_hz: 20.0,
        share: 0.7,
    },
    // Closer: as Punch, gently: the starts stand out a little, as they do from near.
    Goal {
        aim: Aim::Valleys,
        style: Style::Clean,
        ratio: 2.5,
        knee_db: 9.0,
        attack_ms: 40.0,
        release_ms: 200.0,
        lookahead_ms: 0.0,
        sidechain_hz: 20.0,
        share: 0.55,
    },
    // Groove: the hit goes through, the body is pulled down and comes back at once: the level
    // moves with the rhythm.
    Goal {
        aim: Aim::Valleys,
        style: Style::Clean,
        ratio: 4.0,
        knee_db: 6.0,
        attack_ms: 30.0,
        release_ms: 60.0,
        lookahead_ms: 0.0,
        sidechain_hz: 20.0,
        share: 0.6,
    },
    // Glue a bus: a low ratio, a slow attack, a quick release, a few decibels, the lows kept out
    // of the detector.
    Goal {
        aim: Aim::Valleys,
        style: Style::Vintage,
        ratio: 2.0,
        knee_db: 12.0,
        attack_ms: 30.0,
        release_ms: 100.0,
        lookahead_ms: 0.0,
        sidechain_hz: 100.0,
        share: 0.55,
    },
];

impl Goal {
    /// The threshold for this goal in a sound that measures `stats`, in decibels.
    pub fn threshold_db(&self, stats: &Stats) -> f32 {
        // To the half decibel, as the control reads.
        ((stats.level_above(self.share) * 2.0).round() / 2.0).clamp(-60.0, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compress::{Compressor, Settings};
    use crate::scope::{simulate, Advice, Collector, Scope};
    use std::f64::consts::TAU;

    const RATE: f64 = 48_000.0;
    const SECONDS: f64 = 4.0;

    fn noise(seed: &mut u32) -> f64 {
        *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (*seed >> 8) as f64 / (1u32 << 23) as f64 - 1.0
    }

    /// Plucked notes, two a second, of uneven loudness: a sharp start, then a decay.
    fn plucked() -> Vec<f32> {
        (0..(RATE * SECONDS) as usize)
            .map(|n| {
                let time = n as f64 / RATE;
                let since = time % 0.5;
                let level = [0.8, 0.5, 0.65, 0.4][(time / 0.5) as usize % 4];
                let tone = (TAU * 220.0 * time).sin() + 0.4 * (TAU * 440.0 * time).sin();
                (level / 1.4 * (-since * 5.0).exp() * tone) as f32
            })
            .collect()
    }

    /// Drum hits, two a second, in a room: a short burst, then what rings after it.
    fn drums() -> Vec<f32> {
        let mut seed = 3u32;
        (0..(RATE * SECONDS) as usize)
            .map(|n| {
                let since = (n as f64 / RATE) % 0.5;
                let hit = 0.9 * (-since * 60.0).exp() * (TAU * 180.0 * since).sin();
                let room = 0.12 * (-since * 5.0).exp() * noise(&mut seed);
                (hit + room) as f32
            })
            .collect()
    }

    /// Sung notes of uneven loudness and length, with a soft start and a short breath between.
    fn voice() -> Vec<f32> {
        // Start, length and level of each note.
        let notes = [
            (0.0, 0.5, 0.7),
            (0.6, 0.35, 0.3),
            (1.05, 0.7, 0.5),
            (1.9, 0.4, 0.85),
            (2.4, 0.5, 0.25),
            (3.0, 0.85, 0.6),
        ];
        (0..(RATE * SECONDS) as usize)
            .map(|n| {
                let time = n as f64 / RATE;
                let Some(&(start, length, level)) = notes.iter().find(|note| time >= note.0 && time < note.0 + note.1)
                else {
                    return 0.0;
                };
                let since = time - start;
                let shape = (since / 0.03).min(1.0) * ((length - since) / 0.06).min(1.0) * (-since * 1.2).exp();
                let tone = (TAU * 196.0 * time).sin() + 0.5 * (TAU * 392.0 * time).sin();
                (level / 1.5 * shape * tone) as f32
            })
            .collect()
    }

    fn sounds() -> [(&'static str, Vec<f32>); 3] {
        [("plucked", plucked()), ("drums", drums()), ("voice", voice())]
    }

    /// What the plugin measures of a sound with these controls, and the gain reduction of the
    /// compressor itself, sample by sample.
    fn through(settings: &Settings, input: &[f32]) -> (Stats, Vec<f32>) {
        let scope = Scope::default();
        let mut collector = Collector::new(RATE);
        let mut compressor = Compressor::new(RATE);
        compressor.reset();
        let mut output = input.to_vec();
        let mut reduction = Vec::with_capacity(input.len());
        compressor.process(settings, &mut [&mut output[..]], |frame| {
            collector.add(frame, &scope);
            reduction.push(frame.reduction_db);
        });
        let mut trace = Vec::new();
        scope.read(input.len() / 12, &mut trace);
        let mut picture = Vec::new();
        simulate(settings, &trace, 0, &mut picture);
        (Stats::of(&picture).unwrap(), reduction)
    }

    /// The controls a goal gives on a sound, as the interface sets them.
    fn settings_of(goal: &Goal, input: &[f32]) -> Settings {
        let (stats, _) = through(&Settings::default(), input);
        Settings {
            style: goal.style,
            threshold_db: goal.threshold_db(&stats) as f64,
            ratio: goal.ratio as f64,
            knee_db: goal.knee_db as f64,
            attack_ms: goal.attack_ms as f64,
            release_ms: goal.release_ms as f64,
            lookahead_ms: goal.lookahead_ms as f64,
            sidechain_hz: goal.sidechain_hz as f64,
            ..Settings::default()
        }
    }

    /// Share of the time the sound plays during which the gain is down by half a decibel or more.
    fn at_work(input: &[f32], reduction: &[f32]) -> f32 {
        // A stretch of 3 ms plays if its loudest sample is above -70 dB.
        let (mut playing, mut working) = (0, 0);
        for (sound, gain) in input.chunks(144).zip(reduction.chunks(144)) {
            if sound.iter().any(|sample| sample.abs() > 3e-4) {
                playing += 1;
                working += gain.iter().any(|&gain| gain <= -0.5) as usize;
            }
        }
        working as f32 / playing as f32
    }

    #[test]
    fn the_spread_of_the_level_puts_the_threshold_for_a_share_of_the_time() {
        for (name, input) in sounds() {
            let (stats, _) = through(&Settings::default(), &input);
            assert!(stats.above.windows(2).all(|pair| pair[0] >= pair[1]), "{name}");
            assert!(stats.above[0] <= stats.input_peak + 0.25, "{name}");
            for share in [0.05, 0.15, 0.3, 0.5, 0.7] {
                // The way a threshold is searched for by hand: everything as fast and as hard as
                // it goes, and the gain reduction watched.
                let settings = Settings {
                    threshold_db: stats.level_above(share) as f64,
                    ratio: 20.0,
                    knee_db: 0.0,
                    attack_ms: 0.05,
                    release_ms: 5.0,
                    ..Settings::default()
                };
                let (_, reduction) = through(&settings, &input);
                let working = at_work(&input, &reduction);
                assert!((working - share).abs() < 0.12, "{name} {share}: {working}");
            }
        }
    }

    #[test]
    fn a_goal_aims_at_the_peaks_or_at_the_valleys() {
        for (index, goal) in GOALS.iter().enumerate() {
            assert_eq!(goal.aim, if index < ROW { Aim::Peaks } else { Aim::Valleys });
            match goal.aim {
                // Short spikes of gain reduction, with an attack that catches them.
                Aim::Peaks => assert!(goal.share <= 0.35 && goal.attack_ms <= 3.0, "{index}"),
                // Gain reduction through at least half the note, the start left alone, and a part
                // of the note where the gain is back.
                Aim::Valleys => assert!((HALF..=0.7).contains(&goal.share) && goal.attack_ms >= 15.0, "{index}"),
            }
        }
    }

    #[test]
    fn the_goals_are_told_apart() {
        for (index, goal) in GOALS.iter().enumerate() {
            for other in &GOALS[index + 1..] {
                assert!(
                    (goal.style, goal.ratio, goal.attack_ms, goal.release_ms)
                        != (other.style, other.ratio, other.attack_ms, other.release_ms)
                );
            }
        }
    }

    #[test]
    fn a_goal_does_what_it_says_on_real_processing() {
        for (name, input) in sounds() {
            for (index, goal) in GOALS.iter().enumerate() {
                let settings = settings_of(goal, &input);
                let (stats, reduction) = through(&settings, &input);
                let deepest = reduction.iter().fold(0f32, |deepest, &gain| deepest.min(gain));
                let peaks = stats.output_peak - stats.input_peak;
                let valleys = stats.valleys.unwrap();
                let told = format!("{name} {index}: {deepest} {peaks} {valleys:?}");
                assert!(deepest < -1.0, "{told}");
                // Evening out gives the gain back slowly on purpose: it is told apart below.
                let evening_out = index == 1;
                match goal.aim {
                    // The peaks come down and the valleys are left where they were.
                    Aim::Peaks if !evening_out => {
                        assert!(peaks < -1.0, "{told}");
                        assert!(valleys.reduction > -1.1, "{told}");
                        assert!(at_work(&input, &reduction) < HALF, "{told}");
                    }
                    Aim::Peaks => assert!(peaks <= 0.0 && valleys.reduction < 0.0, "{told}"),
                    // On a sound with a sharp start, the start gets through and what follows is
                    // turned down; the gain is down for more than half the time.
                    Aim::Valleys => {
                        assert!(at_work(&input, &reduction) > HALF, "{told}");
                        if name != "voice" {
                            assert!(peaks > -4.0 && valleys.change < peaks - 0.5, "{told}");
                        }
                    }
                }
                // No goal starts with a warning on screen, but one: evening out drums holds the
                // gain down between the hits, which is not what it is for.
                let advice = stats.advice(&settings);
                if name == "drums" && evening_out {
                    assert!(matches!(advice, Some(Advice::GainStaysDown { .. })), "{told}");
                } else {
                    assert_eq!(advice, None, "{told}");
                }
            }
        }
    }

    #[test]
    fn the_threshold_stays_on_the_scale() {
        let (mut stats, _) = through(&Settings::default(), &plucked());
        stats.above = [-80.0; crate::scope::SHARES];
        assert_eq!(GOALS[5].threshold_db(&stats), -60.0);
        stats.above = [4.0; crate::scope::SHARES];
        assert_eq!(GOALS[4].threshold_db(&stats), 0.0);
        stats.above = [-10.3; crate::scope::SHARES];
        assert_eq!(GOALS[0].threshold_db(&stats), -10.5);
    }

    #[test]
    fn every_goal_fits_the_controls() {
        for goal in &GOALS {
            assert!((1.0..=20.0).contains(&goal.ratio));
            assert!((0.0..=24.0).contains(&goal.knee_db));
            assert!((0.05..=250.0).contains(&goal.attack_ms));
            assert!((5.0..=2500.0).contains(&goal.release_ms));
            assert!((0.0..=20.0).contains(&goal.lookahead_ms));
            assert!((20.0..=500.0).contains(&goal.sidechain_hz));
            assert!((0.0..=1.0).contains(&goal.share));
        }
    }
}
