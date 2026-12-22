//! The regular session of the US exchanges. The data crate uses it to select the bars, and the chart
//! crate uses it to shade the other bars.

use chrono::{DateTime, Timelike};
use chrono_tz::America::New_York;

/// The start of the regular session, 09:30, in minutes after midnight in New York.
pub const REGULAR_OPEN_MIN: u32 = 9 * 60 + 30;
/// The end of the regular session, 16:00, in minutes after midnight in New York.
pub const REGULAR_CLOSE_MIN: u32 = 16 * 60;

/// True when `time_ms` is in 09:30 <= t < 16:00 in New York. The rule does not know the weekends,
/// the holidays, and the half days.
pub fn is_regular_session(time_ms: i64) -> bool {
    DateTime::from_timestamp_millis(time_ms).is_some_and(|time| {
        let local = time.with_timezone(&New_York);
        let minute = local.hour() * 60 + local.minute();
        (REGULAR_OPEN_MIN..REGULAR_CLOSE_MIN).contains(&minute)
    })
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    #[test]
    fn the_session_has_its_first_minute_and_not_its_last() {
        // The clocks are different in January and in July.
        for month in [1, 7] {
            for (hour, minute, expected) in [
                (0, 0, false),
                (9, 29, false),
                (9, 30, true),
                (15, 59, true),
                (16, 0, false),
            ] {
                let time = New_York.with_ymd_and_hms(2026, month, 14, hour, minute, 0);
                let time = time.unwrap().timestamp_millis();
                assert_eq!(is_regular_session(time), expected, "{hour}:{minute}");
            }
        }
    }

    #[test]
    fn a_time_that_is_not_in_the_calendar_is_not_in_the_session() {
        assert!(!is_regular_session(i64::MIN));
        assert!(!is_regular_session(i64::MAX));
    }
}
