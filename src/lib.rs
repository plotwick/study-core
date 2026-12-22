//! Shared types for all Barscope crates. This crate has no dependencies.

pub mod bar;
pub mod color;
pub mod diagnostic;
pub mod timeframe;

pub use bar::{Bar, BarSeries};
pub use color::Color;
pub use diagnostic::{Diagnostic, DiagnosticCode, LineIndex, Severity, Span};
pub use timeframe::{ParseTimeFrameError, TimeFrame};
