//! The shared types of the script engines and their hosts: bars, inputs, diagnostics, and study
//! output. It has no dependencies, so any project can use it.

pub mod alert;
pub mod bar;
pub mod color;
pub mod csv;
pub mod diagnostic;
pub mod draw_object;
pub mod engine;
pub mod highlight;
pub mod input;
pub mod study;
pub mod timeframe;

pub use alert::{Alert, AlertFrequency, AlertTracker};
pub use bar::{Bar, BarSeries};
pub use color::Color;
pub use csv::{detect_timeframe, read_bars_csv, write_bars_csv};
pub use diagnostic::{Diagnostic, DiagnosticCode, LineIndex, Severity, Span};
pub use draw_object::{DrawObject, Extend, LabelStyle, XCoord, YLoc};
pub use engine::{
    CompileOptions, CompiledScript, DataContext, Language, LiveBar, LiveScript, LoadedData,
    ScriptEngine, SeriesRequest, StudyLibrary,
};
pub use highlight::{HighlightClass, HighlightSpan};
pub use input::{InputDecl, InputKind, InputValue, InputValues};
pub use study::{
    Bubble, Candle, CandleSeries, Cloud, CurveStyle, FontSize, Label, LabelLocation, Pane, Plot,
    PlotStyle, StudyOutput, Table, TableCell, VerticalLine,
};
pub use timeframe::{ParseTimeFrameError, TimeFrame};
