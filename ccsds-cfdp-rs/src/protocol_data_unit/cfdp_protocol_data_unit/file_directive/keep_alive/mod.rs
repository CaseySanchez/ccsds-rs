pub mod keep_alive;
pub mod keep_alive_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeepAliveError {
    InvalidLength,
}
