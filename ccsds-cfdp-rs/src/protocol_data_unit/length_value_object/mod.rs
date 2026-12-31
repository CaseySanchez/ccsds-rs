pub mod length_value_object;
pub mod length_value_object_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthValueObjectError {
    InvalidLength,
    LengthMismatch,
}

pub const LENGTH_VALUE_OBJECT_MINIMUM_LENGTH: usize = 1;
pub const LENGTH_VALUE_OBJECT_MAXIMUM_LENGTH: usize = 256;
