use std::fmt;

use netsentry_domain::shared::DomainError;

#[derive(Debug)]
pub enum AppError {
    Domain(DomainError),
    Port { port: &'static str, message: String },
}

impl AppError {
    pub fn port(port: &'static str, message: impl fmt::Display) -> Self {
        Self::Port {
            port,
            message: message.to_string(),
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Domain(e) => write!(f, "domain error: {e}"),
            Self::Port { port, message } => write!(f, "{port}: {message}"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<DomainError> for AppError {
    fn from(e: DomainError) -> Self {
        Self::Domain(e)
    }
}
