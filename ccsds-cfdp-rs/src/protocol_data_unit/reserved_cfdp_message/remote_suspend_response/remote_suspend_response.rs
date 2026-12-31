pub use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_response::RemoteSuspendResponseError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_response::REMOTE_SUSPEND_RESPONSE_MAXIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_response::REMOTE_SUSPEND_RESPONSE_MINIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_response::SuspensionIndicator;
use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number::TransactionSequenceNumber;

/// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
pub struct RemoteSuspendResponse<'a> {
    buffer: &'a [u8],
}

impl<'a> RemoteSuspendResponse<'a> {
    /// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
    pub fn new(buffer: &'a [u8]) -> Result<Self, RemoteSuspendResponseError> {
        if buffer.len() < REMOTE_SUSPEND_RESPONSE_MINIMUM_LENGTH || buffer.len() > REMOTE_SUSPEND_RESPONSE_MAXIMUM_LENGTH {
            return Err(RemoteSuspendResponseError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
    pub fn validate(&self) -> Result<(), RemoteSuspendResponseError> {
        if self.spare_1() != 0 {
            return Err(RemoteSuspendResponseError::InvalidSpare);
        }

        if self.spare_2() != 0 {
            return Err(RemoteSuspendResponseError::InvalidSpare);
        }

        if self.buffer.len() != 2 + usize::from(self.length_of_entity_identifier()) + usize::from(self.length_of_transaction_sequence_number()) {
            return Err(RemoteSuspendResponseError::LengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
    pub fn suspension_indicator(&self) -> SuspensionIndicator {
        let mut suspension_indicator = 0u8;

        suspension_indicator |= (self.buffer[0] & 0b1000_0000) >> 7;

        match SuspensionIndicator::try_from(suspension_indicator) {
            Ok(suspension_indicator) => suspension_indicator,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
    pub fn transaction_status(&self) -> TransactionStatus {
        let mut transaction_status = 0u8;

        transaction_status |= (self.buffer[0] & 0b0110_0000) >> 5;

        match TransactionStatus::try_from(transaction_status) {
            Ok(transaction_status) => transaction_status,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
    pub fn spare_1(&self) -> u8 {
        let mut spare_1 = 0u8;

        spare_1 |= self.buffer[0] & 0b0001_1111;

        spare_1
    }

    /// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
    pub fn spare_2(&self) -> u8 {
        let mut spare_2 = 0u8;

        spare_2 |= (self.buffer[1] & 0b1000_1000) >> 3;

        spare_2
    }

    /// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
    pub fn length_of_entity_identifier(&self) -> u8 {
        let mut length_of_entity_identifier = 0u8;

        length_of_entity_identifier |= (self.buffer[1] & 0b0111_0000) >> 4;

        length_of_entity_identifier + 1
    }

    /// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
    pub fn length_of_transaction_sequence_number(&self) -> u8 {
        let mut length_of_transaction_sequence_number = 0u8;

        length_of_transaction_sequence_number |= self.buffer[1] & 0b0000_0111;

        length_of_transaction_sequence_number + 1
    }

    /// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
    pub fn source_entity_identifier(&self) -> Result<EntityIdentifier<'a>, RemoteSuspendResponseError> {
        let source_entity_identifier_start = 2;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());

        let source_entity_identifier_buffer = match self.buffer.get(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(RemoteSuspendResponseError::InvalidLength),
        };

        match EntityIdentifier::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(RemoteSuspendResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
    pub fn transaction_sequence_number(&self) -> Result<TransactionSequenceNumber<'a>, RemoteSuspendResponseError> {
        let source_entity_identifier_start = 2;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let transaction_sequence_number_buffer = match self.buffer.get(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(RemoteSuspendResponseError::InvalidLength),
        };

        match TransactionSequenceNumber::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(RemoteSuspendResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
    pub fn into_source_entity_identifier(self) -> Result<EntityIdentifier<'a>, RemoteSuspendResponseError> {
        let source_entity_identifier_start = 2;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());

        let source_entity_identifier_buffer = match self.buffer.get(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(RemoteSuspendResponseError::InvalidLength),
        };

        match EntityIdentifier::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(RemoteSuspendResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.5.4.2 Remote Suspend Response
    pub fn into_transaction_sequence_number(self) -> Result<TransactionSequenceNumber<'a>, RemoteSuspendResponseError> {
        let source_entity_identifier_start = 2;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let transaction_sequence_number_buffer = match self.buffer.get(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(RemoteSuspendResponseError::InvalidLength),
        };

        match TransactionSequenceNumber::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(RemoteSuspendResponseError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
    use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_response::RemoteSuspendResponseError;
    use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_response::SuspensionIndicator;
    use crate::protocol_data_unit::reserved_cfdp_message::remote_suspend_response::remote_suspend_response::RemoteSuspendResponse;

    const OCTETS: [u8; 5] = [0xA0, 0x01, 0x05, 0x01, 0x02];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let remote_suspend_response = RemoteSuspendResponse::new(&buffer).unwrap();

        assert_eq!(remote_suspend_response.buffer(), &OCTETS);
        assert_eq!(remote_suspend_response.suspension_indicator(), SuspensionIndicator::Suspended);
        assert_eq!(remote_suspend_response.transaction_status(), TransactionStatus::Active);
        assert_eq!(remote_suspend_response.spare_1(), 0);
        assert_eq!(remote_suspend_response.spare_2(), 0);
        assert_eq!(remote_suspend_response.length_of_entity_identifier(), 1);
        assert_eq!(remote_suspend_response.length_of_transaction_sequence_number(), 2);
        assert_eq!(remote_suspend_response.source_entity_identifier().unwrap().value(), 5);
        assert_eq!(remote_suspend_response.transaction_sequence_number().unwrap().value(), 0x0102);
        assert_eq!(remote_suspend_response.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&[u8], RemoteSuspendResponseError); 3] = [
            (&[0x01, 0x01, 5, 1, 2], RemoteSuspendResponseError::InvalidSpare),
            (&[0x00, 0x09, 5, 1, 2], RemoteSuspendResponseError::InvalidSpare),
            (&[0x00, 0x00, 5, 1, 2], RemoteSuspendResponseError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(RemoteSuspendResponse::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(RemoteSuspendResponse::new(&[0u8; 0]).err(), Some(RemoteSuspendResponseError::InvalidLength));
        assert_eq!(RemoteSuspendResponse::new(&[0u8; 3]).err(), Some(RemoteSuspendResponseError::InvalidLength));
        assert_eq!(RemoteSuspendResponse::new(&[0u8; 19]).err(), Some(RemoteSuspendResponseError::InvalidLength));
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let buffer = OCTETS;
            let source_entity_identifier = RemoteSuspendResponse::new(&buffer).unwrap().into_source_entity_identifier().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(source_entity_identifier.buffer(), RemoteSuspendResponse::new(&expected_buffer).unwrap().source_entity_identifier().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let transaction_sequence_number = RemoteSuspendResponse::new(&buffer).unwrap().into_transaction_sequence_number().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(transaction_sequence_number.buffer(), RemoteSuspendResponse::new(&expected_buffer).unwrap().transaction_sequence_number().unwrap().buffer());
        }
    }
}
