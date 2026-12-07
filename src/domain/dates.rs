use chrono::{Datelike, Duration, NaiveDate};

/// Return the English full name for ISO weekday 1..=7; returns "Unknown" for
/// anything else.
pub fn weekday_name(number: u32) -> &'static str {
    match number {
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4 => "Thursday",
        5 => "Friday",
        6 => "Saturday",
        7 => "Sunday",
        _ => "Unknown",
    }
}

/// Is this date the given ISO weekday?
pub fn is_on(weekday: u32, date: NaiveDate) -> bool {
    (1..=7).contains(&weekday) && date.weekday().number_from_monday() == weekday
}

/// First date >= `date` that falls on `weekday`.
pub fn next_on_or_after(weekday: u32, date: NaiveDate) -> NaiveDate {
    if !(1..=7).contains(&weekday) {
        return date;
    }
    let current = date.weekday().number_from_monday();
    let offset = (weekday as i64 - current as i64).rem_euclid(7);
    date + Duration::days(offset)
}

/// First date strictly after `date` that falls on `weekday`.
pub fn next_after(weekday: u32, date: NaiveDate) -> NaiveDate {
    next_on_or_after(weekday, date + Duration::days(1))
}

/// Add `weeks` weeks to `date`.
pub fn add_weeks(date: NaiveDate, weeks: i64) -> NaiveDate {
    date.checked_add_signed(Duration::days(weeks.saturating_mul(7)))
        .unwrap_or(date)
}

/// Signed number of days from `a` to `b` (b - a).
#[allow(dead_code)]
pub fn days_between(a: NaiveDate, b: NaiveDate) -> i64 {
    (b - a).num_days()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn names_cover_all_weekdays_and_unknown() {
        assert_eq!(weekday_name(1), "Monday");
        assert_eq!(weekday_name(2), "Tuesday");
        assert_eq!(weekday_name(3), "Wednesday");
        assert_eq!(weekday_name(4), "Thursday");
        assert_eq!(weekday_name(5), "Friday");
        assert_eq!(weekday_name(6), "Saturday");
        assert_eq!(weekday_name(7), "Sunday");
        assert_eq!(weekday_name(0), "Unknown");
        assert_eq!(weekday_name(8), "Unknown");
        assert_eq!(weekday_name(u32::MAX), "Unknown");
    }

    #[test]
    fn is_on_checks_weekday() {
        let monday = date(2026, 12, 7);
        assert!(is_on(1, monday));
        assert!(!is_on(2, monday));
        assert!(!is_on(0, monday));
        assert!(!is_on(8, monday));
    }

    #[test]
    fn next_on_or_after_returns_same_day() {
        let monday = date(2026, 12, 7);
        assert_eq!(next_on_or_after(1, monday), monday);
    }

    #[test]
    fn next_on_or_after_wraps_forward() {
        let monday = date(2026, 12, 7);
        assert_eq!(next_on_or_after(2, monday), date(2026, 12, 8));
        assert_eq!(next_on_or_after(7, monday), date(2026, 12, 13));
        assert_eq!(next_on_or_after(1, date(2026, 12, 8)), date(2026, 12, 14));
    }

    #[test]
    fn next_on_or_after_invalid_weekday_returns_date() {
        let d = date(2026, 12, 7);
        assert_eq!(next_on_or_after(0, d), d);
        assert_eq!(next_on_or_after(8, d), d);
    }

    #[test]
    fn next_after_same_day_jumps_seven() {
        let monday = date(2026, 12, 7);
        assert_eq!(next_after(1, monday), date(2026, 12, 14));
    }

    #[test]
    fn next_after_rolls_over_month_and_year() {
        let thursday = date(2026, 12, 31);
        assert_eq!(next_after(4, thursday), date(2027, 1, 7));
        assert_eq!(next_on_or_after(1, thursday), date(2027, 1, 4));
        assert_eq!(next_on_or_after(5, date(2026, 12, 28)), date(2027, 1, 1));
    }

    #[test]
    fn adds_weeks_across_year_boundary() {
        let d = date(2024, 12, 31);
        assert_eq!(add_weeks(d, 1), date(2025, 1, 7));
        assert_eq!(add_weeks(d, 0), d);
        assert_eq!(add_weeks(d, -1), date(2024, 12, 24));
        assert_eq!(add_weeks(date(2026, 1, 5), -2), date(2025, 12, 22));
    }

    #[test]
    fn days_between_is_signed() {
        let a = date(2026, 12, 7);
        let b = date(2026, 12, 14);
        assert_eq!(days_between(a, b), 7);
        assert_eq!(days_between(b, a), -7);
        assert_eq!(days_between(a, a), 0);
        assert_eq!(days_between(date(2026, 12, 31), date(2027, 1, 1)), 1);
    }
}
