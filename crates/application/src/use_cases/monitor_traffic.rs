use std::collections::HashMap;
use std::time::Instant;

use netsentry_domain::traffic::{InterfaceName, TrafficHistory, TrafficRate, TrafficSample};

use crate::AppError;
use crate::dto::{InterfaceTraffic, TrafficSnapshot};
use crate::ports::TrafficSource;

pub struct MonitorTraffic<S: TrafficSource> {
    source: S,
    history_size: usize,
    ignored: Vec<String>,
    state: HashMap<InterfaceName, InterfaceState>,
}

struct InterfaceState {
    last: TrafficSample,
    history: TrafficHistory,
}

impl<S: TrafficSource> MonitorTraffic<S> {
    pub fn new(source: S, history_size: usize) -> Self {
        Self {
            source,
            history_size,
            ignored: Vec::new(),
            state: HashMap::new(),
        }
    }

    pub fn ignoring(mut self, interfaces: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.ignored = interfaces.into_iter().map(Into::into).collect();
        self
    }

    pub fn tick(&mut self, now: Instant) -> Result<TrafficSnapshot, AppError> {
        let readings = self.source.read_counters()?;
        let mut interfaces = Vec::with_capacity(readings.len());

        for (name, counters) in readings {
            if self.ignored.iter().any(|i| i == name.as_str()) {
                continue;
            }
            let sample = TrafficSample {
                counters,
                taken_at: now,
            };
            let entry = self
                .state
                .entry(name.clone())
                .or_insert_with(|| InterfaceState {
                    last: sample,
                    history: TrafficHistory::with_capacity(self.history_size),
                });
            if let Some(rate) = TrafficRate::between(&entry.last, &sample) {
                entry.history.push(rate);
            }
            entry.last = sample;

            interfaces.push(InterfaceTraffic {
                name,
                current: entry.history.latest(),
                total_rx: counters.rx,
                total_tx: counters.tx,
                peak_rx: entry.history.peak_rx(),
                peak_tx: entry.history.peak_tx(),
                history: entry.history.iter().copied().collect(),
            });
        }

        interfaces.sort_by(|a, b| {
            b.current
                .total()
                .partial_cmp(&a.current.total())
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.name.cmp(&b.name))
        });
        Ok(TrafficSnapshot { interfaces })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use netsentry_domain::shared::ByteCount;
    use netsentry_domain::traffic::InterfaceCounters;
    use std::cell::Cell;
    use std::time::Duration;

    struct FakeSource {
        rx: Cell<u64>,
    }

    impl TrafficSource for FakeSource {
        fn read_counters(&self) -> Result<Vec<(InterfaceName, InterfaceCounters)>, AppError> {
            self.rx.set(self.rx.get() + 1000);
            let counters = InterfaceCounters {
                rx: ByteCount::new(self.rx.get()),
                tx: ByteCount::ZERO,
            };
            Ok(vec![
                (InterfaceName::new("eth0")?, counters),
                (InterfaceName::new("lo")?, counters),
            ])
        }
    }

    #[test]
    fn computes_rates_across_ticks_and_ignores_interfaces() {
        let mut uc = MonitorTraffic::new(FakeSource { rx: Cell::new(0) }, 10).ignoring(["lo"]);
        let t0 = Instant::now();

        let first = uc.tick(t0).unwrap();
        assert_eq!(first.interfaces.len(), 1);
        assert!(first.interfaces[0].history.is_empty());

        let second = uc.tick(t0 + Duration::from_secs(1)).unwrap();
        let eth0 = &second.interfaces[0];
        assert_eq!(eth0.name.as_str(), "eth0");
        assert_eq!(eth0.current.rx.bytes_per_second(), 1000.0);
        assert_eq!(eth0.history.len(), 1);
    }
}
