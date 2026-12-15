use std::collections::VecDeque;

use super::TrafficRate;
use crate::shared::Bandwidth;

#[derive(Debug, Clone)]
pub struct TrafficHistory {
    capacity: usize,
    rates: VecDeque<TrafficRate>,
}

impl TrafficHistory {
    pub fn with_capacity(capacity: usize) -> Self {
        let capacity = capacity.max(1);
        Self {
            capacity,
            rates: VecDeque::with_capacity(capacity),
        }
    }

    pub fn push(&mut self, rate: TrafficRate) {
        if self.rates.len() == self.capacity {
            self.rates.pop_front();
        }
        self.rates.push_back(rate);
    }

    pub fn iter(&self) -> impl Iterator<Item = &TrafficRate> {
        self.rates.iter()
    }

    pub fn latest(&self) -> TrafficRate {
        self.rates.back().copied().unwrap_or_default()
    }

    pub fn peak_rx(&self) -> Bandwidth {
        self.rates
            .iter()
            .map(|r| r.rx)
            .fold(Bandwidth::ZERO, max_bw)
    }

    pub fn peak_tx(&self) -> Bandwidth {
        self.rates
            .iter()
            .map(|r| r.tx)
            .fold(Bandwidth::ZERO, max_bw)
    }

    pub fn len(&self) -> usize {
        self.rates.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rates.is_empty()
    }
}

fn max_bw(a: Bandwidth, b: Bandwidth) -> Bandwidth {
    if b > a { b } else { a }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rate(rx: f64) -> TrafficRate {
        TrafficRate {
            rx: Bandwidth::from_bytes_per_second(rx),
            tx: Bandwidth::ZERO,
        }
    }

    #[test]
    fn evicts_oldest_when_full() {
        let mut h = TrafficHistory::with_capacity(2);
        h.push(rate(1.0));
        h.push(rate(5.0));
        h.push(rate(3.0));
        assert_eq!(h.len(), 2);
        assert_eq!(h.peak_rx().bytes_per_second(), 5.0);
        assert_eq!(h.latest().rx.bytes_per_second(), 3.0);
    }
}
