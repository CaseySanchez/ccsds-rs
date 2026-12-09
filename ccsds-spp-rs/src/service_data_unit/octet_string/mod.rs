pub mod octet_string;
pub mod octet_string_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OctetStringError {
    InvalidLength,
}

pub const OCTET_STRING_MINIMUM_LENGTH: usize = 1;
pub const OCTET_STRING_MAXIMUM_LENGTH: usize = 65536;
