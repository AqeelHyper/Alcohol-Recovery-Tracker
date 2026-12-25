//! The recovery estimate. No UI code, and no stored percentages: progress is
//! always worked out again from the start date and the logged drinks.

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::body::{PART_COUNT, PARTS};
use crate::units::UnitSystem;

const SECONDS_PER_DAY: f64 = 86_400.0;

/// One logged amount. Times are the user's local time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Drink {
    pub id: u64,
    pub at: NaiveDateTime,
    pub grams: f64,
}

/// Recovery of every body part, from 0.0 to 1.0, in the order of `PARTS`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recovery(pub [f64; PART_COUNT]);

impl Recovery {
    pub const NONE: Self = Self([0.0; PART_COUNT]);

    pub fn overall(&self) -> f64 {
        self.0.iter().sum::<f64>() / PART_COUNT as f64
    }

    /// Alcohol-free time closes part of the remaining gap.
    fn rest(&mut self, days: f64) {
        for (progress, part) in self.0.iter_mut().zip(&PARTS) {
            *progress = 1.0 - (1.0 - *progress) * (-days / part.recovery_days).exp();
        }
    }

    /// Alcohol removes a share of the progress made so far.
    fn drink(&mut self, grams: f64) {
        let units = UnitSystem::Uk.amount_in(grams);
        for (progress, part) in self.0.iter_mut().zip(&PARTS) {
            *progress *= (-part.sensitivity * units).exp();
        }
    }
}

/// Recovery just before and just after one drink.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Impact {
    pub before: Recovery,
    pub after: Recovery,
}

#[derive(Debug)]
pub struct Timeline {
    /// Drink id and its impact, oldest first.
    pub impacts: Vec<(u64, Impact)>,
    pub now: Recovery,
}

/// Replays every drink in time order, from the start date up to `now`.
/// Drinks outside that period are ignored.
pub fn replay(start: NaiveDateTime, drinks: &[Drink], now: NaiveDateTime) -> Timeline {
    let mut ordered: Vec<&Drink> = drinks
        .iter()
        .filter(|drink| drink.at >= start && drink.at <= now)
        .collect();
    ordered.sort_by_key(|drink| (drink.at, drink.id));

    let mut recovery = Recovery::NONE;
    let mut clock = start;
    let mut impacts = Vec::with_capacity(ordered.len());
    for drink in ordered {
        recovery.rest(days_between(clock, drink.at));
        clock = drink.at;
        let before = recovery;
        recovery.drink(drink.grams);
        let after = recovery;
        impacts.push((drink.id, Impact { before, after }));
    }
    recovery.rest(days_between(clock, now));
    Timeline {
        impacts,
        now: recovery,
    }
}

/// What today's recovery would become if this drink were logged.
pub fn preview(start: NaiveDateTime, drinks: &[Drink], extra: Drink, now: NaiveDateTime) -> Impact {
    let before = replay(start, drinks, now).now;
    let mut with_extra = drinks.to_vec();
    with_extra.push(extra);
    let after = replay(start, &with_extra, now).now;
    Impact { before, after }
}

/// Time without alcohol: since the latest drink, or since the start date.
pub fn alcohol_free_since(
    start: NaiveDateTime,
    drinks: &[Drink],
    now: NaiveDateTime,
) -> NaiveDateTime {
    drinks
        .iter()
        .map(|drink| drink.at)
        .filter(|at| *at >= start && *at <= now)
        .max()
        .unwrap_or(start)
}

