pub mod protocol_data_unit_generation_procedure;

/// Returns the number of octets that `value` occupies as an unsigned binary integer.
pub(crate) fn minimum_length(value: u64) -> u8 {
    (value.checked_ilog2().unwrap_or(0) / 8) as u8 + 1
}
