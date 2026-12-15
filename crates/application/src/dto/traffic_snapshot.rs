use netsentry_domain::shared::{Bandwidth, ByteCount};
use netsentry_domain::traffic::{InterfaceName, TrafficRate};

#[derive(Debug, Clone, Default)]
pub struct TrafficSnapshot {
    pub interfaces: Vec<InterfaceTraffic>,
}

#[derive(Debug, Clone)]
pub struct InterfaceTraffic {
    pub name: InterfaceName,
    pub current: TrafficRate,
    pub total_rx: ByteCount,
    pub total_tx: ByteCount,
    pub peak_rx: Bandwidth,
    pub peak_tx: Bandwidth,
    pub history: Vec<TrafficRate>,
}
