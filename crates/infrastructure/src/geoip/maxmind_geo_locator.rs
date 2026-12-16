use std::net::IpAddr;
use std::path::Path;

use maxminddb::{Reader, geoip2};

pub struct MaxmindGeoLocator {
    reader: Option<Reader<Vec<u8>>>,
}

impl MaxmindGeoLocator {
    pub fn open(path: &Path) -> Self {
        let reader = Reader::open_readfile(path).ok();
        Self { reader }
    }

    pub fn is_loaded(&self) -> bool {
        self.reader.is_some()
    }

    pub fn country(&self, ip: IpAddr) -> Option<String> {
        if !is_global(ip) {
            return None;
        }
        let reader = self.reader.as_ref()?;
        let record: geoip2::Country = reader.lookup(ip).ok()?;
        record
            .country
            .and_then(|c| c.iso_code)
            .map(|code| code.to_string())
    }
}

fn is_global(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            !(v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_unspecified()
                || v4.is_multicast())
        }
        IpAddr::V6(v6) => !(v6.is_loopback() || v6.is_unspecified() || v6.is_multicast()),
    }
}
