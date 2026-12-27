//! Price bars.

use crate::timeframe::TimeFrame;

/// One price bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bar {
    /// UTC epoch milliseconds of the bar open.
    pub time: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
    /// The average price of the trades in the bar, by volume. `None` if the provider does not send
    /// it. A typical price such as (high + low + close) / 3 is not this value.
    pub vwap: Option<f64>,
}

impl Bar {
    /// The average price of this bar and the next one together. Call it before a change of the
    /// volume.
    ///
    /// A bar with no volume has no effect. If a bar has a volume and no average price, the result is
    /// `None`, because the average of only one part is wrong.
    pub fn joined_vwap(&self, next: &Bar) -> Option<f64> {
        if next.volume <= 0.0 {
            return self.vwap;
        }
        if self.volume <= 0.0 {
            return next.vwap;
        }
        let total = self.volume + next.volume;
        Some((self.vwap? * self.volume + next.vwap? * next.volume) / total)
    }
}

/// The bars of one symbol at one time frame, oldest bar first.
#[derive(Debug, Clone, PartialEq)]
pub struct BarSeries {
    pub symbol: String,
    pub timeframe: TimeFrame,
    pub bars: Vec<Bar>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_joined_average_price_uses_the_volume() {
        let bar = |volume, vwap| Bar {
            time: 0,
            open: 1.0,
            high: 1.0,
            low: 1.0,
            close: 1.0,
            volume,
            vwap,
        };
        let joined = |a: Bar, b: Bar| a.joined_vwap(&b);
        // (10 * 100 + 13 * 200) / 300 = 12
        let (first, second) = (bar(100.0, Some(10.0)), bar(200.0, Some(13.0)));
        assert_eq!(joined(first, second), Some(12.0));
        // A bar with no volume has no effect.
        assert_eq!(joined(first, bar(0.0, None)), Some(10.0));
        assert_eq!(joined(bar(0.0, None), second), Some(13.0));
        // One part is not known.
        assert_eq!(joined(first, bar(200.0, None)), None);
        assert_eq!(joined(bar(100.0, None), second), None);
    }
}
