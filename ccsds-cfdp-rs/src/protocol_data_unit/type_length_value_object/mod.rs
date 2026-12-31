pub mod type_length_value_object;
pub mod type_length_value_object_mut;
pub mod type_length_value_objects;
pub mod type_length_value_objects_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeLengthValueObjectError {
    InvalidLength,
    LengthMismatch,
}

pub const TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH: usize = 2;
pub const TYPE_LENGTH_VALUE_OBJECT_MAXIMUM_LENGTH: usize = 257;
