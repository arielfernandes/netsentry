use netsentry_domain::traffic::{InterfaceCounters, InterfaceName};

use crate::AppError;

pub trait TrafficSource {
    fn read_counters(&self) -> Result<Vec<(InterfaceName, InterfaceCounters)>, AppError>;
}
