pub use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_request::RemoteSuspendRequestError;

use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_request::REMOTE_SUSPEND_REQUEST_MAXIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_request::REMOTE_SUSPEND_REQUEST_MINIMUM_LENGTH;
use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number::TransactionSequenceNumber;

/// CCSDS 727.0-B-5 - 6.5.3.2 Remote Suspend Request
pub struct RemoteSuspendRequest<'a> {
    buffer: &'a [u8],
}

impl<'a> RemoteSuspendRequest<'a> {
    /// CCSDS 727.0-B-5 - 6.5.3.2 Remote Suspend Request
    pub fn new(buffer: &'a [u8]) -> Result<Self, RemoteSuspendRequestError> {
        if buffer.len() < REMOTE_SUSPEND_REQUEST_MINIMUM_LENGTH || buffer.len() > REMOTE_SUSPEND_REQUEST_MAXIMUM_LENGTH {
            return Err(RemoteSuspendRequestError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.5.3.2 Remote Suspend Request
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.5.3.2 Remote Suspend Request
    pub fn validate(&self) -> Result<(), RemoteSuspendRequestError> {
        if self.reserved_for_future_use() != 0 {
            return Err(RemoteSuspendRequestError::InvalidReservedForFutureUse);
        }

        if self.buffer.len() != 1 + usize::from(self.length_of_entity_identifier()) + usize::from(self.length_of_transaction_sequence_number()) {
            return Err(RemoteSuspendRequestError::LengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.5.3.2 Remote Suspend Request
    pub fn reserved_for_future_use(&self) -> u8 {
        let mut reserved_for_future_use = 0u8;

        reserved_for_future_use |= (self.buffer[0] & 0b1000_1000) >> 3;

        reserved_for_future_use
    }

    /// CCSDS 727.0-B-5 - 6.5.3.2 Remote Suspend Request
    pub fn length_of_entity_identifier(&self) -> u8 {
        let mut length_of_entity_identifier = 0u8;

        length_of_entity_identifier |= (self.buffer[0] & 0b0111_0000) >> 4;

        length_of_entity_identifier + 1
    }

    /// CCSDS 727.0-B-5 - 6.5.3.2 Remote Suspend Request
    pub fn length_of_transaction_sequence_number(&self) -> u8 {
        let mut length_of_transaction_sequence_number = 0u8;

        length_of_transaction_sequence_number |= self.buffer[0] & 0b0000_0111;

        length_of_transaction_sequence_number + 1
    }

    /// CCSDS 727.0-B-5 - 6.5.3.2 Remote Suspend Request
    pub fn source_entity_identifier(&self) -> Result<EntityIdentifier<'a>, RemoteSuspendRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());

        let source_entity_identifier_buffer = match self.buffer.get(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(RemoteSuspendRequestError::InvalidLength),
        };

        match EntityIdentifier::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(RemoteSuspendRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.5.3.2 Remote Suspend Request
    pub fn transaction_sequence_number(&self) -> Result<TransactionSequenceNumber<'a>, RemoteSuspendRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let transaction_sequence_number_buffer = match self.buffer.get(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(RemoteSuspendRequestError::InvalidLength),
        };

        match TransactionSequenceNumber::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(RemoteSuspendRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.5.3.2 Remote Suspend Request
    pub fn into_source_entity_identifier(self) -> Result<EntityIdentifier<'a>, RemoteSuspendRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());

        let source_entity_identifier_buffer = match self.buffer.get(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(RemoteSuspendRequestError::InvalidLength),
        };

        match EntityIdentifier::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(RemoteSuspendRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.5.3.2 Remote Suspend Request
    pub fn into_transaction_sequence_number(self) -> Result<TransactionSequenceNumber<'a>, RemoteSuspendRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let transaction_sequence_number_buffer = match self.buffer.get(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(RemoteSuspendRequestError::InvalidLength),
        };

        match TransactionSequenceNumber::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(RemoteSuspendRequestError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_request::RemoteSuspendRequestError;
    use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_request::remote_suspend_request::RemoteSuspendRequest;

    const OCTETS: [u8; 4] = [0x01, 0x05, 0x01, 0x02];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let remote_suspend_request = RemoteSuspendRequest::new(&buffer).unwrap();

        assert_eq!(remote_suspend_request.buffer(), &OCTETS);
        assert_eq!(remote_suspend_request.reserved_for_future_use(), 0);
        assert_eq!(remote_suspend_request.length_of_entity_identifier(), 1);
        assert_eq!(remote_suspend_request.length_of_transaction_sequence_number(), 2);
        assert_eq!(remote_suspend_request.source_entity_identifier().unwrap().value(), 5);
        assert_eq!(remote_suspend_request.transaction_sequence_number().unwrap().value(), 0x0102);
        assert_eq!(remote_suspend_request.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&[u8], RemoteSuspendRequestError); 4] = [
            (&[0x81, 5, 1, 2], RemoteSuspendRequestError::InvalidReservedForFutureUse),
            (&[0x09, 5, 1, 2], RemoteSuspendRequestError::InvalidReservedForFutureUse),
            (&[0x00, 5, 1, 2], RemoteSuspendRequestError::LengthMismatch),
            (&[0x77, 5, 1, 2], RemoteSuspendRequestError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(RemoteSuspendRequest::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(RemoteSuspendRequest::new(&[0u8; 0]).err(), Some(RemoteSuspendRequestError::InvalidLength));
        assert_eq!(RemoteSuspendRequest::new(&[0u8; 2]).err(), Some(RemoteSuspendRequestError::InvalidLength));
        assert_eq!(RemoteSuspendRequest::new(&[0u8; 18]).err(), Some(RemoteSuspendRequestError::InvalidLength));
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let buffer = OCTETS;
            let source_entity_identifier = RemoteSuspendRequest::new(&buffer).unwrap().into_source_entity_identifier().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(source_entity_identifier.buffer(), RemoteSuspendRequest::new(&expected_buffer).unwrap().source_entity_identifier().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let transaction_sequence_number = RemoteSuspendRequest::new(&buffer).unwrap().into_transaction_sequence_number().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(transaction_sequence_number.buffer(), RemoteSuspendRequest::new(&expected_buffer).unwrap().transaction_sequence_number().unwrap().buffer());
        }
    }
}
