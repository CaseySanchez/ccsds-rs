pub mod data_unit;
pub mod data_unit_mut;

/// CCSDS 133.1-B-3 - 3.2.1 Data Unit
pub const DATA_UNIT_MAXIMUM_LENGTH: u64 = 4_294_967_287;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataUnitError {
    InvalidLength,
}

/// CCSDS 133.1-B-3 - 3.2.1 Data Unit
pub(crate) fn validate_data_unit(buffer: &[u8]) -> Result<(), DataUnitError> {
    if buffer.len() as u64 > DATA_UNIT_MAXIMUM_LENGTH {
        return Err(DataUnitError::InvalidLength);
    }

    Ok(())
}
