//! The lines, labels, and boxes that a script draws at bars or at times.

use crate::{Color, CurveStyle, FontSize};

/// A horizontal position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XCoord {
    /// The index of a bar. It can be before the first bar or after the last bar.
    BarIndex(i64),
    /// UTC epoch milliseconds.
    Time(i64),
}

/// The sides where an object continues to the edge of the pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Extend {
    #[default]
    None,
    Left,
    Right,
    Both,
}

/// The vertical position of a label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum YLoc {
    /// At its `y` value.
    #[default]
    Price,
    /// Above the high of its bar. The `y` value has no effect.
    AboveBar,
    /// Below the low of its bar. The `y` value has no effect.
    BelowBar,
}

/// The shape of a label. The point of a label is its `x` and `y` position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LabelStyle {
    /// A box below the point, with a pointer up to it.
    LabelUp,
    /// A box above the point, with a pointer down to it.
    #[default]
    LabelDown,
    /// A box at the right side of the point, with a pointer to the left.
    LabelLeft,
    /// A box at the left side of the point, with a pointer to the right.
    LabelRight,
    /// A box with its center at the point.
    LabelCenter,
    /// A text with no shape.
    TextOnly,
    Circle,
    Square,
    Diamond,
    TriangleUp,
    TriangleDown,
    ArrowUp,
    ArrowDown,
}

/// One object. A color with an alpha of 0 does not show.
#[derive(Debug, Clone, PartialEq)]
pub enum DrawObject {
    Line {
        x1: XCoord,
        y1: f64,
        x2: XCoord,
        y2: f64,
        /// `Right` continues the line after its second point, and `Left` before its first point.
        extend: Extend,
        color: Color,
        curve: CurveStyle,
        /// In pixels.
        width: u8,
    },
    Label {
        x: XCoord,
        y: f64,
        yloc: YLoc,
        /// It can have more than one line.
        text: String,
        color: Color,
        text_color: Color,
        style: LabelStyle,
        size: FontSize,
    },
    Box {
        left: XCoord,
        top: f64,
        right: XCoord,
        bottom: f64,
        extend: Extend,
        border_color: Color,
        /// In pixels.
        border_width: u8,
        border_curve: CurveStyle,
        bg_color: Color,
        /// It can have more than one line.
        text: String,
        text_color: Color,
    },
}
