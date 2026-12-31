pub use crate::protocol_data_unit::transaction_sequence_number::TransactionSequenceNumberError;

use crate::protocol_data_unit::transaction_sequence_number::TRANSACTION_SEQUENCE_NUMBER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::transaction_sequence_number::TRANSACTION_SEQUENCE_NUMBER_MINIMUM_LENGTH;

/// CCSDS 727.0-B-5 - 5.1.4 General
pub struct TransactionSequenceNumberMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TransactionSequenceNumberMut<'a> {
    /// CCSDS 727.0-B-5 - 5.1.4 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TransactionSequenceNumberError> {
        if buffer.len() < TRANSACTION_SEQUENCE_NUMBER_MINIMUM_LENGTH || buffer.len() > TRANSACTION_SEQUENCE_NUMBER_MAXIMUM_LENGTH {
            return Err(TransactionSequenceNumberError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.1.4 General
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.1.4 General
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_value(&mut self, value: u64) -> Result<(), TransactionSequenceNumberError> {
        let value_octets = value.to_be_bytes();
        let value_start = value_octets.len() - self.buffer.len();

        if value_octets[..value_start].iter().any(|octet| *octet != 0) {
            return Err(TransactionSequenceNumberError::InvalidValue);
        }

        self.buffer.copy_from_slice(&value_octets[value_start..]);

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.1.4 General
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::transaction_sequence_number::TransactionSequenceNumberError;
    use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number_mut::TransactionSequenceNumberMut;

    const OCTETS: [u8; 2] = [0x01, 0x02];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let transaction_sequence_number = TransactionSequenceNumberMut::new(&mut buffer).unwrap();

        assert_eq!(transaction_sequence_number.buffer(), &OCTETS);
        assert_eq!(transaction_sequence_number.value(), 0x0102);
    }

    #[test]
    fn reads_every_length() {
        assert_eq!(TransactionSequenceNumberMut::new(&mut [0xFF; 1]).unwrap().value(), 0xFF);
        assert_eq!(TransactionSequenceNumberMut::new(&mut [0xFF; 8]).unwrap().value(), u64::MAX);
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(TransactionSequenceNumberMut::new(&mut [0u8; 0]).err(), Some(TransactionSequenceNumberError::InvalidLength));
        assert_eq!(TransactionSequenceNumberMut::new(&mut [0u8; 9]).err(), Some(TransactionSequenceNumberError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 2];
        let mut transaction_sequence_number = TransactionSequenceNumberMut::new(&mut buffer).unwrap();

        transaction_sequence_number.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(transaction_sequence_number.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 2];
        let mut transaction_sequence_number = TransactionSequenceNumberMut::new(&mut buffer).unwrap();

        assert_eq!(transaction_sequence_number.set_value(0x1_0000), Err(TransactionSequenceNumberError::InvalidValue));
        assert_eq!(transaction_sequence_number.set_value(0x0102), Ok(()));
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_buffer_mut_outlives_view() {
        let mut buffer = OCTETS;
        let octets = TransactionSequenceNumberMut::new(&mut buffer).unwrap().into_buffer_mut();

        assert_eq!(octets, &OCTETS);
    }
}
