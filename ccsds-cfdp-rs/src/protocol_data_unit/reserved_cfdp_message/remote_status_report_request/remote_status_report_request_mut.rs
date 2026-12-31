pub use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_request::RemoteStatusReportRequestError;

use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::entity_identifier::entity_identifier_mut::EntityIdentifierMut;
use crate::protocol_data_unit::length_value_object::length_value_object::LengthValueObject;
use crate::protocol_data_unit::length_value_object::length_value_object_mut::LengthValueObjectMut;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_response::LENGTH_OF_ENTITY_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_response::LENGTH_OF_ENTITY_IDENTIFIER_MINIMUM;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_response::LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MAXIMUM;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_response::LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MINIMUM;
use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_request::REMOTE_STATUS_REPORT_REQUEST_MAXIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_request::REMOTE_STATUS_REPORT_REQUEST_MINIMUM_LENGTH;
use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number::TransactionSequenceNumber;
use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number_mut::TransactionSequenceNumberMut;

/// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
pub struct RemoteStatusReportRequestMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> RemoteStatusReportRequestMut<'a> {
    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, RemoteStatusReportRequestError> {
        if buffer.len() < REMOTE_STATUS_REPORT_REQUEST_MINIMUM_LENGTH || buffer.len() > REMOTE_STATUS_REPORT_REQUEST_MAXIMUM_LENGTH {
            return Err(RemoteStatusReportRequestError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn validate(&self) -> Result<(), RemoteStatusReportRequestError> {
        if self.reserved_for_future_use() != 0 {
            return Err(RemoteStatusReportRequestError::InvalidReservedForFutureUse);
        }

        match self.report_file_name() {
            Ok(report_file_name) if 1 + usize::from(self.length_of_entity_identifier()) + usize::from(self.length_of_transaction_sequence_number()) + report_file_name.buffer().len() == self.buffer.len() => Ok(()),
            Ok(_) => Err(RemoteStatusReportRequestError::LengthMismatch),
            Err(remote_status_report_request_error) => Err(remote_status_report_request_error),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn reserved_for_future_use(&self) -> u8 {
        let mut reserved_for_future_use = 0u8;

        reserved_for_future_use |= (self.buffer[0] & 0b1000_1000) >> 3;

        reserved_for_future_use
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn length_of_entity_identifier(&self) -> u8 {
        let mut length_of_entity_identifier = 0u8;

        length_of_entity_identifier |= (self.buffer[0] & 0b0111_0000) >> 4;

        length_of_entity_identifier + 1
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn set_length_of_entity_identifier(&mut self, length_of_entity_identifier: u8) -> Result<(), RemoteStatusReportRequestError> {
        if !(LENGTH_OF_ENTITY_IDENTIFIER_MINIMUM..=LENGTH_OF_ENTITY_IDENTIFIER_MAXIMUM).contains(&length_of_entity_identifier) {
            return Err(RemoteStatusReportRequestError::InvalidLengthOfEntityIdentifier);
        }

        self.buffer[0] = (self.buffer[0] & 0b1000_1111) | ((length_of_entity_identifier - 1) << 4);

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn length_of_transaction_sequence_number(&self) -> u8 {
        let mut length_of_transaction_sequence_number = 0u8;

        length_of_transaction_sequence_number |= self.buffer[0] & 0b0000_0111;

        length_of_transaction_sequence_number + 1
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn set_length_of_transaction_sequence_number(&mut self, length_of_transaction_sequence_number: u8) -> Result<(), RemoteStatusReportRequestError> {
        if !(LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MINIMUM..=LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MAXIMUM).contains(&length_of_transaction_sequence_number) {
            return Err(RemoteStatusReportRequestError::InvalidLengthOfTransactionSequenceNumber);
        }

        self.buffer[0] = (self.buffer[0] & 0b1111_1000) | (length_of_transaction_sequence_number - 1);

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn source_entity_identifier(&self) -> Result<EntityIdentifier<'_>, RemoteStatusReportRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());

        let source_entity_identifier_buffer = match self.buffer.get(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(RemoteStatusReportRequestError::InvalidLength),
        };

        match EntityIdentifier::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(RemoteStatusReportRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn source_entity_identifier_mut(&mut self) -> Result<EntityIdentifierMut<'_>, RemoteStatusReportRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());

        let source_entity_identifier_buffer = match self.buffer.get_mut(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(RemoteStatusReportRequestError::InvalidLength),
        };

        match EntityIdentifierMut::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(RemoteStatusReportRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn transaction_sequence_number(&self) -> Result<TransactionSequenceNumber<'_>, RemoteStatusReportRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let transaction_sequence_number_buffer = match self.buffer.get(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(RemoteStatusReportRequestError::InvalidLength),
        };

        match TransactionSequenceNumber::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(RemoteStatusReportRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn transaction_sequence_number_mut(&mut self) -> Result<TransactionSequenceNumberMut<'_>, RemoteStatusReportRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let transaction_sequence_number_buffer = match self.buffer.get_mut(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(RemoteStatusReportRequestError::InvalidLength),
        };

        match TransactionSequenceNumberMut::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(RemoteStatusReportRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn report_file_name(&self) -> Result<LengthValueObject<'_>, RemoteStatusReportRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());
        let report_file_name_start = transaction_sequence_number_end;
        let report_file_name_end = match self.buffer.get(report_file_name_start) {
            Some(report_file_name_length) => report_file_name_start + 1 + usize::from(*report_file_name_length),
            None => return Err(RemoteStatusReportRequestError::InvalidLength),
        };

        let report_file_name_buffer = match self.buffer.get(report_file_name_start..report_file_name_end) {
            Some(report_file_name_buffer) => report_file_name_buffer,
            None => return Err(RemoteStatusReportRequestError::InvalidLength),
        };

        match LengthValueObject::new(report_file_name_buffer) {
            Ok(report_file_name) => Ok(report_file_name),
            Err(_) => Err(RemoteStatusReportRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn report_file_name_mut(&mut self) -> Result<LengthValueObjectMut<'_>, RemoteStatusReportRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());
        let report_file_name_start = transaction_sequence_number_end;
        let report_file_name_end = match self.buffer.get(report_file_name_start) {
            Some(report_file_name_length) => report_file_name_start + 1 + usize::from(*report_file_name_length),
            None => return Err(RemoteStatusReportRequestError::InvalidLength),
        };

        let report_file_name_buffer = match self.buffer.get_mut(report_file_name_start..report_file_name_end) {
            Some(report_file_name_buffer) => report_file_name_buffer,
            None => return Err(RemoteStatusReportRequestError::InvalidLength),
        };

        match LengthValueObjectMut::new(report_file_name_buffer) {
            Ok(report_file_name) => Ok(report_file_name),
            Err(_) => Err(RemoteStatusReportRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn set_report_file_name(&mut self, report_file_name: &[u8]) -> Result<(), RemoteStatusReportRequestError> {
        let report_file_name_length = match u8::try_from(report_file_name.len()) {
            Ok(report_file_name_length) => report_file_name_length,
            Err(_) => return Err(RemoteStatusReportRequestError::InvalidLength),
        };

        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());
        let report_file_name_start = transaction_sequence_number_end;
        let value_start = report_file_name_start + 1;
        let value_end = value_start + report_file_name.len();

        match self.buffer.get_mut(value_start..value_end) {
            Some(value) => value.copy_from_slice(report_file_name),
            None => return Err(RemoteStatusReportRequestError::InvalidLength),
        }

        self.buffer[report_file_name_start] = report_file_name_length;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn into_source_entity_identifier_mut(self) -> Result<EntityIdentifierMut<'a>, RemoteStatusReportRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());

        let buffer = self.buffer;

        let source_entity_identifier_buffer = match buffer.get_mut(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(RemoteStatusReportRequestError::InvalidLength),
        };

        match EntityIdentifierMut::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(RemoteStatusReportRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn into_transaction_sequence_number_mut(self) -> Result<TransactionSequenceNumberMut<'a>, RemoteStatusReportRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let buffer = self.buffer;

        let transaction_sequence_number_buffer = match buffer.get_mut(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(RemoteStatusReportRequestError::InvalidLength),
        };

        match TransactionSequenceNumberMut::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(RemoteStatusReportRequestError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.3.2 Remote Status Report Request
    pub fn into_report_file_name_mut(self) -> Result<LengthValueObjectMut<'a>, RemoteStatusReportRequestError> {
        let source_entity_identifier_start = 1;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());
        let report_file_name_start = transaction_sequence_number_end;
        let report_file_name_end = match self.buffer.get(report_file_name_start) {
            Some(report_file_name_length) => report_file_name_start + 1 + usize::from(*report_file_name_length),
            None => return Err(RemoteStatusReportRequestError::InvalidLength),
        };

        let buffer = self.buffer;

        let report_file_name_buffer = match buffer.get_mut(report_file_name_start..report_file_name_end) {
            Some(report_file_name_buffer) => report_file_name_buffer,
            None => return Err(RemoteStatusReportRequestError::InvalidLength),
        };

        match LengthValueObjectMut::new(report_file_name_buffer) {
            Ok(report_file_name) => Ok(report_file_name),
            Err(_) => Err(RemoteStatusReportRequestError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_request::RemoteStatusReportRequestError;
    use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_request::remote_status_report_request_mut::RemoteStatusReportRequestMut;

    const OCTETS: [u8; 6] = [0x01, 0x05, 0x01, 0x02, 0x01, 0x61];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let remote_status_report_request = RemoteStatusReportRequestMut::new(&mut buffer).unwrap();

        assert_eq!(remote_status_report_request.buffer(), &OCTETS);
        assert_eq!(remote_status_report_request.reserved_for_future_use(), 0);
        assert_eq!(remote_status_report_request.length_of_entity_identifier(), 1);
        assert_eq!(remote_status_report_request.length_of_transaction_sequence_number(), 2);
        assert_eq!(remote_status_report_request.source_entity_identifier().unwrap().value(), 5);
        assert_eq!(remote_status_report_request.transaction_sequence_number().unwrap().value(), 0x0102);
        assert_eq!(remote_status_report_request.report_file_name().unwrap().value(), b"a");
        assert_eq!(remote_status_report_request.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&mut [u8], RemoteStatusReportRequestError); 4] = [
            (&mut [0x80, 5, 1, 0], RemoteStatusReportRequestError::InvalidReservedForFutureUse),
            (&mut [0x00, 5, 1, 1], RemoteStatusReportRequestError::InvalidLength),
            (&mut [0x77, 5, 1, 1], RemoteStatusReportRequestError::InvalidLength),
            (&mut [0x00, 5, 1, 0, 0], RemoteStatusReportRequestError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(RemoteStatusReportRequestMut::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(RemoteStatusReportRequestMut::new(&mut [0u8; 0]).err(), Some(RemoteStatusReportRequestError::InvalidLength));
        assert_eq!(RemoteStatusReportRequestMut::new(&mut [0u8; 3]).err(), Some(RemoteStatusReportRequestError::InvalidLength));
        assert_eq!(RemoteStatusReportRequestMut::new(&mut [0u8; 251]).err(), Some(RemoteStatusReportRequestError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 6];
        let mut remote_status_report_request = RemoteStatusReportRequestMut::new(&mut buffer).unwrap();

        remote_status_report_request.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(remote_status_report_request.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 6];
        let mut remote_status_report_request = RemoteStatusReportRequestMut::new(&mut buffer).unwrap();

        assert_eq!(remote_status_report_request.set_length_of_entity_identifier(0), Err(RemoteStatusReportRequestError::InvalidLengthOfEntityIdentifier));
        assert_eq!(remote_status_report_request.set_length_of_entity_identifier(1), Ok(()));
        assert_eq!(remote_status_report_request.set_length_of_transaction_sequence_number(9), Err(RemoteStatusReportRequestError::InvalidLengthOfTransactionSequenceNumber));
        assert_eq!(remote_status_report_request.set_length_of_transaction_sequence_number(2), Ok(()));
        assert_eq!(remote_status_report_request.source_entity_identifier_mut().unwrap().set_value(5), Ok(()));
        assert_eq!(remote_status_report_request.transaction_sequence_number_mut().unwrap().set_value(0x0102), Ok(()));
        assert_eq!(remote_status_report_request.set_report_file_name(b"a"), Ok(()));
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let mut buffer = OCTETS;
            let source_entity_identifier = RemoteStatusReportRequestMut::new(&mut buffer).unwrap().into_source_entity_identifier_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(source_entity_identifier.buffer(), RemoteStatusReportRequestMut::new(&mut expected_buffer).unwrap().source_entity_identifier().unwrap().buffer());
        }

        {
            let mut buffer = OCTETS;
            let transaction_sequence_number = RemoteStatusReportRequestMut::new(&mut buffer).unwrap().into_transaction_sequence_number_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(transaction_sequence_number.buffer(), RemoteStatusReportRequestMut::new(&mut expected_buffer).unwrap().transaction_sequence_number().unwrap().buffer());
        }

        {
            let mut buffer = OCTETS;
            let report_file_name = RemoteStatusReportRequestMut::new(&mut buffer).unwrap().into_report_file_name_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(report_file_name.buffer(), RemoteStatusReportRequestMut::new(&mut expected_buffer).unwrap().report_file_name().unwrap().buffer());
        }
    }
}
