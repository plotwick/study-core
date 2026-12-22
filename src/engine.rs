//! The interface between the script languages and their hosts.

use std::sync::Arc;

use crate::bar::BarSeries;
use crate::diagnostic::Diagnostic;
use crate::input::{InputDecl, InputValues};
use crate::study::StudyOutput;
use crate::timeframe::TimeFrame;

/// The bars that a script needs. `None` means the symbol or the time frame of the chart.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SeriesRequest {
    pub symbol: Option<String>,
    pub timeframe: Option<TimeFrame>,
}

/// The market data for one run of a script.
pub trait DataContext {
    /// The bars of the chart.
    fn primary(&self) -> &BarSeries;
    /// The bars for a request, or `None` if the host did not load them.
    fn series(&self, req: &SeriesRequest) -> Option<&BarSeries>;
    /// The smallest price step of the chart symbol.
    fn tick_size(&self) -> f64;
}

/// The market data for one run of a script, after the host loaded all of it.
#[derive(Debug, Clone)]
pub struct LoadedData {
    primary: Arc<BarSeries>,
    others: Vec<(SeriesRequest, BarSeries)>,
}

impl LoadedData {
    /// `others` has the bars for each request that the host can supply.
    pub fn new(primary: Arc<BarSeries>, others: Vec<(SeriesRequest, BarSeries)>) -> Self {
        Self { primary, others }
    }
}

impl DataContext for LoadedData {
    fn primary(&self) -> &BarSeries {
        &self.primary
    }

    fn series(&self, req: &SeriesRequest) -> Option<&BarSeries> {
        let mut others = self.others.iter();
        let (_, series) = others.find(|(request, _)| request == req)?;
        Some(series)
    }

    fn tick_size(&self) -> f64 {
        0.01
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    ThinkScript,
    Pine,
}

/// Finds the source of studies that a script refers to.
pub trait StudyLibrary {
    fn source(&self, study_name: &str) -> Option<String>;
}

#[derive(Clone, Copy)]
pub struct CompileOptions<'a> {
    /// The name of the study in the output.
    pub name: &'a str,
    pub library: Option<&'a dyn StudyLibrary>,
}

pub trait ScriptEngine {
    fn language(&self) -> Language;
    /// Compiles a script. The error list has at least one Error diagnostic.
    fn compile(
        &self,
        source: &str,
        opts: &CompileOptions,
    ) -> Result<Box<dyn CompiledScript>, Vec<Diagnostic>>;
}

/// A script that is ready to run on any bars.
pub trait CompiledScript: Send {
    fn inputs(&self) -> &[InputDecl];
    /// The bars that the host must load before `run`, other than the bars of the chart.
    fn data_requests(&self, inputs: &InputValues) -> Vec<SeriesRequest>;
    fn run(
        &self,
        ctx: &dyn DataContext,
        inputs: &InputValues,
    ) -> Result<StudyOutput, Vec<Diagnostic>>;
}
