pub use crate::protocol_data_unit::reserved_cfdp_message::originating_transaction_identifier::OriginatingTransactionIdentifierError;

use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::entity_identifier::entity_identifier_mut::EntityIdentifierMut;
use crate::protocol_data_unit::reserved_cfdp_message::originating_transaction_identifier::ORIGINATING_TRANSACTION_IDENTIFIER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::originating_transaction_identifier::ORIGINATING_TRANSACTION_IDENTIFIER_MINIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_response::LENGTH_OF_ENTITY_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_response::LENGTH_OF_ENTITY_IDENTIFIER_MINIMUM;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_response::LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MAXIMUM;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_response::LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MINIMUM;
use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number::TransactionSequenceNumber;
use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number_mut::TransactionSequenceNumberMut;

/// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
pub struct OriginatingTransactionIdentifierMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> OriginatingTransactionIdentifierMut<'a> {
    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, OriginatingTransactionIdentifierError> {
        if buffer.len() < ORIGINATING_TRANSACTION_IDENTIFIER_MINIMUM_LENGTH || buffer.len() > ORIGINATING_TRANSACTION_IDENTIFIER_MAXIMUM_LENGTH {
            return Err(OriginatingTransactionIdentifierError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn validate(&self) -> Result<(), OriginatingTransactionIdentifierError> {
        if self.reserved_for_future_use() != 0 {
            return Err(OriginatingTransactionIdentifierError::InvalidReservedForFutureUse);
        }

        if self.buffer.len() != 1 + usize::from(self.length_of_entity_identifier()) + usize::from(self.length_of_transaction_sequence_number()) {
            return Err(OriginatingTransactionIdentifierError::LengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn reserved_for_future_use(&self) -> u8 {
        let mut reserved_for_future_use = 0u8;

        reserved_for_future_use |= (self.buffer[0] & 0b1000_1000) >> 3;

        reserved_for_future_use
    }

    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn length_of_entity_identifier(&self) -> u8 {
        let mut length_of_entity_identifier = 0u8;

        length_of_entity_identifier |= (self.buffer[0] & 0b0111_0000) >> 4;

        length_of_entity_identifier + 1
    }

    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn set_length_of_entity_identifier(&mut self, length_of_entity_identifier: u8) -> Result<(), OriginatingTransactionIdentifierError> {
        if !(LENGTH_OF_ENTITY_IDENTIFIER_MINIMUM..=LENGTH_OF_ENTITY_IDENTIFIER_MAXIMUM).contains(&length_of_entity_identifier) {
            return Err(OriginatingTransactionIdentifierError::InvalidLengthOfEntityIdentifier);
        }

        self.buffer[0] = (self.buffer[0] & 0b1000_1111) | ((length_of_entity_identifier - 1) << 4);

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn length_of_transaction_sequence_number(&self) -> u8 {
        let mut length_of_transaction_sequence_number = 0u8;

        length_of_transaction_sequence_number |= self.buffer[0] & 0b0000_0111;

        length_of_transaction_sequence_number + 1
    }

    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn set_length_of_transaction_sequence_number(&mut self, length_of_transaction_sequence_number: u8) -> Result<(), OriginatingTransactionIdentifierError> {
        if !(LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MINIMUM..=LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MAXIMUM).contains(&length_of_transaction_sequence_number) {
            return Err(OriginatingTransactionIdentifierError::InvalidLengthOfTransactionSequenceNumber);
        }

        self.buffer[0] = (self.buffer[0] & 0b1111_1000) | (length_of_transaction_sequence_number - 1);

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn source_entity_identifier(&self) -> Result<EntityIdentifier<'_>, OriginatingTransactionIdentifierError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());

        let source_entity_identifier_buffer = match self.buffer.get(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(OriginatingTransactionIdentifierError::InvalidLength),
        };

        match EntityIdentifier::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(OriginatingTransactionIdentifierError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn source_entity_identifier_mut(&mut self) -> Result<EntityIdentifierMut<'_>, OriginatingTransactionIdentifierError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());

        let source_entity_identifier_buffer = match self.buffer.get_mut(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(OriginatingTransactionIdentifierError::InvalidLength),
        };

        match EntityIdentifierMut::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(OriginatingTransactionIdentifierError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn transaction_sequence_number(&self) -> Result<TransactionSequenceNumber<'_>, OriginatingTransactionIdentifierError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let transaction_sequence_number_buffer = match self.buffer.get(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(OriginatingTransactionIdentifierError::InvalidLength),
        };

        match TransactionSequenceNumber::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(OriginatingTransactionIdentifierError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn transaction_sequence_number_mut(&mut self) -> Result<TransactionSequenceNumberMut<'_>, OriginatingTransactionIdentifierError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let transaction_sequence_number_buffer = match self.buffer.get_mut(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(OriginatingTransactionIdentifierError::InvalidLength),
        };

        match TransactionSequenceNumberMut::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(OriginatingTransactionIdentifierError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn into_source_entity_identifier_mut(self) -> Result<EntityIdentifierMut<'a>, OriginatingTransactionIdentifierError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());

        let buffer = self.buffer;

        let source_entity_identifier_buffer = match buffer.get_mut(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(OriginatingTransactionIdentifierError::InvalidLength),
        };

        match EntityIdentifierMut::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(OriginatingTransactionIdentifierError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn into_transaction_sequence_number_mut(self) -> Result<TransactionSequenceNumberMut<'a>, OriginatingTransactionIdentifierError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let buffer = self.buffer;

        let transaction_sequence_number_buffer = match buffer.get_mut(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(OriginatingTransactionIdentifierError::InvalidLength),
        };

        match TransactionSequenceNumberMut::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(OriginatingTransactionIdentifierError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::reserved_cfdp_message::originating_transaction_identifier::OriginatingTransactionIdentifierError;
    use crate::protocol_data_unit::reserved_cfdp_message::originating_transaction_identifier::originating_transaction_identifier_mut::OriginatingTransactionIdentifierMut;

    const OCTETS: [u8; 4] = [0x01, 0x05, 0x01, 0x02];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let originating_transaction_identifier = OriginatingTransactionIdentifierMut::new(&mut buffer).unwrap();

        assert_eq!(originating_transaction_identifier.buffer(), &OCTETS);
        assert_eq!(originating_transaction_identifier.reserved_for_future_use(), 0);
        assert_eq!(originating_transaction_identifier.length_of_entity_identifier(), 1);
        assert_eq!(originating_transaction_identifier.length_of_transaction_sequence_number(), 2);
        assert_eq!(originating_transaction_identifier.source_entity_identifier().unwrap().value(), 5);
        assert_eq!(originating_transaction_identifier.transaction_sequence_number().unwrap().value(), 0x0102);
        assert_eq!(originating_transaction_identifier.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&mut [u8], OriginatingTransactionIdentifierError); 4] = [
            (&mut [0x81, 5, 1, 2], OriginatingTransactionIdentifierError::InvalidReservedForFutureUse),
            (&mut [0x09, 5, 1, 2], OriginatingTransactionIdentifierError::InvalidReservedForFutureUse),
            (&mut [0x00, 5, 1, 2], OriginatingTransactionIdentifierError::LengthMismatch),
            (&mut [0x77, 5, 1, 2], OriginatingTransactionIdentifierError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(OriginatingTransactionIdentifierMut::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(OriginatingTransactionIdentifierMut::new(&mut [0u8; 0]).err(), Some(OriginatingTransactionIdentifierError::InvalidLength));
        assert_eq!(OriginatingTransactionIdentifierMut::new(&mut [0u8; 2]).err(), Some(OriginatingTransactionIdentifierError::InvalidLength));
        assert_eq!(OriginatingTransactionIdentifierMut::new(&mut [0u8; 18]).err(), Some(OriginatingTransactionIdentifierError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 4];
        let mut originating_transaction_identifier = OriginatingTransactionIdentifierMut::new(&mut buffer).unwrap();

        originating_transaction_identifier.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(originating_transaction_identifier.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 4];
        let mut originating_transaction_identifier = OriginatingTransactionIdentifierMut::new(&mut buffer).unwrap();

        assert_eq!(originating_transaction_identifier.set_length_of_entity_identifier(0), Err(OriginatingTransactionIdentifierError::InvalidLengthOfEntityIdentifier));
        assert_eq!(originating_transaction_identifier.set_length_of_entity_identifier(1), Ok(()));
        assert_eq!(originating_transaction_identifier.set_length_of_transaction_sequence_number(9), Err(OriginatingTransactionIdentifierError::InvalidLengthOfTransactionSequenceNumber));
        assert_eq!(originating_transaction_identifier.set_length_of_transaction_sequence_number(2), Ok(()));
        assert_eq!(originating_transaction_identifier.source_entity_identifier_mut().unwrap().set_value(5), Ok(()));
        assert_eq!(originating_transaction_identifier.transaction_sequence_number_mut().unwrap().set_value(0x0102), Ok(()));
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let mut buffer = OCTETS;
            let source_entity_identifier = OriginatingTransactionIdentifierMut::new(&mut buffer).unwrap().into_source_entity_identifier_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(source_entity_identifier.buffer(), OriginatingTransactionIdentifierMut::new(&mut expected_buffer).unwrap().source_entity_identifier().unwrap().buffer());
        }

        {
            let mut buffer = OCTETS;
            let transaction_sequence_number = OriginatingTransactionIdentifierMut::new(&mut buffer).unwrap().into_transaction_sequence_number_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(transaction_sequence_number.buffer(), OriginatingTransactionIdentifierMut::new(&mut expected_buffer).unwrap().transaction_sequence_number().unwrap().buffer());
        }
    }
}
