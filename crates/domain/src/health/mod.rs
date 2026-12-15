use std::net::IpAddr;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LatencySample {
    pub target: IpAddr,
    pub round_trip: Option<Duration>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LinkQuality {
    pub avg_latency: Duration,
    pub jitter: Duration,
    pub packet_loss_pct: f64,
}

impl LinkQuality {
    pub fn from_samples(samples: &[LatencySample]) -> Self {
        if samples.is_empty() {
            return Self::default();
        }
        let rtts: Vec<Duration> = samples.iter().filter_map(|s| s.round_trip).collect();
        let loss = 100.0 * (samples.len() - rtts.len()) as f64 / samples.len() as f64;
        if rtts.is_empty() {
            return Self {
                packet_loss_pct: loss,
                ..Self::default()
            };
        }
        let avg = rtts.iter().sum::<Duration>() / rtts.len() as u32;
        let jitter = if rtts.len() > 1 {
            rtts.windows(2)
                .map(|w| w[0].abs_diff(w[1]))
                .sum::<Duration>()
                / (rtts.len() - 1) as u32
        } else {
            Duration::ZERO
        };
        Self {
            avg_latency: avg,
            jitter,
            packet_loss_pct: loss,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn computes_loss_avg_and_jitter() {
        let ip = IpAddr::V4(Ipv4Addr::LOCALHOST);
        let ms = |v| Some(Duration::from_millis(v));
        let samples = [
            LatencySample {
                target: ip,
                round_trip: ms(10),
            },
            LatencySample {
                target: ip,
                round_trip: ms(20),
            },
            LatencySample {
                target: ip,
                round_trip: None,
            },
            LatencySample {
                target: ip,
                round_trip: ms(30),
            },
        ];
        let q = LinkQuality::from_samples(&samples);
        assert_eq!(q.packet_loss_pct, 25.0);
        assert_eq!(q.avg_latency, Duration::from_millis(20));
        assert_eq!(q.jitter, Duration::from_millis(10));
    }
}
