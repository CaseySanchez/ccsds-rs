pub mod time_code_field;
pub mod time_code_field_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeCodeFieldError {
    InvalidLength,
}
