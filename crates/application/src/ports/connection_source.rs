use netsentry_domain::connection::Connection;

use crate::AppError;

pub trait ConnectionSource {
    fn list_connections(&self) -> Result<Vec<Connection>, AppError>;
}
