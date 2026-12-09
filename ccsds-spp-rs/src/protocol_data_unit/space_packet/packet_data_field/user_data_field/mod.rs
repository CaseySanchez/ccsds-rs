pub mod user_data_field;
pub mod user_data_field_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserDataFieldError {
    InvalidLength,
}
