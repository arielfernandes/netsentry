use std::time::Instant;

use crate::shared::{Bandwidth, ByteCount};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct InterfaceCounters {
    pub rx: ByteCount,
    pub tx: ByteCount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrafficSample {
    pub counters: InterfaceCounters,
    pub taken_at: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TrafficRate {
    pub rx: Bandwidth,
    pub tx: Bandwidth,
}

impl TrafficRate {
    pub fn between(previous: &TrafficSample, current: &TrafficSample) -> Option<Self> {
        let elapsed = current.taken_at.checked_duration_since(previous.taken_at)?;
        if elapsed.is_zero() {
            return None;
        }
        Some(Self {
            rx: Bandwidth::from_delta(
                current.counters.rx.saturating_sub(previous.counters.rx),
                elapsed,
            ),
            tx: Bandwidth::from_delta(
                current.counters.tx.saturating_sub(previous.counters.tx),
                elapsed,
            ),
        })
    }

    pub fn total(&self) -> Bandwidth {
        Bandwidth::from_bytes_per_second(self.rx.bytes_per_second() + self.tx.bytes_per_second())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn rate_between_samples() {
        let t0 = Instant::now();
        let a = TrafficSample {
            counters: InterfaceCounters {
                rx: ByteCount::new(1_000),
                tx: ByteCount::new(0),
            },
            taken_at: t0,
        };
        let b = TrafficSample {
            counters: InterfaceCounters {
                rx: ByteCount::new(3_000),
                tx: ByteCount::new(500),
            },
            taken_at: t0 + Duration::from_secs(1),
        };
        let rate = TrafficRate::between(&a, &b).unwrap();
        assert_eq!(rate.rx.bytes_per_second(), 2_000.0);
        assert_eq!(rate.tx.bytes_per_second(), 500.0);
    }
}
