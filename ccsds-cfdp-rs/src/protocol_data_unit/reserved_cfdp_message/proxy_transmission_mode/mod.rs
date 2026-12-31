pub mod proxy_transmission_mode;
pub mod proxy_transmission_mode_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProxyTransmissionModeError {
    InvalidLength,
    InvalidSpare,
}

pub const PROXY_TRANSMISSION_MODE_LENGTH: usize = 1;
