#![no_std]

#[cfg(any(feature = "tokio-channel", feature = "tokio-udp"))]
extern crate std;

pub mod error_type;
pub mod deliver;
pub mod receive;
pub mod alarm;
pub mod select;
pub mod framing;
pub mod provider_error;

#[cfg(any(feature = "embassy-channel", feature = "embassy-udp"))]
pub mod embassy;

#[cfg(feature = "stream")]
pub mod stream;

#[cfg(any(feature = "tokio-channel", feature = "tokio-udp"))]
pub mod tokio;

#[cfg(any(test, feature = "test-support"))]
pub mod test_support;
