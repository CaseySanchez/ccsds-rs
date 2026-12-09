pub mod encapsulated_data_field;
pub mod encapsulated_data_field_mut;

/// CCSDS 133.1-B-3 - 4.1.1 General
pub const ENCAPSULATED_DATA_FIELD_MINIMUM_LENGTH: u64 = 1;

/// CCSDS 133.1-B-3 - 4.1.1 General
pub const ENCAPSULATED_DATA_FIELD_MAXIMUM_LENGTH: u64 = 4_294_967_287;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncapsulatedDataFieldError {
    InvalidLength,
}

/// CCSDS 133.1-B-3 - 4.1.3 Encapsulated Data Field
pub(crate) fn validate_encapsulated_data_field(buffer: &[u8]) -> Result<(), EncapsulatedDataFieldError> {
    if !(ENCAPSULATED_DATA_FIELD_MINIMUM_LENGTH..=ENCAPSULATED_DATA_FIELD_MAXIMUM_LENGTH).contains(&(buffer.len() as u64)) {
        return Err(EncapsulatedDataFieldError::InvalidLength);
    }

    Ok(())
}
