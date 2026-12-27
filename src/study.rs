//! The output of a study. The chart draws it.

use crate::color::Color;
use crate::draw_object::DrawObject;

/// How the chart draws the values of a plot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlotStyle {
    #[default]
    Line,
    StepLine,
    StepLineDiamond,
    Histogram,
    SquaredHistogram,
    Points,
    Squares,
    Triangles,
    Dashes,
    Horizontal,
    ArrowUp,
    ArrowDown,
    BooleanPoints,
    BooleanArrowUp,
    BooleanArrowDown,
    BooleanWedgeUp,
    BooleanWedgeDown,
    LineVsPoints,
    LineVsSquares,
    LineVsTriangles,
    ValuesAbove,
    ValuesBelow,
}

/// The dash pattern of a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CurveStyle {
    #[default]
    Firm,
    LongDash,
    MediumDash,
    ShortDash,
    Points,
}

/// The part of the chart that shows a study.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Pane {
    /// On the price bars.
    #[default]
    Upper,
    /// In its own pane below the price bars.
    Lower,
    /// On the volume bars.
    Volume,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LabelLocation {
    #[default]
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FontSize {
    #[default]
    Small,
    Medium,
    Large,
}

/// One line of a study.
#[derive(Debug, Clone, PartialEq)]
pub struct Plot {
    pub name: String,
    /// One value for each bar. NaN means no value.
    pub values: Vec<f64>,
    pub style: PlotStyle,
    pub curve: CurveStyle,
    /// From 1 to 5.
    pub line_weight: u8,
    pub color: Color,
    /// Empty if the plot has no per-bar colors. If not, one entry for each bar, and `None` means
    /// `color`.
    pub bar_colors: Vec<Option<Color>>,
    pub hidden: bool,
    pub hide_title: bool,
    pub hide_bubble: bool,
}

/// The filled area between two lines.
#[derive(Debug, Clone, PartialEq)]
pub struct Cloud {
    pub upper: Vec<f64>,
    pub lower: Vec<f64>,
    /// The color where `upper` is more than `lower`.
    pub color_above: Color,
    /// Optional segment colors, indexed by the right endpoint.
    pub bar_colors: Vec<Option<Color>>,
    /// The color where `upper` is less than `lower`.
    pub color_below: Color,
    pub border: bool,
}

/// A text box in a corner of the chart.
#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub text: String,
    pub color: Color,
    pub location: LabelLocation,
    pub size: FontSize,
}

/// A text bubble at a bar and a price.
#[derive(Debug, Clone, PartialEq)]
pub struct Bubble {
    pub bar: usize,
    pub price: f64,
    pub text: String,
    pub color: Color,
    /// True if the bubble is above the price.
    pub up: bool,
}

/// A vertical line at a bar.
#[derive(Debug, Clone, PartialEq)]
pub struct VerticalLine {
    pub bar: usize,
    pub text: String,
    pub color: Color,
    pub curve: CurveStyle,
}

/// The visible parts of one custom candle. An absent color hides just that part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Candle {
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub body: Option<Color>,
    pub wick: Option<Color>,
    pub border: Option<Color>,
}

impl Candle {
    /// A missing price suppresses the whole candle. The extreme prices set the range.
    pub fn new(
        prices: [f64; 4],
        body: Option<Color>,
        wick: Option<Color>,
        border: Option<Color>,
    ) -> Option<Self> {
        let [open, high, low, close] = prices;
        if !prices.iter().all(|v| v.is_finite()) {
            return None;
        }
        Some(Self {
            open,
            close,
            high: high.max(low).max(open).max(close),
            low: high.min(low).min(open).min(close),
            body,
            wick,
            border,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CandleSeries {
    pub name: String,
    pub ohlc: bool,
    pub bars: Vec<Option<Candle>>,
}

/// An anchored grid of labels. Cells are in row order. The host sizes them to the text.
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub position: String,
    pub columns: usize,
    pub rows: usize,
    pub cells: Vec<Option<TableCell>>,
    pub background: Option<Color>,
    pub frame: Option<Color>,
    pub frame_width: u8,
    pub border: Option<Color>,
    pub border_width: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TableCell {
    pub text: String,
    pub text_color: Option<Color>,
    pub background: Option<Color>,
    pub size: FontSize,
    pub align: String,
}

/// All that a study gives to the chart.
///
/// Make it from `StudyOutput::default()` and then set the fields, because later versions add
/// fields.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StudyOutput {
    pub name: String,
    pub pane: Pane,
    /// Candidates for this update only. Historical runs always leave this empty.
    pub alerts: Vec<crate::Alert>,
    pub plots: Vec<Plot>,
    pub candles: Vec<CandleSeries>,
    pub tables: Vec<Table>,
    pub clouds: Vec<Cloud>,
    pub labels: Vec<Label>,
    pub bubbles: Vec<Bubble>,
    pub vertical_lines: Vec<VerticalLine>,
    /// In paint order.
    pub objects: Vec<DrawObject>,
    /// The color of each price bar. Empty if the study does not color the price bars.
    pub price_colors: Vec<Option<Color>>,
    /// The background color at each bar. Empty if the study does not color the background.
    pub background_colors: Vec<Option<Color>>,
    /// True if the study hides the price bars.
    pub hide_price: bool,
}
