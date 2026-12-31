pub use crate::protocol_data_unit::transaction_sequence_number::TransactionSequenceNumberError;

use crate::protocol_data_unit::transaction_sequence_number::TRANSACTION_SEQUENCE_NUMBER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::transaction_sequence_number::TRANSACTION_SEQUENCE_NUMBER_MINIMUM_LENGTH;

/// CCSDS 727.0-B-5 - 5.1.4 General
pub struct TransactionSequenceNumber<'a> {
    buffer: &'a [u8],
}

impl<'a> TransactionSequenceNumber<'a> {
    /// CCSDS 727.0-B-5 - 5.1.4 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, TransactionSequenceNumberError> {
        if buffer.len() < TRANSACTION_SEQUENCE_NUMBER_MINIMUM_LENGTH || buffer.len() > TRANSACTION_SEQUENCE_NUMBER_MAXIMUM_LENGTH {
            return Err(TransactionSequenceNumberError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.1.4 General
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.1.4 General
    pub fn value(&self) -> u64 {
        let mut value = 0u64;

        for octet in self.buffer.iter() {
            value <<= 8;
            value |= u64::from(*octet);
        }

        value
    }

    /// CCSDS 727.0-B-5 - 5.1.4 General
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::transaction_sequence_number::TransactionSequenceNumberError;
    use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number::TransactionSequenceNumber;

    const OCTETS: [u8; 2] = [0x01, 0x02];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let transaction_sequence_number = TransactionSequenceNumber::new(&buffer).unwrap();

        assert_eq!(transaction_sequence_number.buffer(), &OCTETS);
        assert_eq!(transaction_sequence_number.value(), 0x0102);
    }

    #[test]
    fn reads_every_length() {
        assert_eq!(TransactionSequenceNumber::new(&[0xFF; 1]).unwrap().value(), 0xFF);
        assert_eq!(TransactionSequenceNumber::new(&[0xFF; 8]).unwrap().value(), u64::MAX);
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(TransactionSequenceNumber::new(&[0u8; 0]).err(), Some(TransactionSequenceNumberError::InvalidLength));
        assert_eq!(TransactionSequenceNumber::new(&[0u8; 9]).err(), Some(TransactionSequenceNumberError::InvalidLength));
    }

    #[test]
    fn into_buffer_outlives_view() {
        let buffer = OCTETS;
        let octets = TransactionSequenceNumber::new(&buffer).unwrap().into_buffer();

        assert_eq!(octets, &OCTETS);
    }
}
