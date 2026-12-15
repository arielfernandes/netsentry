use netsentry_domain::device::Device;

use crate::AppError;

pub trait DeviceScanner {
    fn scan(&self) -> Result<Vec<Device>, AppError>;
}
