//! Live alert candidates and delivery rules shared by script hosts.

use crate::Span;
use std::collections::HashSet;

/// The host applies this rule across successive updates of one loaded study.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertFrequency {
    Once,
    /// Once per call site, for independent named conditions.
    OncePerBar,
    /// The first matching call in this study, shared by Pine alert() calls.
    FirstPerBar,
    OnClose,
    EveryTick,
    EveryCall,
}

/// An alert produced by the newest live bar. The span identifies the call site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alert {
    pub span: Span,
    pub frequency: AlertFrequency,
    pub title: String,
    pub message: String,
    pub sound: Option<String>,
}

impl Alert {
    /// Bound the work and memory of an alert inside a loop.
    pub const MAX_PER_UPDATE: usize = 64;
}

/// Keep one per loaded study. Pass candidates from the primary feed only.
#[derive(Default)]
pub struct AlertTracker {
    once: HashSet<u32>,
    per_bar: HashSet<u32>,
    first_sent: bool,
    per_tick: HashSet<u32>,
    bar: Option<i64>,
    sequence: Option<u64>,
}

impl AlertTracker {
    pub fn accept(&mut self, alert: &Alert, time: i64, tick: crate::LiveBar) -> bool {
        if self.bar.is_some_and(|bar| time < bar) {
            return false;
        }
        if self.bar != Some(time) {
            self.bar = Some(time);
            self.per_bar.clear();
            self.first_sent = false;
            self.sequence = None;
        }
        if self.sequence != Some(tick.sequence) {
            self.sequence = Some(tick.sequence);
            self.per_tick.clear();
        }
        let site = alert.span.start;
        match alert.frequency {
            AlertFrequency::Once => self.once.insert(site),
            AlertFrequency::OncePerBar => self.per_bar.insert(site),
            AlertFrequency::FirstPerBar => !std::mem::replace(&mut self.first_sent, true),
            AlertFrequency::OnClose => tick.confirmed && self.per_bar.insert(site),
            AlertFrequency::EveryTick => self.per_tick.insert(site),
            AlertFrequency::EveryCall => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LiveBar;

    #[test]
    fn a_tracker_resets_each_limit_at_the_right_boundary() {
        use AlertFrequency::*;
        let mut tracker = AlertTracker::default();
        let mut accept = |frequency, time, sequence, confirmed| {
            let event = Alert {
                span: Span::new(4, 9),
                frequency,
                title: String::new(),
                message: String::new(),
                sound: None,
            };
            tracker.accept(
                &event,
                time,
                LiveBar {
                    first: sequence == 1,
                    sequence,
                    confirmed,
                },
            )
        };
        assert!(accept(Once, 100, 1, false));
        assert!(accept(EveryTick, 100, 1, false));
        assert!(!accept(EveryTick, 100, 1, false));
        assert!(accept(EveryTick, 100, 2, false));
        assert!(!accept(OnClose, 100, 2, false));
        assert!(accept(OnClose, 100, 3, true));
        assert!(!accept(OnClose, 100, 4, true));
        assert!(accept(OnClose, 200, 5, true));
        assert!(!accept(Once, 200, 5, true));
        assert!(!accept(EveryCall, 100, 6, true));
    }
}
