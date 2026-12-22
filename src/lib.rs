//! Shared types for all Barscope crates. The only dependencies are for the calendar.

pub mod bar;
pub mod color;
pub mod csv;
pub mod diagnostic;
pub mod draw_object;
pub mod engine;
pub mod highlight;
pub mod input;
pub mod market;
pub mod session;
pub mod study;
pub mod timeframe;

pub use bar::{Bar, BarSeries};
pub use color::Color;
pub use csv::{detect_timeframe, read_bars_csv, write_bars_csv};
pub use diagnostic::{Diagnostic, DiagnosticCode, LineIndex, Severity, Span};
pub use draw_object::{DrawObject, Extend, LabelStyle, XCoord, YLoc};
pub use engine::{
    CompileOptions, CompiledScript, DataContext, Language, LoadedData, ScriptEngine, SeriesRequest,
    StudyLibrary,
};
pub use highlight::{HighlightClass, HighlightSpan};
pub use input::{InputDecl, InputKind, InputValue, InputValues};
pub use market::{BookLevel, BookMaker, OrderBook, Quote, Trade};
pub use study::{
    Bubble, Cloud, CurveStyle, FontSize, Label, LabelLocation, Pane, Plot, PlotStyle, StudyOutput,
    VerticalLine,
};
pub use timeframe::{ParseTimeFrameError, TimeFrame};
