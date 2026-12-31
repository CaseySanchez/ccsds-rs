pub use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::RemoteStatusReportResponseError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::REMOTE_STATUS_REPORT_RESPONSE_MAXIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::REMOTE_STATUS_REPORT_RESPONSE_MINIMUM_LENGTH;
use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::ReportResponseCode;
use crate::protocol_data_unit::transaction_sequence_number::transaction_sequence_number::TransactionSequenceNumber;

/// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
pub struct RemoteStatusReportResponse<'a> {
    buffer: &'a [u8],
}

impl<'a> RemoteStatusReportResponse<'a> {
    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn new(buffer: &'a [u8]) -> Result<Self, RemoteStatusReportResponseError> {
        if buffer.len() < REMOTE_STATUS_REPORT_RESPONSE_MINIMUM_LENGTH || buffer.len() > REMOTE_STATUS_REPORT_RESPONSE_MAXIMUM_LENGTH {
            return Err(RemoteStatusReportResponseError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn buffer(&self) -> &'a [u8] {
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
    pub fn length_of_transaction_sequence_number(&self) -> u8 {
        let mut length_of_transaction_sequence_number = 0u8;

        length_of_transaction_sequence_number |= self.buffer[1] & 0b0000_0111;

        length_of_transaction_sequence_number + 1
    }

    /// CCSDS 727.0-B-5 - 6.4.4.2 Remote Status Report Response
    pub fn source_entity_identifier(&self) -> Result<EntityIdentifier<'a>, RemoteStatusReportResponseError> {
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
    pub fn transaction_sequence_number(&self) -> Result<TransactionSequenceNumber<'a>, RemoteStatusReportResponseError> {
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
    pub fn into_source_entity_identifier(self) -> Result<EntityIdentifier<'a>, RemoteStatusReportResponseError> {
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
    pub fn into_transaction_sequence_number(self) -> Result<TransactionSequenceNumber<'a>, RemoteStatusReportResponseError> {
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
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
    use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::RemoteStatusReportResponseError;
    use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::ReportResponseCode;
    use crate::protocol_data_unit::reserved_cfdp_message::remote_status_report_response::remote_status_report_response::RemoteStatusReportResponse;

    const OCTETS: [u8; 5] = [0x81, 0x01, 0x05, 0x01, 0x02];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let remote_status_report_response = RemoteStatusReportResponse::new(&buffer).unwrap();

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
        let cases: [(&[u8], RemoteStatusReportResponseError); 3] = [
            (&[0x02, 0x01, 5, 1, 2], RemoteStatusReportResponseError::InvalidSpare),
            (&[0x00, 0x09, 5, 1, 2], RemoteStatusReportResponseError::InvalidSpare),
            (&[0x00, 0x00, 5, 1, 2], RemoteStatusReportResponseError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(RemoteStatusReportResponse::new(buffer).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(RemoteStatusReportResponse::new(&[0u8; 0]).err(), Some(RemoteStatusReportResponseError::InvalidLength));
        assert_eq!(RemoteStatusReportResponse::new(&[0u8; 3]).err(), Some(RemoteStatusReportResponseError::InvalidLength));
        assert_eq!(RemoteStatusReportResponse::new(&[0u8; 19]).err(), Some(RemoteStatusReportResponseError::InvalidLength));
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let buffer = OCTETS;
            let source_entity_identifier = RemoteStatusReportResponse::new(&buffer).unwrap().into_source_entity_identifier().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(source_entity_identifier.buffer(), RemoteStatusReportResponse::new(&expected_buffer).unwrap().source_entity_identifier().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let transaction_sequence_number = RemoteStatusReportResponse::new(&buffer).unwrap().into_transaction_sequence_number().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(transaction_sequence_number.buffer(), RemoteStatusReportResponse::new(&expected_buffer).unwrap().transaction_sequence_number().unwrap().buffer());
        }
    }
}
