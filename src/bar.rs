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
}

/// The bars of one symbol at one time frame, oldest bar first.
#[derive(Debug, Clone, PartialEq)]
pub struct BarSeries {
    pub symbol: String,
    pub timeframe: TimeFrame,
    pub bars: Vec<Bar>,
}
