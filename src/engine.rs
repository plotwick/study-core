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

/// State of the newest bar. Each tick of the same candle has a distinct sequence number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveBar {
    pub sequence: u64,
    pub first: bool,
    pub confirmed: bool,
}

/// The market data for one run of a script.
pub trait DataContext {
    /// The bars of the chart.
    fn primary(&self) -> &BarSeries;
    /// The bars for a request, or `None` if the host did not load them.
    fn series(&self, req: &SeriesRequest) -> Option<&BarSeries>;
    /// The smallest price step of the chart symbol.
    fn tick_size(&self) -> f64;
    /// Price increment for a secondary symbol, when known.
    fn series_tick_size(&self, _series: &BarSeries) -> f64 {
        self.tick_size()
    }
    /// IANA exchange time zone of the given series.
    fn exchange_zone(&self, _series: &BarSeries) -> &str {
        "America/New_York"
    }
    /// Historical batches have no live update.
    fn live_bar(&self) -> Option<LiveBar> {
        None
    }
}

/// The market data for one run of a script, after the host loaded all of it.
#[derive(Debug, Clone)]
pub struct LoadedData {
    primary: Arc<BarSeries>,
    live: Option<LiveBar>,
    instruments: std::collections::HashMap<String, (f64, String)>,
    others: Vec<(SeriesRequest, BarSeries)>,
}

impl LoadedData {
    /// `others` has the bars for each request that the host can supply.
    pub fn new(primary: Arc<BarSeries>, others: Vec<(SeriesRequest, BarSeries)>) -> Self {
        Self {
            primary,
            others,
            live: None,
            instruments: Default::default(),
        }
    }

    pub fn with_live_bar(mut self, live: Option<LiveBar>) -> Self {
        self.live = live;
        self
    }

    /// Register a price increment and an IANA zone without changing the bar data.
    pub fn set_instrument(
        &mut self,
        symbol: &str,
        tick: f64,
        zone: &str,
    ) -> Result<(), &'static str> {
        if !tick.is_finite() || tick <= 0.0 {
            return Err("the price increment must be positive");
        }
        if zone.is_empty() {
            return Err("the exchange time zone is empty");
        }
        self.instruments
            .insert(symbol.to_ascii_uppercase(), (tick, zone.to_owned()));
        Ok(())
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
        self.series_tick_size(&self.primary)
    }
    fn series_tick_size(&self, series: &BarSeries) -> f64 {
        self.instruments
            .get(&series.symbol.to_ascii_uppercase())
            .map_or(0.01, |(tick, _)| *tick)
    }
    fn exchange_zone(&self, series: &BarSeries) -> &str {
        self.instruments
            .get(&series.symbol.to_ascii_uppercase())
            .map_or("America/New_York", |(_, zone)| zone)
    }
    fn live_bar(&self) -> Option<LiveBar> {
        self.live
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
    /// A host must evaluate every live update for an alerting script.
    fn has_alerts(&self) -> bool {
        false
    }
    /// Nonfatal limitations, with their positions in the source.
    fn warnings(&self) -> &[Diagnostic] {
        &[]
    }
    /// A runner lives on the host's study thread. Create one per chart and input set.
    fn start_live(&self) -> Option<Box<dyn LiveScript>> {
        None
    }
    fn inputs(&self) -> &[InputDecl];
    /// The bars that the host must load before `run`, other than the bars of the chart.
    fn data_requests(&self, inputs: &InputValues) -> Vec<SeriesRequest>;
    fn run(
        &self,
        ctx: &dyn DataContext,
        inputs: &InputValues,
    ) -> Result<StudyOutput, Vec<Diagnostic>>;
}

/// A persistent evaluator for successive updates of a chart.
pub trait LiveScript {
    fn update(
        &mut self,
        data: &dyn DataContext,
        inputs: &InputValues,
    ) -> Result<StudyOutput, Vec<Diagnostic>>;
}
