//! Reads and writes bars as CSV.
//!
//! The header is `time,open,high,low,close,volume`, `time` is UTC epoch milliseconds, and each
//! line is one bar. The header can have the column `vwap` at the end. An empty value in this column
//! means that the bar has no average price.

use std::fmt::Write as _;
use std::path::Path;

use crate::bar::{Bar, BarSeries};
use crate::timeframe::TimeFrame;

const HEADER: &str = "time,open,high,low,close,volume";
const HEADER_WITH_VWAP: &str = "time,open,high,low,close,volume,vwap";

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// Reads a bar file. An error names the file and, for a bad line, the line number.
///
/// The file has no symbol and no time frame. The symbol is the file name without its extension,
/// and the time frame comes from the bar times.
pub fn read_bars_csv(path: &Path) -> Result<BarSeries, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let bars = parse_bars(&text)
        .map_err(|(line, message)| format!("{}: line {line}: {message}", path.display()))?;
    let symbol = path.file_stem().unwrap_or_default();
    Ok(BarSeries {
        symbol: symbol.to_string_lossy().into_owned(),
        timeframe: detect_timeframe(&bars),
        bars,
    })
}

/// Writes a bar file. [`read_bars_csv`] gives the same bars back.
pub fn write_bars_csv(path: &Path, series: &BarSeries) -> Result<(), String> {
    let has_vwap = series.bars.iter().any(|bar| bar.vwap.is_some());
    let header = if has_vwap { HEADER_WITH_VWAP } else { HEADER };
    let mut text = format!("{header}\n");
    for bar in &series.bars {
        write!(text, "{}", bar.time).expect("a write to a string cannot fail");
        for price in [bar.open, bar.high, bar.low, bar.close] {
            text.push(',');
            text.push_str(&fixed(price, 2));
        }
        text.push(',');
        text.push_str(&fixed(bar.volume, 0));
        if has_vwap {
            text.push(',');
            text.extend(bar.vwap.map(|price| fixed(price, 2)));
        }
        text.push('\n');
    }
    std::fs::write(path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// The value with `decimals` decimals, or with more if that form loses a part of the value.
fn fixed(value: f64, decimals: usize) -> String {
    let short = format!("{value:.decimals$}");
    if short.parse() == Ok(value) {
        short
    } else {
        value.to_string()
    }
}

/// Parses the text of a bar file. An error has a 1-based line number.
fn parse_bars(text: &str) -> Result<Vec<Bar>, (usize, String)> {
    let mut lines = text.lines();
    let has_vwap = match lines.next().map(str::trim_end) {
        Some(HEADER) => false,
        Some(HEADER_WITH_VWAP) => true,
        _ => return Err((1, format!("expected the header '{HEADER}'"))),
    };
    let mut bars: Vec<Bar> = Vec::new();
    for (index, line) in lines.enumerate() {
        let bar = parse_bar(line, has_vwap).map_err(|message| (index + 2, message))?;
        if bars.last().is_some_and(|last| last.time >= bar.time) {
            let message = "the time is not after the time of the line before".to_string();
            return Err((index + 2, message));
        }
        bars.push(bar);
    }
    Ok(bars)
}

fn parse_bar(line: &str, has_vwap: bool) -> Result<Bar, String> {
    let fields: Vec<&str> = line.trim_end().split(',').collect();
    let count = if has_vwap { 7 } else { 6 };
    let (&[time, open, high, low, close, volume], true) = (
        fields.first_chunk::<6>().unwrap_or(&[""; 6]),
        fields.len() == count,
    ) else {
        return Err(format!(
            "expected {count} fields but found {}",
            fields.len()
        ));
    };
    let number = |text: &str| match text.parse::<f64>() {
        Ok(value) if value.is_finite() => Ok(value),
        _ => Err(format!("'{text}' is not a number")),
    };
    Ok(Bar {
        time: time
            .parse()
            .map_err(|_| format!("'{time}' is not a time in epoch milliseconds"))?,
        open: number(open)?,
        high: number(high)?,
        low: number(low)?,
        close: number(close)?,
        volume: number(volume)?,
        vwap: match fields.get(6) {
            None | Some(&"") => None,
            Some(vwap) => Some(number(vwap)?),
        },
    })
}

/// The time frame that agrees with the smallest step between two bars.
///
/// A change of the clock makes one day 23 hours long, and a holiday makes one week shorter, so
/// the limits between the time frames are not exact.
pub fn detect_timeframe(bars: &[Bar]) -> TimeFrame {
    let steps = bars.windows(2).map(|pair| pair[1].time - pair[0].time);
    match steps.min() {
        None => TimeFrame::Day,
        Some(step) if step < 23 * HOUR => {
            if step % HOUR == 0 {
                TimeFrame::Hour((step / HOUR) as u32)
            } else {
                TimeFrame::Min((step / MINUTE).max(1) as u32)
            }
        }
        Some(step) if step < 5 * DAY => TimeFrame::Day,
        Some(step) if step < 27 * DAY => TimeFrame::Week,
        Some(_) => TimeFrame::Month,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(time: i64) -> Bar {
        Bar {
            time,
            open: 1.5,
            high: 2.0,
            low: 1.00125,
            close: 1.1,
            volume: 1000.0,
            vwap: None,
        }
    }

    #[test]
    fn a_written_file_gives_the_same_bars() {
        let name = format!("study-core-{}-round-trip.csv", std::process::id());
        let path = std::env::temp_dir().join(name);
        let series = BarSeries {
            symbol: path.file_stem().unwrap().to_str().unwrap().to_string(),
            timeframe: TimeFrame::Min(5),
            bars: vec![bar(0), bar(5 * MINUTE)],
        };
        write_bars_csv(&path, &series).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        let read = read_bars_csv(&path);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(read, Ok(series));
        assert!(text.contains("\n0,1.50,2.00,1.00125,1.10,1000\n"), "{text}");
    }

    #[test]
    fn a_file_can_have_an_average_price() {
        let name = format!("study-core-{}-vwap.csv", std::process::id());
        let path = std::env::temp_dir().join(name);
        let mut bars = vec![bar(0), bar(5 * MINUTE)];
        bars[1].vwap = Some(1.255);
        let series = BarSeries {
            symbol: path.file_stem().unwrap().to_str().unwrap().to_string(),
            timeframe: TimeFrame::Min(5),
            bars,
        };
        write_bars_csv(&path, &series).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        let read = read_bars_csv(&path);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(read, Ok(series));
        assert!(
            text.contains(",1000,\n") && text.ends_with(",1000,1.255\n"),
            "{text}"
        );
        let error = parse_bars(&format!("{HEADER_WITH_VWAP}\n1,1,1,1,1,1")).unwrap_err();
        assert_eq!(error, (2, "expected 7 fields but found 6".to_string()));
    }

    #[test]
    fn errors_have_the_line_number() {
        let error = |lines: &str| parse_bars(&format!("{HEADER}\n{lines}")).unwrap_err();
        assert_eq!(parse_bars("").unwrap_err().0, 1);
        assert_eq!(parse_bars("time,close\n").unwrap_err().0, 1);
        assert_eq!(error("1,1,1,1,1").0, 2);
        assert_eq!(error("1,1,1,1,1,1\nx,1,1,1,1,1").0, 3);
        assert_eq!(
            error("1,1,1,1,1,1\n2,1,1,one,1,1").1,
            "'one' is not a number"
        );
        assert_eq!(error("1,1,1,1,1,NaN").0, 2);
        assert_eq!(error("2,1,1,1,1,1\n2,1,1,1,1,1").0, 3);
    }

    #[test]
    fn a_file_with_windows_line_ends_is_valid() {
        let text = format!("{HEADER}\r\n1,1,1,1,1,1\r\n");
        assert_eq!(parse_bars(&text).unwrap().len(), 1);
    }

    #[test]
    fn the_bar_times_give_the_time_frame() {
        let detect = |times: &[i64]| {
            let bars: Vec<Bar> = times.iter().map(|&time| bar(time)).collect();
            detect_timeframe(&bars)
        };
        assert_eq!(detect(&[]), TimeFrame::Day);
        assert_eq!(
            detect(&[0, 18 * HOUR, 18 * HOUR + 5 * MINUTE]),
            TimeFrame::Min(5)
        );
        assert_eq!(detect(&[0, HOUR]), TimeFrame::Hour(1));
        assert_eq!(detect(&[0, 23 * HOUR, 23 * HOUR + 3 * DAY]), TimeFrame::Day);
        assert_eq!(detect(&[0, 6 * DAY, 13 * DAY]), TimeFrame::Week);
        assert_eq!(detect(&[0, 28 * DAY]), TimeFrame::Month);
    }
}
