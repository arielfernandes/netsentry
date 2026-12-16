use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use netsentry_domain::device::TrustLevel;
use netsentry_domain::shared::MacAddress;

#[derive(Debug, Clone, Default)]
pub struct DeviceMark {
    pub alias: Option<String>,
    pub trust: TrustLevel,
}

pub type DeviceMarks = Arc<Mutex<HashMap<MacAddress, DeviceMark>>>;
