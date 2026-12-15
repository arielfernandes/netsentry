use std::net::IpAddr;

use crate::AppError;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GeoLocation {
    pub country_code: Option<String>,
    pub city: Option<String>,
    pub asn_org: Option<String>,
}

pub trait GeoResolver {
    fn locate(&self, ip: IpAddr) -> Result<Option<GeoLocation>, AppError>;
}
