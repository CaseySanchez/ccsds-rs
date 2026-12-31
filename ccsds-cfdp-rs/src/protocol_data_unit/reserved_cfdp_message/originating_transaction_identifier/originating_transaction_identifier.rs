pub use crate::protocol_data_unit::reserved_cfdp_message::originating_transaction_identifier::OriginatingTransactionIdentifierError;

use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::reserved_cfdp_message::originating_transaction_identifier::ORIGINATING_TRANSACTION_IDENTIFIER_MAXIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::originating_transaction_identifier::ORIGINATING_TRANSACTION_IDENTIFIER_MINIMUM_LENGTH;
use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number::TransactionSequenceNumber;

/// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
pub struct OriginatingTransactionIdentifier<'a> {
    buffer: &'a [u8],
}

impl<'a> OriginatingTransactionIdentifier<'a> {
    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn new(buffer: &'a [u8]) -> Result<Self, OriginatingTransactionIdentifierError> {
        if buffer.len() < ORIGINATING_TRANSACTION_IDENTIFIER_MINIMUM_LENGTH || buffer.len() > ORIGINATING_TRANSACTION_IDENTIFIER_MAXIMUM_LENGTH {
            return Err(OriginatingTransactionIdentifierError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn buffer(&self) -> &'a [u8] {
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
    pub fn length_of_transaction_sequence_number(&self) -> u8 {
        let mut length_of_transaction_sequence_number = 0u8;

        length_of_transaction_sequence_number |= self.buffer[0] & 0b0000_0111;

        length_of_transaction_sequence_number + 1
    }

    /// CCSDS 727.0-B-5 - 6.1.5 Reserved CFDP Message Format
    pub fn source_entity_identifier(&self) -> Result<EntityIdentifier<'a>, OriginatingTransactionIdentifierError> {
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
    pub fn transaction_sequence_number(&self) -> Result<TransactionSequenceNumber<'a>, OriginatingTransactionIdentifierError> {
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
    pub fn into_source_entity_identifier(self) -> Result<EntityIdentifier<'a>, OriginatingTransactionIdentifierError> {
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
    pub fn into_transaction_sequence_number(self) -> Result<TransactionSequenceNumber<'a>, OriginatingTransactionIdentifierError> {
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
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::reserved_cfdp_message::originating_transaction_identifier::OriginatingTransactionIdentifierError;
    use crate::protocol_data_unit::reserved_cfdp_message::originating_transaction_identifier::originating_transaction_identifier::OriginatingTransactionIdentifier;

    const OCTETS: [u8; 4] = [0x01, 0x05, 0x01, 0x02];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let originating_transaction_identifier = OriginatingTransactionIdentifier::new(&buffer).unwrap();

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
        let cases: [(&[u8], OriginatingTransactionIdentifierError); 4] = [
            (&[0x81, 5, 1, 2], OriginatingTransactionIdentifierError::InvalidReservedForFutureUse),
            (&[0x09, 5, 1, 2], OriginatingTransactionIdentifierError::InvalidReservedForFutureUse),
            (&[0x00, 5, 1, 2], OriginatingTransactionIdentifierError::LengthMismatch),
            (&[0x77, 5, 1, 2], OriginatingTransactionIdentifierError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(OriginatingTransactionIdentifier::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(OriginatingTransactionIdentifier::new(&[0u8; 0]).err(), Some(OriginatingTransactionIdentifierError::InvalidLength));
        assert_eq!(OriginatingTransactionIdentifier::new(&[0u8; 2]).err(), Some(OriginatingTransactionIdentifierError::InvalidLength));
        assert_eq!(OriginatingTransactionIdentifier::new(&[0u8; 18]).err(), Some(OriginatingTransactionIdentifierError::InvalidLength));
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let buffer = OCTETS;
            let source_entity_identifier = OriginatingTransactionIdentifier::new(&buffer).unwrap().into_source_entity_identifier().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(source_entity_identifier.buffer(), OriginatingTransactionIdentifier::new(&expected_buffer).unwrap().source_entity_identifier().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let transaction_sequence_number = OriginatingTransactionIdentifier::new(&buffer).unwrap().into_transaction_sequence_number().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(transaction_sequence_number.buffer(), OriginatingTransactionIdentifier::new(&expected_buffer).unwrap().transaction_sequence_number().unwrap().buffer());
        }
    }
}
