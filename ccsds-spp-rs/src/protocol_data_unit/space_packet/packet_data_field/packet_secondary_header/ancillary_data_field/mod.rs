pub mod ancillary_data_field;
pub mod ancillary_data_field_mut;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AncillaryDataFieldError {
    InvalidLength,
}
