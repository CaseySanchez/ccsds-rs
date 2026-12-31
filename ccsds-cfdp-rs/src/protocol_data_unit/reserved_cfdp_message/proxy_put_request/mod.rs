pub mod proxy_put_request;
pub mod proxy_put_request_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProxyPutRequestError {
    InvalidLength,
    LengthMismatch,
}

pub const PROXY_PUT_REQUEST_MINIMUM_LENGTH: usize = 3;
pub const PROXY_PUT_REQUEST_MAXIMUM_LENGTH: usize = 250;
