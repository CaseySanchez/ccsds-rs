pub mod proxy_put_response;
pub mod proxy_put_response_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProxyPutResponseError {
    InvalidLength,
    InvalidSpare,
}

pub const PROXY_PUT_RESPONSE_LENGTH: usize = 1;
