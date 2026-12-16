use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use netsentry_application::AppError;
use netsentry_application::marks::DeviceMark;
use netsentry_domain::device::TrustLevel;
use netsentry_domain::shared::MacAddress;
use serde::{Deserialize, Serialize};

const PORT: &str = "known-device-store";

#[derive(Serialize, Deserialize)]
struct Record {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    alias: Option<String>,
    trust: String,
}

pub struct JsonKnownDeviceStore {
    path: PathBuf,
}

impl JsonKnownDeviceStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> HashMap<MacAddress, DeviceMark> {
        let mut marks = HashMap::new();
        let Ok(text) = fs::read_to_string(&self.path) else {
            return marks;
        };
        let records: HashMap<String, Record> = match serde_json::from_str(&text) {
            Ok(records) => records,
            Err(_) => return marks,
        };
        for (mac, record) in records {
            if let Ok(mac) = mac.parse::<MacAddress>() {
                marks.insert(
                    mac,
                    DeviceMark {
                        alias: record.alias,
                        trust: trust_from(&record.trust),
                    },
                );
            }
        }
        marks
    }

    pub fn save(&self, marks: &HashMap<MacAddress, DeviceMark>) -> Result<(), AppError> {
        let records: HashMap<String, Record> = marks
            .iter()
            .filter(|(_, mark)| mark.trust != TrustLevel::Unknown || mark.alias.is_some())
            .map(|(mac, mark)| {
                (
                    mac.to_string(),
                    Record {
                        alias: mark.alias.clone(),
                        trust: trust_to(mark.trust).to_string(),
                    },
                )
            })
            .collect();

        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|e| AppError::port(PORT, e))?;
        }
        let text = serde_json::to_string_pretty(&records).map_err(|e| AppError::port(PORT, e))?;
        fs::write(&self.path, text).map_err(|e| AppError::port(PORT, e))?;
        Ok(())
    }
}

fn trust_from(value: &str) -> TrustLevel {
    match value {
        "trusted" => TrustLevel::Trusted,
        "blocked" => TrustLevel::Blocked,
        _ => TrustLevel::Unknown,
    }
}

fn trust_to(trust: TrustLevel) -> &'static str {
    match trust {
        TrustLevel::Trusted => "trusted",
        TrustLevel::Blocked => "blocked",
        TrustLevel::Unknown => "unknown",
    }
}
