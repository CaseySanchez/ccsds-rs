pub mod entity_identifier;
pub mod entity_identifier_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityIdentifierError {
    InvalidLength,
    InvalidValue,
}

pub const ENTITY_IDENTIFIER_MINIMUM_LENGTH: usize = 1;
pub const ENTITY_IDENTIFIER_MAXIMUM_LENGTH: usize = 8;
