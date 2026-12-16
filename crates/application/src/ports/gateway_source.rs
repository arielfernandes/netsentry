use std::net::IpAddr;

use crate::AppError;

pub trait GatewaySource {
    fn default_gateway(&self) -> Result<Option<IpAddr>, AppError>;
}
