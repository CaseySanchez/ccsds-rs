pub mod proxy_closure_request;
pub mod proxy_closure_request_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProxyClosureRequestError {
    InvalidLength,
    InvalidSpare,
}

pub const PROXY_CLOSURE_REQUEST_LENGTH: usize = 1;
