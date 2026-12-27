//! Diagnostics and source positions.

/// A range of byte offsets in the source. `end` is exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub const fn new(start: u32, end: u32) -> Self {
        Self { start, end }
    }

    /// The part of `source` that this span covers.
    pub fn text(self, source: &str) -> &str {
        &source[self.start as usize..self.end as usize]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticCode {
    Syntax,
    Semantic,
    Runtime,
    Unsupported,
}

/// One message about a position in a script.
#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: DiagnosticCode,
    pub message: String,
    pub span: Span,
    /// 1-based line of the span start.
    pub line: u32,
    /// 1-based column of the span start, in Unicode scalar values.
    pub column: u32,
}

impl Diagnostic {
    /// A valid script can contain a feature the host does not provide.
    pub fn unsupported_warning(feature: &str, span: Span, source: &str, lines: &LineIndex) -> Self {
        let message = format!("{feature} is not supported and has no effect");
        let mut note = Self::error(DiagnosticCode::Unsupported, message, span, source, lines);
        note.severity = Severity::Warning;
        note
    }

    /// Makes an error at `span`. `lines` must come from the same `source`.
    pub fn error(
        code: DiagnosticCode,
        message: impl Into<String>,
        span: Span,
        source: &str,
        lines: &LineIndex,
    ) -> Self {
        let (line, column) = lines.line_col(source, span.start);
        Self {
            severity: Severity::Error,
            code,
            message: message.into(),
            span,
            line,
            column,
        }
    }
}

/// Converts byte offsets to lines and columns.
///
/// A line ends at `\n`, at `\r\n` (one line end), or at a lone `\r`.
#[derive(Debug, Clone, PartialEq)]
pub struct LineIndex {
    /// The byte offset of each line start. The first entry is always 0.
    starts: Vec<u32>,
}

impl LineIndex {
    pub fn new(source: &str) -> Self {
        let bytes = source.as_bytes();
        let mut starts = vec![0];
        for (i, byte) in bytes.iter().enumerate() {
            let line_end = match byte {
                b'\n' => true,
                b'\r' => bytes.get(i + 1) != Some(&b'\n'),
                _ => false,
            };
            if line_end {
                starts.push(i as u32 + 1);
            }
        }
        Self { starts }
    }

    /// The 1-based line and column of a byte offset. A tab is one column.
    ///
    /// An offset after the end of the source gives the position of the end. An offset inside a
    /// character gives the position of that character.
    pub fn line_col(&self, source: &str, offset: u32) -> (u32, u32) {
        let offset = source.floor_char_boundary(offset as usize);
        let line = self
            .starts
            .partition_point(|&start| start as usize <= offset);
        let start = self.starts[line - 1] as usize;
        let column = source[start..offset].chars().count();
        (line as u32, column as u32 + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line_col(source: &str, offset: usize) -> (u32, u32) {
        LineIndex::new(source).line_col(source, offset as u32)
    }

    #[test]
    fn empty_source_starts_at_line_1_column_1() {
        assert_eq!(line_col("", 0), (1, 1));
        assert_eq!(line_col("", 10), (1, 1));
    }

    #[test]
    fn each_line_end_form_gives_the_same_positions() {
        for eol in ["\n", "\r\n", "\r"] {
            let source = format!("abc{eol}de{eol}{eol}f");
            let line_2 = 3 + eol.len();
            let line_4 = line_2 + 2 + 2 * eol.len();
            assert_eq!(line_col(&source, 0), (1, 1), "{eol:?}");
            assert_eq!(line_col(&source, 2), (1, 3), "{eol:?}");
            assert_eq!(line_col(&source, line_2), (2, 1), "{eol:?}");
            assert_eq!(line_col(&source, line_4), (4, 1), "{eol:?}");
            assert_eq!(line_col(&source, source.len()), (4, 2), "{eol:?}");
        }
    }

    #[test]
    fn a_column_counts_characters_and_not_bytes() {
        for eol in ["\n", "\r\n", "\r"] {
            // The first character has 2 bytes and the second has 3 bytes.
            let source = format!("é€x{eol}é€x");
            assert_eq!(line_col(&source, 2), (1, 2), "{eol:?}");
            assert_eq!(line_col(&source, 3), (1, 2), "{eol:?}");
            assert_eq!(line_col(&source, 5), (1, 3), "{eol:?}");
            let line_2 = 6 + eol.len();
            assert_eq!(line_col(&source, line_2 + 5), (2, 3), "{eol:?}");
        }
    }

    #[test]
    fn a_tab_is_one_column() {
        assert_eq!(line_col("\t\tx", 2), (1, 3));
    }
}
