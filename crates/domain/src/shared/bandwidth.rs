use std::fmt;
use std::time::Duration;

use super::ByteCount;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct Bandwidth(f64);

impl Bandwidth {
    pub const ZERO: Self = Self(0.0);

    pub fn from_bytes_per_second(bps: f64) -> Self {
        Self(bps.max(0.0))
    }

    pub fn from_delta(bytes: ByteCount, elapsed: Duration) -> Self {
        let secs = elapsed.as_secs_f64();
        if secs <= f64::EPSILON {
            return Self::ZERO;
        }
        Self::from_bytes_per_second(bytes.as_u64() as f64 / secs)
    }

    pub fn bytes_per_second(self) -> f64 {
        self.0
    }

    pub fn bits_per_second(self) -> f64 {
        self.0 * 8.0
    }
}

impl fmt::Display for Bandwidth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const UNITS: [&str; 4] = ["bps", "Kbps", "Mbps", "Gbps"];
        let mut value = self.bits_per_second();
        let mut unit = 0;
        while value >= 1000.0 && unit < UNITS.len() - 1 {
            value /= 1000.0;
            unit += 1;
        }
        write!(f, "{value:.1} {}", UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_rate_from_delta() {
        let bw = Bandwidth::from_delta(ByteCount::new(1_000_000), Duration::from_secs(2));
        assert_eq!(bw.bytes_per_second(), 500_000.0);
        assert_eq!(bw.to_string(), "4.0 Mbps");
    }

    #[test]
    fn zero_elapsed_is_zero_rate() {
        assert_eq!(
            Bandwidth::from_delta(ByteCount::new(10), Duration::ZERO),
            Bandwidth::ZERO
        );
    }
}
