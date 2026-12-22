//! Bar time frames and their text form.

use std::fmt;
use std::str::FromStr;

/// The length of one bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimeFrame {
    Min(u32),
    Hour(u32),
    Day,
    Week,
    Month,
}

impl TimeFrame {
    /// The usual length in minutes, for comparisons. `Min(60)` is equal to `Hour(1)`.
    pub fn minutes(self) -> u32 {
        const DAY: u32 = 24 * 60;
        match self {
            Self::Min(count) => count,
            Self::Hour(count) => count.saturating_mul(60),
            Self::Day => DAY,
            Self::Week => 7 * DAY,
            Self::Month => 30 * DAY,
        }
    }
}

/// The text is not a valid time frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseTimeFrameError {
    pub text: String,
}

impl fmt::Display for ParseTimeFrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "'{}' is not a time frame; use a form such as 5m, 1h, 1d, 1w, or 1mo",
            self.text
        )
    }
}

impl std::error::Error for ParseTimeFrameError {}

impl FromStr for TimeFrame {
    type Err = ParseTimeFrameError;

    /// Accepts a positive count for minutes and hours (`2m`, `4h`), and exactly `1d`, `1w`, `1mo`.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let error = || ParseTimeFrameError {
            text: text.to_string(),
        };
        match text {
            "1d" => return Ok(Self::Day),
            "1w" => return Ok(Self::Week),
            "1mo" => return Ok(Self::Month),
            _ => {}
        }
        if let Some(count) = text.strip_suffix('m') {
            parse_count(count).map(Self::Min).ok_or_else(error)
        } else if let Some(count) = text.strip_suffix('h') {
            parse_count(count).map(Self::Hour).ok_or_else(error)
        } else {
            Err(error())
        }
    }
}

/// Parses a positive count in its shortest form, so that `Display` gives the same text back.
fn parse_count(text: &str) -> Option<u32> {
    if !text.bytes().all(|b| b.is_ascii_digit()) || text.starts_with('0') {
        return None;
    }
    text.parse().ok()
}

impl fmt::Display for TimeFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Min(count) => write!(f, "{count}m"),
            Self::Hour(count) => write!(f, "{count}h"),
            Self::Day => f.write_str("1d"),
            Self::Week => f.write_str("1w"),
            Self::Month => f.write_str("1mo"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listed_forms_round_trip() {
        let cases = [
            ("1m", TimeFrame::Min(1)),
            ("5m", TimeFrame::Min(5)),
            ("15m", TimeFrame::Min(15)),
            ("30m", TimeFrame::Min(30)),
            ("1h", TimeFrame::Hour(1)),
            ("4h", TimeFrame::Hour(4)),
            ("1d", TimeFrame::Day),
            ("1w", TimeFrame::Week),
            ("1mo", TimeFrame::Month),
        ];
        for (text, expected) in cases {
            assert_eq!(text.parse(), Ok(expected), "{text}");
            assert_eq!(expected.to_string(), text);
        }
    }

    #[test]
    fn any_positive_minute_or_hour_count_is_valid() {
        assert_eq!("2m".parse(), Ok(TimeFrame::Min(2)));
        assert_eq!("2h".parse(), Ok(TimeFrame::Hour(2)));
    }

    #[test]
    fn equal_lengths_have_equal_minutes() {
        assert_eq!(TimeFrame::Min(60).minutes(), TimeFrame::Hour(1).minutes());
        assert_eq!(TimeFrame::Hour(24).minutes(), TimeFrame::Day.minutes());
        assert_eq!(TimeFrame::Hour(u32::MAX).minutes(), u32::MAX);
        let order = [
            TimeFrame::Min(5),
            TimeFrame::Hour(4),
            TimeFrame::Day,
            TimeFrame::Week,
            TimeFrame::Month,
        ];
        assert!(order.is_sorted_by_key(|timeframe| timeframe.minutes()));
    }

    #[test]
    fn invalid_forms_are_errors() {
        for text in [
            "",
            "m",
            "0m",
            "0h",
            "05m",
            "+5m",
            "-5m",
            "1x",
            "2d",
            "2w",
            "2mo",
            "1M",
            " 1m",
            "99999999999m",
        ] {
            assert!(text.parse::<TimeFrame>().is_err(), "{text:?}");
        }
    }
}
