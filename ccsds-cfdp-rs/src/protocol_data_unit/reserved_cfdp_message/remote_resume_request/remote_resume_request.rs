pub use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_request::RemoteResumeRequestError;

use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_request::REMOTE_RESUME_REQUEST_MAXIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_request::REMOTE_RESUME_REQUEST_MINIMUM_LENGTH;
use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number::TransactionSequenceNumber;

/// CCSDS 727.0-B-5 - 6.6.3.2 Remote Resume Request
pub struct RemoteResumeRequest<'a> {
    buffer: &'a [u8],
}

impl<'a> RemoteResumeRequest<'a> {
    /// CCSDS 727.0-B-5 - 6.6.3.2 Remote Resume Request
    pub fn new(buffer: &'a [u8]) -> Result<Self, RemoteResumeRequestError> {
        if buffer.len() < REMOTE_RESUME_REQUEST_MINIMUM_LENGTH || buffer.len() > REMOTE_RESUME_REQUEST_MAXIMUM_LENGTH {
            return Err(RemoteResumeRequestError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.6.3.2 Remote Resume Request
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.6.3.2 Remote Resume Request
    pub fn validate(&self) -> Result<(), RemoteResumeRequestError> {
        if self.reserved_for_future_use() != 0 {
            return Err(RemoteResumeRequestError::InvalidReservedForFutureUse);
        }

        if self.buffer.len() != 1 + usize::from(self.length_of_entity_identifier()) + usize::from(self.length_of_transaction_sequence_number()) {
            return Err(RemoteResumeRequestError::LengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.6.3.2 Remote Resume Request
    pub fn reserved_for_future_use(&self) -> u8 {
        let mut reserved_for_future_use = 0u8;

        reserved_for_future_use |= (self.buffer[0] & 0b1000_1000) >> 3;

        reserved_for_future_use
    }

    /// CCSDS 727.0-B-5 - 6.6.3.2 Remote Resume Request
    pub fn length_of_entity_identifier(&self) -> u8 {
        let mut length_of_entity_identifier = 0u8;

        length_of_entity_identifier |= (self.buffer[0] & 0b0111_0000) >> 4;

        length_of_entity_identifier + 1
    }

    /// CCSDS 727.0-B-5 - 6.6.3.2 Remote Resume Request
    pub fn length_of_transaction_sequence_number(&self) -> u8 {
        let mut length_of_transaction_sequence_number = 0u8;

        length_of_transaction_sequence_number |= self.buffer[0] & 0b0000_0111;

        length_of_transaction_sequence_number + 1
    }

    /// CCSDS 727.0-B-5 - 6.6.3.2 Remote Resume Request
    pub fn source_entity_identifier(&self) -> Result<EntityIdentifier<'a>, RemoteResumeRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());

        let source_entity_identifier_buffer = match self.buffer.get(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(RemoteResumeRequestError::InvalidLength),
        };

        match EntityIdentifier::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(RemoteResumeRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.6.3.2 Remote Resume Request
    pub fn transaction_sequence_number(&self) -> Result<TransactionSequenceNumber<'a>, RemoteResumeRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let transaction_sequence_number_buffer = match self.buffer.get(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(RemoteResumeRequestError::InvalidLength),
        };

        match TransactionSequenceNumber::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(RemoteResumeRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.6.3.2 Remote Resume Request
    pub fn into_source_entity_identifier(self) -> Result<EntityIdentifier<'a>, RemoteResumeRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());

        let source_entity_identifier_buffer = match self.buffer.get(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(RemoteResumeRequestError::InvalidLength),
        };

        match EntityIdentifier::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(RemoteResumeRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.6.3.2 Remote Resume Request
    pub fn into_transaction_sequence_number(self) -> Result<TransactionSequenceNumber<'a>, RemoteResumeRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let transaction_sequence_number_buffer = match self.buffer.get(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(RemoteResumeRequestError::InvalidLength),
        };

        match TransactionSequenceNumber::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(RemoteResumeRequestError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_request::RemoteResumeRequestError;
    use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_request::remote_resume_request::RemoteResumeRequest;

    const OCTETS: [u8; 4] = [0x01, 0x05, 0x01, 0x02];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let remote_resume_request = RemoteResumeRequest::new(&buffer).unwrap();

        assert_eq!(remote_resume_request.buffer(), &OCTETS);
        assert_eq!(remote_resume_request.reserved_for_future_use(), 0);
        assert_eq!(remote_resume_request.length_of_entity_identifier(), 1);
        assert_eq!(remote_resume_request.length_of_transaction_sequence_number(), 2);
        assert_eq!(remote_resume_request.source_entity_identifier().unwrap().value(), 5);
        assert_eq!(remote_resume_request.transaction_sequence_number().unwrap().value(), 0x0102);
        assert_eq!(remote_resume_request.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&[u8], RemoteResumeRequestError); 4] = [
            (&[0x81, 5, 1, 2], RemoteResumeRequestError::InvalidReservedForFutureUse),
            (&[0x09, 5, 1, 2], RemoteResumeRequestError::InvalidReservedForFutureUse),
            (&[0x00, 5, 1, 2], RemoteResumeRequestError::LengthMismatch),
            (&[0x77, 5, 1, 2], RemoteResumeRequestError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(RemoteResumeRequest::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(RemoteResumeRequest::new(&[0u8; 0]).err(), Some(RemoteResumeRequestError::InvalidLength));
        assert_eq!(RemoteResumeRequest::new(&[0u8; 2]).err(), Some(RemoteResumeRequestError::InvalidLength));
        assert_eq!(RemoteResumeRequest::new(&[0u8; 18]).err(), Some(RemoteResumeRequestError::InvalidLength));
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let buffer = OCTETS;
            let source_entity_identifier = RemoteResumeRequest::new(&buffer).unwrap().into_source_entity_identifier().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(source_entity_identifier.buffer(), RemoteResumeRequest::new(&expected_buffer).unwrap().source_entity_identifier().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let transaction_sequence_number = RemoteResumeRequest::new(&buffer).unwrap().into_transaction_sequence_number().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(transaction_sequence_number.buffer(), RemoteResumeRequest::new(&expected_buffer).unwrap().transaction_sequence_number().unwrap().buffer());
        }
    }
}
