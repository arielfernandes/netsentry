use netsentry_domain::process::{Process, ProcessId};

use crate::AppError;

pub trait ProcessResolver {
    fn resolve(&self, pid: ProcessId) -> Result<Option<Process>, AppError>;
}
