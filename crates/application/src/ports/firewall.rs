use std::net::IpAddr;

use crate::AppError;

pub trait Firewall {
    fn block_ip(&self, ip: IpAddr) -> Result<(), AppError>;
    fn unblock_ip(&self, ip: IpAddr) -> Result<(), AppError>;
}
