pub use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::RemoteStatusReportResponseError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::entity_identifier::entity_identifier_mut::EntityIdentifierMut;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_response::LENGTH_OF_ENTITY_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_response::LENGTH_OF_ENTITY_IDENTIFIER_MINIMUM;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_response::LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MAXIMUM;
use crate::protocol_data_unit::reserved_cfdp_message::remote_resume_response::LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MINIMUM;
use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::REMOTE_STATUS_REPORT_RESPONSE_MAXIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::REMOTE_STATUS_REPORT_RESPONSE_MINIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::ReportResponseCode;
use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number::TransactionSequenceNumber;
use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number_mut::TransactionSequenceNumberMut;

/// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
pub struct RemoteStatusReportResponseMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> RemoteStatusReportResponseMut<'a> {
    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, RemoteStatusReportResponseError> {
        if buffer.len() < REMOTE_STATUS_REPORT_RESPONSE_MINIMUM_LENGTH || buffer.len() > REMOTE_STATUS_REPORT_RESPONSE_MAXIMUM_LENGTH {
            return Err(RemoteStatusReportResponseError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn validate(&self) -> Result<(), RemoteStatusReportResponseError> {
        if self.spare_1() != 0 {
            return Err(RemoteStatusReportResponseError::InvalidSpare);
        }

        if self.spare_2() != 0 {
            return Err(RemoteStatusReportResponseError::InvalidSpare);
        }

        if self.buffer.len() != 2 + usize::from(self.length_of_entity_identifier()) + usize::from(self.length_of_transaction_sequence_number()) {
            return Err(RemoteStatusReportResponseError::LengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn transaction_status(&self) -> TransactionStatus {
        let mut transaction_status = 0u8;

        transaction_status |= (self.buffer[0] & 0b1100_0000) >> 6;

        match TransactionStatus::try_from(transaction_status) {
            Ok(transaction_status) => transaction_status,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn set_transaction_status(&mut self, transaction_status: TransactionStatus) {
        self.buffer[0] = (self.buffer[0] & 0b0011_1111) | (u8::from(transaction_status) << 6);
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn spare_1(&self) -> u8 {
        let mut spare_1 = 0u8;

        spare_1 |= (self.buffer[0] & 0b0011_1110) >> 1;

        spare_1
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn report_response_code(&self) -> ReportResponseCode {
        let mut report_response_code = 0u8;

        report_response_code |= self.buffer[0] & 0b0000_0001;

        match ReportResponseCode::try_from(report_response_code) {
            Ok(report_response_code) => report_response_code,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn set_report_response_code(&mut self, report_response_code: ReportResponseCode) {
        self.buffer[0] = (self.buffer[0] & 0b1111_1110) | u8::from(report_response_code);
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn spare_2(&self) -> u8 {
        let mut spare_2 = 0u8;

        spare_2 |= (self.buffer[1] & 0b1000_1000) >> 3;

        spare_2
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn length_of_entity_identifier(&self) -> u8 {
        let mut length_of_entity_identifier = 0u8;

        length_of_entity_identifier |= (self.buffer[1] & 0b0111_0000) >> 4;

        length_of_entity_identifier + 1
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn set_length_of_entity_identifier(&mut self, length_of_entity_identifier: u8) -> Result<(), RemoteStatusReportResponseError> {
        if !(LENGTH_OF_ENTITY_IDENTIFIER_MINIMUM..=LENGTH_OF_ENTITY_IDENTIFIER_MAXIMUM).contains(&length_of_entity_identifier) {
            return Err(RemoteStatusReportResponseError::InvalidLengthOfEntityIdentifier);
        }

        self.buffer[1] = (self.buffer[1] & 0b1000_1111) | ((length_of_entity_identifier - 1) << 4);

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn length_of_transaction_sequence_number(&self) -> u8 {
        let mut length_of_transaction_sequence_number = 0u8;

        length_of_transaction_sequence_number |= self.buffer[1] & 0b0000_0111;

        length_of_transaction_sequence_number + 1
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn set_length_of_transaction_sequence_number(&mut self, length_of_transaction_sequence_number: u8) -> Result<(), RemoteStatusReportResponseError> {
        if !(LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MINIMUM..=LENGTH_OF_TRANSACTION_SEQUENCE_NUMBER_MAXIMUM).contains(&length_of_transaction_sequence_number) {
            return Err(RemoteStatusReportResponseError::InvalidLengthOfTransactionSequenceNumber);
        }

        self.buffer[1] = (self.buffer[1] & 0b1111_1000) | (length_of_transaction_sequence_number - 1);

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn source_entity_identifier(&self) -> Result<EntityIdentifier<'_>, RemoteStatusReportResponseError> {
        let source_entity_identifier_start = 2;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());

        let source_entity_identifier_buffer = match self.buffer.get(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(RemoteStatusReportResponseError::InvalidLength),
        };

        match EntityIdentifier::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(RemoteStatusReportResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn source_entity_identifier_mut(&mut self) -> Result<EntityIdentifierMut<'_>, RemoteStatusReportResponseError> {
        let source_entity_identifier_start = 2;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());

        let source_entity_identifier_buffer = match self.buffer.get_mut(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(RemoteStatusReportResponseError::InvalidLength),
        };

        match EntityIdentifierMut::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(RemoteStatusReportResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn transaction_sequence_number(&self) -> Result<TransactionSequenceNumber<'_>, RemoteStatusReportResponseError> {
        let source_entity_identifier_start = 2;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let transaction_sequence_number_buffer = match self.buffer.get(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(RemoteStatusReportResponseError::InvalidLength),
        };

        match TransactionSequenceNumber::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(RemoteStatusReportResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn transaction_sequence_number_mut(&mut self) -> Result<TransactionSequenceNumberMut<'_>, RemoteStatusReportResponseError> {
        let source_entity_identifier_start = 2;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let transaction_sequence_number_buffer = match self.buffer.get_mut(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(RemoteStatusReportResponseError::InvalidLength),
        };

        match TransactionSequenceNumberMut::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(RemoteStatusReportResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn into_source_entity_identifier_mut(self) -> Result<EntityIdentifierMut<'a>, RemoteStatusReportResponseError> {
        let source_entity_identifier_start = 2;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());

        let buffer = self.buffer;

        let source_entity_identifier_buffer = match buffer.get_mut(source_entity_identifier_start..source_entity_identifier_end) {
            Some(source_entity_identifier_buffer) => source_entity_identifier_buffer,
            None => return Err(RemoteStatusReportResponseError::InvalidLength),
        };

        match EntityIdentifierMut::new(source_entity_identifier_buffer) {
            Ok(source_entity_identifier) => Ok(source_entity_identifier),
            Err(_) => Err(RemoteStatusReportResponseError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn into_transaction_sequence_number_mut(self) -> Result<TransactionSequenceNumberMut<'a>, RemoteStatusReportResponseError> {
        let source_entity_identifier_start = 2;
        let source_entity_identifier_end = source_entity_identifier_start + usize::from(self.length_of_entity_identifier());
        let transaction_sequence_number_start = source_entity_identifier_end;
        let transaction_sequence_number_end = transaction_sequence_number_start + usize::from(self.length_of_transaction_sequence_number());

        let buffer = self.buffer;

        let transaction_sequence_number_buffer = match buffer.get_mut(transaction_sequence_number_start..transaction_sequence_number_end) {
            Some(transaction_sequence_number_buffer) => transaction_sequence_number_buffer,
            None => return Err(RemoteStatusReportResponseError::InvalidLength),
        };

        match TransactionSequenceNumberMut::new(transaction_sequence_number_buffer) {
            Ok(transaction_sequence_number) => Ok(transaction_sequence_number),
            Err(_) => Err(RemoteStatusReportResponseError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
    use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::RemoteStatusReportResponseError;
    use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::ReportResponseCode;
    use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::remote_status_report_response_mut::RemoteStatusReportResponseMut;

    const OCTETS: [u8; 5] = [0x81, 0x01, 0x05, 0x01, 0x02];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let remote_status_report_response = RemoteStatusReportResponseMut::new(&mut buffer).unwrap();

        assert_eq!(remote_status_report_response.buffer(), &OCTETS);
        assert_eq!(remote_status_report_response.transaction_status(), TransactionStatus::Terminated);
        assert_eq!(remote_status_report_response.report_response_code(), ReportResponseCode::Successful);
        assert_eq!(remote_status_report_response.spare_1(), 0);
        assert_eq!(remote_status_report_response.spare_2(), 0);
        assert_eq!(remote_status_report_response.length_of_entity_identifier(), 1);
        assert_eq!(remote_status_report_response.length_of_transaction_sequence_number(), 2);
        assert_eq!(remote_status_report_response.source_entity_identifier().unwrap().value(), 5);
        assert_eq!(remote_status_report_response.transaction_sequence_number().unwrap().value(), 0x0102);
        assert_eq!(remote_status_report_response.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&mut [u8], RemoteStatusReportResponseError); 3] = [
            (&mut [0x02, 0x01, 5, 1, 2], RemoteStatusReportResponseError::InvalidSpare),
            (&mut [0x00, 0x09, 5, 1, 2], RemoteStatusReportResponseError::InvalidSpare),
            (&mut [0x00, 0x00, 5, 1, 2], RemoteStatusReportResponseError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(RemoteStatusReportResponseMut::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(RemoteStatusReportResponseMut::new(&mut [0u8; 0]).err(), Some(RemoteStatusReportResponseError::InvalidLength));
        assert_eq!(RemoteStatusReportResponseMut::new(&mut [0u8; 3]).err(), Some(RemoteStatusReportResponseError::InvalidLength));
        assert_eq!(RemoteStatusReportResponseMut::new(&mut [0u8; 19]).err(), Some(RemoteStatusReportResponseError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 5];
        let mut remote_status_report_response = RemoteStatusReportResponseMut::new(&mut buffer).unwrap();

        remote_status_report_response.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(remote_status_report_response.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 5];
        let mut remote_status_report_response = RemoteStatusReportResponseMut::new(&mut buffer).unwrap();

        remote_status_report_response.set_transaction_status(TransactionStatus::Terminated);
        remote_status_report_response.set_report_response_code(ReportResponseCode::Successful);
        assert_eq!(remote_status_report_response.set_length_of_entity_identifier(0), Err(RemoteStatusReportResponseError::InvalidLengthOfEntityIdentifier));
        assert_eq!(remote_status_report_response.set_length_of_entity_identifier(1), Ok(()));
        assert_eq!(remote_status_report_response.set_length_of_transaction_sequence_number(9), Err(RemoteStatusReportResponseError::InvalidLengthOfTransactionSequenceNumber));
        assert_eq!(remote_status_report_response.set_length_of_transaction_sequence_number(2), Ok(()));
        assert_eq!(remote_status_report_response.source_entity_identifier_mut().unwrap().set_value(5), Ok(()));
        assert_eq!(remote_status_report_response.transaction_sequence_number_mut().unwrap().set_value(0x0102), Ok(()));
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let mut buffer = OCTETS;
            let source_entity_identifier = RemoteStatusReportResponseMut::new(&mut buffer).unwrap().into_source_entity_identifier_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(source_entity_identifier.buffer(), RemoteStatusReportResponseMut::new(&mut expected_buffer).unwrap().source_entity_identifier().unwrap().buffer());
        }

        {
            let mut buffer = OCTETS;
            let transaction_sequence_number = RemoteStatusReportResponseMut::new(&mut buffer).unwrap().into_transaction_sequence_number_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(transaction_sequence_number.buffer(), RemoteStatusReportResponseMut::new(&mut expected_buffer).unwrap().transaction_sequence_number().unwrap().buffer());
        }
    }
}
