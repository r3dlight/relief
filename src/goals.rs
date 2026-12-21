//! Starting points by what the compression is for. A goal sets the style and the controls, and
//! puts the threshold where it belongs in the sound that is playing.

use crate::compress::Style;
use crate::scope::Stats;

pub struct Goal {
    pub style: Style,
    pub ratio: f32,
    pub knee_db: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub lookahead_ms: f32,
    pub sidechain_hz: f32,
    pub mix: f32,
    /// Where the threshold goes between the average level of the sound (0) and its peaks (1);
    /// below zero, under the average.
    pub place: f32,
}

pub const COUNT: usize = 6;

/// In the order of the names in [`crate::i18n::Strings::goals`].
pub const GOALS: [Goal; COUNT] = [
    // Tame the peaks: only what sticks out is caught, quickly, and let go at once.
    Goal {
        style: Style::Clean,
        ratio: 4.0,
        knee_db: 6.0,
        attack_ms: 3.0,
        release_ms: 120.0,
        lookahead_ms: 0.0,
        sidechain_hz: 20.0,
        mix: 1.0,
        place: 0.55,
    },
    // Even out a voice: works most of the time, gently, without pumping.
    Goal {
        style: Style::Velvet,
        ratio: 3.0,
        knee_db: 12.0,
        attack_ms: 10.0,
        release_ms: 180.0,
        lookahead_ms: 0.0,
        sidechain_hz: 90.0,
        mix: 1.0,
        place: 0.15,
    },
    // Punch: the slow attack lets the hit through, then the body is pulled down.
    Goal {
        style: Style::Clean,
        ratio: 4.0,
        knee_db: 3.0,
        attack_ms: 30.0,
        release_ms: 90.0,
        lookahead_ms: 0.0,
        sidechain_hz: 20.0,
        mix: 1.0,
        place: 0.35,
    },
    // Glue a bus: a low ratio, slow, a few decibels, the lows kept out of the detector.
    Goal {
        style: Style::Vintage,
        ratio: 2.0,
        knee_db: 12.0,
        attack_ms: 30.0,
        release_ms: 300.0,
        lookahead_ms: 0.0,
        sidechain_hz: 100.0,
        mix: 1.0,
        place: 0.5,
    },
    // Thicken: crushed hard and blended under the untouched sound, which keeps its peaks.
    Goal {
        style: Style::Clean,
        ratio: 10.0,
        knee_db: 6.0,
        attack_ms: 2.0,
        release_ms: 80.0,
        lookahead_ms: 0.0,
        sidechain_hz: 20.0,
        mix: 0.4,
        place: -0.4,
    },
    // Limit: nothing gets past, the look-ahead sees the peaks coming.
    Goal {
        style: Style::Clean,
        ratio: 20.0,
        knee_db: 2.0,
        attack_ms: 0.3,
        release_ms: 80.0,
        lookahead_ms: 3.0,
        sidechain_hz: 20.0,
        mix: 1.0,
        place: 0.8,
    },
];

/// A sine reads this much lower on average than at its peaks.
const AVERAGE_TO_PEAK_DB: f32 = 3.0;

impl Goal {
    /// The threshold for this goal in a sound that measures `stats`, in decibels.
    pub fn threshold_db(&self, stats: &Stats) -> f32 {
        let average = stats.input_average + AVERAGE_TO_PEAK_DB;
        let span = (stats.input_peak - average).max(0.0);
        (average + self.place * span).clamp(-60.0, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats(peak: f32, average: f32) -> Stats {
        Stats {
            input_peak: peak,
            input_average: average,
            output_peak: peak,
            output_average: average,
            mean_reduction: 0.0,
            deepest_reduction: 0.0,
            working: 0.0,
            valleys: None,
        }
    }

    #[test]
    fn the_threshold_sits_between_the_average_and_the_peaks() {
        let drums = stats(-3.0, -21.0);
        // Average read as a peak: -18 dB, 15 dB under the peaks.
        assert_eq!(GOALS[0].threshold_db(&drums), -18.0 + 0.55 * 15.0);
        assert_eq!(GOALS[5].threshold_db(&drums), -6.0);
        // Thickening goes under the average.
        assert_eq!(GOALS[4].threshold_db(&drums), -24.0);
    }

    #[test]
    fn the_threshold_stays_on_the_scale() {
        assert_eq!(GOALS[4].threshold_db(&stats(-50.0, -70.0)), -60.0);
        assert_eq!(GOALS[5].threshold_db(&stats(6.0, 2.0)), 0.0);
        // A steady tone has no peaks above its average.
        assert_eq!(GOALS[0].threshold_db(&stats(-10.0, -13.0)), -10.0);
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
            assert!((0.0..=1.0).contains(&goal.mix));
        }
    }
}
