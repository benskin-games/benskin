//! What a list of measured times or counts says.

/// The middle, the 99th percentile and the worst of a list of numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary {
    /// Half of the numbers are at or under this one.
    pub median: f64,
    /// 99% of the numbers are at or under this one.
    pub p99: f64,
    /// The largest number.
    pub worst: f64,
}

impl Summary {
    /// Reads `numbers`, in any order. Nothing measured gives nothing.
    #[must_use]
    pub fn of(numbers: &[f64]) -> Option<Self> {
        let mut sorted = numbers.to_vec();
        sorted.sort_by(f64::total_cmp);
        let worst = *sorted.last()?;
        let middle = sorted.len() / 2;
        let median = if sorted.len().is_multiple_of(2) {
            f64::midpoint(sorted[middle - 1], sorted[middle])
        } else {
            sorted[middle]
        };
        // The nearest rank: a number that was measured, never one between two.
        let p99 = sorted[(sorted.len() * 99).div_ceil(100) - 1];
        Some(Self { median, p99, worst })
    }
}

/// How many of `numbers` are over `limit`, in percent. Nothing measured gives nothing.
#[must_use]
pub fn percent_over(numbers: &[f64], limit: f64) -> Option<f64> {
    let over = numbers.iter().filter(|number| **number > limit).count();
    (!numbers.is_empty()).then(|| over as f64 * 100.0 / numbers.len() as f64)
}

/// Whether frames of `median_ms` follow a screen of `refresh_hz`.
///
/// A driver may keep the refresh limit on when the game asks to lift it.
#[must_use]
pub fn follows_the_screen(median_ms: f64, refresh_hz: f64) -> bool {
    const TOLERANCE: f64 = 0.02;
    (median_ms * refresh_hz / 1_000.0 - 1.0).abs() < TOLERANCE
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1, 2, 3 … `last`, from the largest down.
    fn counting_down_from(last: u32) -> Vec<f64> {
        (1..=last).rev().map(f64::from).collect()
    }

    #[test]
    fn an_even_list_has_its_median_between_the_two_middle_numbers() {
        assert_eq!(Summary::of(&counting_down_from(100)).unwrap().median, 50.5);
    }

    #[test]
    fn an_odd_list_has_its_median_in_the_middle() {
        assert_eq!(Summary::of(&[30.0, 10.0, 20.0]).unwrap().median, 20.0);
    }

    #[test]
    fn ninety_nine_of_a_hundred_numbers_are_at_or_under_the_99th_percentile() {
        assert_eq!(Summary::of(&counting_down_from(100)).unwrap().p99, 99.0);
    }

    #[test]
    fn the_99th_percentile_of_a_short_list_is_its_worst_number() {
        assert_eq!(Summary::of(&counting_down_from(50)).unwrap().p99, 50.0);
    }

    #[test]
    fn two_slow_frames_in_two_hundred_do_not_move_the_99th_percentile() {
        let mut frames = vec![10.0; 198];
        frames.extend([80.0, 90.0]);
        assert_eq!(Summary::of(&frames).unwrap().p99, 10.0);
    }

    #[test]
    fn three_slow_frames_in_two_hundred_move_the_99th_percentile() {
        let mut frames = vec![10.0; 197];
        frames.extend([70.0, 80.0, 90.0]);
        assert_eq!(Summary::of(&frames).unwrap().p99, 70.0);
    }

    #[test]
    fn one_slow_frame_is_the_worst() {
        let mut frames = vec![10.0; 999];
        frames.insert(3, 250.0);
        assert_eq!(Summary::of(&frames).unwrap().worst, 250.0);
    }

    #[test]
    fn nothing_measured_has_no_summary() {
        assert_eq!(Summary::of(&[]), None);
    }

    #[test]
    fn a_frame_exactly_at_the_limit_is_not_over_it() {
        assert_eq!(percent_over(&[16.7, 16.7, 16.7, 16.8], 16.7), Some(25.0));
    }

    #[test]
    fn nothing_measured_has_no_share_over_the_limit() {
        assert_eq!(percent_over(&[], 16.7), None);
    }

    #[test]
    fn frames_at_the_pace_of_the_screen_follow_it() {
        assert!(follows_the_screen(16.68, 60.0));
    }

    #[test]
    fn frames_faster_or_slower_than_the_screen_do_not_follow_it() {
        assert!(!follows_the_screen(9.0, 60.0));
        assert!(!follows_the_screen(20.0, 60.0));
    }
}
