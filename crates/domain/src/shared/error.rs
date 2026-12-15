use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    InvalidMacAddress(String),
    InvalidInterfaceName(String),
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMacAddress(v) => write!(f, "invalid MAC address: {v:?}"),
            Self::InvalidInterfaceName(v) => write!(f, "invalid interface name: {v:?}"),
        }
    }
}

impl std::error::Error for DomainError {}
