use std::fs;
use std::net::{IpAddr, Ipv4Addr};
use std::path::Path;

use netsentry_application::AppError;
use netsentry_application::ports::GatewaySource;

const RTF_GATEWAY: u32 = 0x0002;

pub struct ProcfsGatewaySource {
    route_path: String,
}

impl Default for ProcfsGatewaySource {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcfsGatewaySource {
    pub fn new() -> Self {
        Self {
            route_path: "/proc/net/route".into(),
        }
    }

    #[cfg(test)]
    fn with_path(path: impl Into<String>) -> Self {
        Self {
            route_path: path.into(),
        }
    }
}

impl GatewaySource for ProcfsGatewaySource {
    fn default_gateway(&self) -> Result<Option<IpAddr>, AppError> {
        let content = fs::read_to_string(Path::new(&self.route_path))
            .map_err(|e| AppError::port("gateway_source", e))?;
        Ok(content.lines().skip(1).find_map(parse_default_route))
    }
}

fn parse_default_route(line: &str) -> Option<IpAddr> {
    let mut fields = line.split_whitespace();
    let _iface = fields.next()?;
    let destination = fields.next()?;
    let gateway_hex = fields.next()?;
    let flags = u32::from_str_radix(fields.next()?, 16).ok()?;

    if destination != "00000000" || flags & RTF_GATEWAY == 0 {
        return None;
    }
    let raw = u32::from_str_radix(gateway_hex, 16).ok()?;
    if raw == 0 {
        return None;
    }
    Some(IpAddr::V4(Ipv4Addr::from(raw.swap_bytes())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_default_gateway() {
        let line = "wlp2s0\t00000000\t0100A8C0\t0003\t0\t0\t600\t00000000\t0\t0\t0";
        assert_eq!(
            parse_default_route(line),
            Some(IpAddr::V4(Ipv4Addr::new(192, 168, 0, 1)))
        );
    }

    #[test]
    fn ignores_non_default_routes() {
        let line = "wlp2s0\t0000A8C0\t00000000\t0001\t0\t0\t600\t00FFFFFF\t0\t0\t0";
        assert_eq!(parse_default_route(line), None);
    }

    #[test]
    fn reads_gateway_from_fixture() {
        let dir = std::env::temp_dir().join(format!("netsentry_route_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("route");
        fs::write(
            &path,
            "Iface\tDestination\tGateway\tFlags\tRefCnt\tUse\tMetric\tMask\tMTU\tWindow\tIRTT\n\
             wlp2s0\t0000A8C0\t00000000\t0001\t0\t0\t600\t00FFFFFF\t0\t0\t0\n\
             wlp2s0\t00000000\t0100A8C0\t0003\t0\t0\t600\t00000000\t0\t0\t0\n",
        )
        .unwrap();

        let source = ProcfsGatewaySource::with_path(path.to_string_lossy().into_owned());
        assert_eq!(
            source.default_gateway().unwrap(),
            Some(IpAddr::V4(Ipv4Addr::new(192, 168, 0, 1)))
        );

        fs::remove_dir_all(&dir).ok();
    }
}
