use std::net::IpAddr;
use std::time::Duration;

use crate::AppError;

pub trait PortScanner {
    fn scan(&self, ip: IpAddr, ports: &[u16], timeout: Duration) -> Result<Vec<u16>, AppError>;
}
