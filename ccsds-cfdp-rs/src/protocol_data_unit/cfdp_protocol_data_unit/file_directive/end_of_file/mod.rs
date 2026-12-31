pub mod end_of_file;
pub mod end_of_file_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndOfFileError {
    InvalidLength,
    InvalidSpare,
    InvalidFaultLocation,
    LengthMismatch,
}

pub const END_OF_FILE_FIXED_LENGTH: usize = 5;