/// Never negative, so a clock moved backwards cannot undo recovery.
pub fn days_between(from: NaiveDateTime, to: NaiveDateTime) -> f64 {
    ((to - from).num_seconds() as f64 / SECONDS_PER_DAY).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, NaiveDate};

    fn start() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap()
    }

    fn day(days: i64) -> NaiveDateTime {
        start() + Duration::days(days)
    }

    fn drink(id: u64, on_day: i64, units: f64) -> Drink {
        Drink {
            id,
            at: day(on_day),
            grams: UnitSystem::Uk.to_grams(units),
        }
    }

    fn assert_close(a: Recovery, b: Recovery) {
        for (a, b) in a.0.iter().zip(b.0) {
            assert!((a - b).abs() < 1e-9, "{a} differs from {b}");
        }
    }

    #[test]
    fn starts_at_zero_and_rises_without_alcohol() {
        assert_eq!(replay(start(), &[], start()).now, Recovery::NONE);
        let mut last = Recovery::NONE;
        for days in [1, 7, 30, 90, 365] {
            let next = replay(start(), &[], day(days)).now;
            for (next, last) in next.0.iter().zip(last.0) {
                assert!(*next > last && *next <= 1.0);
            }
            last = next;
        }
    }

    #[test]
    fn follows_the_documented_formula() {
        for (index, part) in PARTS.iter().enumerate() {
            let rested = 1.0 - (-30.0 / part.recovery_days).exp();
            let expected = rested * (-part.sensitivity * 10.0).exp();
            let actual = replay(start(), &[drink(1, 30, 10.0)], day(30)).now.0[index];
            assert!((actual - expected).abs() < 1e-9, "{}", part.name);
        }
    }

    #[test]
    fn more_units_mean_a_bigger_setback_but_never_below_zero() {
        let mut last = replay(start(), &[], day(30)).now;
        for units in [1.0, 4.0, 10.0, 200.0] {
            let next = replay(start(), &[drink(1, 30, units)], day(30)).now;
            for (next, last) in next.0.iter().zip(last.0) {
                assert!(*next < last && *next >= 0.0);
            }
            last = next;
        }
    }

    #[test]
    fn ten_shots_equal_one_ten_unit_entry() {
        let shots: Vec<_> = (0..10).map(|id| drink(id, 20, 1.0)).collect();
        assert_close(
            replay(start(), &shots, day(25)).now,
            replay(start(), &[drink(1, 20, 10.0)], day(25)).now,
        );
    }

    #[test]
    fn entry_order_does_not_matter() {
        let (a, b, c) = (drink(1, 5, 2.0), drink(2, 12, 6.0), drink(3, 20, 1.0));
        let sorted = replay(start(), &[a.clone(), b.clone(), c.clone()], day(30));
        let shuffled = replay(start(), &[c, a, b], day(30));
        assert_eq!(sorted.now, shuffled.now);
        assert_eq!(sorted.impacts, shuffled.impacts);
    }

    #[test]
    fn drinks_outside_the_period_are_ignored() {
        let outside = [drink(1, -3, 5.0), drink(2, 40, 5.0)];
        let timeline = replay(start(), &outside, day(30));
        assert_eq!(timeline.now, replay(start(), &[], day(30)).now);
        assert!(timeline.impacts.is_empty());
        assert_eq!(alcohol_free_since(start(), &outside, day(30)), start());
    }

    #[test]
    fn preview_matches_the_result_after_saving() {
        let logged = [drink(1, 10, 3.0)];
        // Backdated: the preview must still show the effect on today.
        let extra = drink(2, 5, 4.0);
        let impact = preview(start(), &logged, extra.clone(), day(30));
        let saved = replay(start(), &[logged[0].clone(), extra], day(30)).now;
        assert_eq!(impact.after, saved);
        assert!(impact.after.overall() < impact.before.overall());
    }

    #[test]
    fn alcohol_free_time_counts_from_the_latest_drink() {
        let drinks = [drink(1, 20, 1.0), drink(2, 5, 1.0)];
        assert_eq!(alcohol_free_since(start(), &drinks, day(30)), day(20));
        assert_eq!(alcohol_free_since(start(), &[], day(30)), start());
    }

    #[test]
    fn clock_moved_backwards_is_harmless() {
        assert_eq!(replay(start(), &[], day(-2)).now, Recovery::NONE);
    }
}
