pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::AcknowledgmentError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::ACKNOWLEDGMENT_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::DIRECTIVE_SUBTYPE_CODE_FINISHED;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::DIRECTIVE_SUBTYPE_CODE_OTHER;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::DirectiveCodeOfAcknowledgedProtocolDataUnit;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;

/// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
pub struct Acknowledgment<'a> {
    buffer: &'a [u8],
}

impl<'a> Acknowledgment<'a> {
    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn new(buffer: &'a [u8]) -> Result<Self, AcknowledgmentError> {
        if buffer.len() != ACKNOWLEDGMENT_LENGTH {
            return Err(AcknowledgmentError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn validate(&self) -> Result<(), AcknowledgmentError> {
        let directive_subtype_code = match self.directive_code_of_acknowledged_protocol_data_unit() {
            Ok(DirectiveCodeOfAcknowledgedProtocolDataUnit::EndOfFile) => DIRECTIVE_SUBTYPE_CODE_OTHER,
            Ok(DirectiveCodeOfAcknowledgedProtocolDataUnit::Finished) => DIRECTIVE_SUBTYPE_CODE_FINISHED,
            Err(acknowledgment_error) => return Err(acknowledgment_error),
        };

        if self.directive_subtype_code() != directive_subtype_code {
            return Err(AcknowledgmentError::InvalidDirectiveSubtypeCode);
        }

        if self.spare() != 0 {
            return Err(AcknowledgmentError::InvalidSpare);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn directive_code_of_acknowledged_protocol_data_unit(&self) -> Result<DirectiveCodeOfAcknowledgedProtocolDataUnit, AcknowledgmentError> {
        let mut directive_code_of_acknowledged_protocol_data_unit = 0u8;

        directive_code_of_acknowledged_protocol_data_unit |= (self.buffer[0] & 0b1111_0000) >> 4;

        match DirectiveCodeOfAcknowledgedProtocolDataUnit::try_from(directive_code_of_acknowledged_protocol_data_unit) {
            Ok(directive_code_of_acknowledged_protocol_data_unit) => Ok(directive_code_of_acknowledged_protocol_data_unit),
            Err(_) => Err(AcknowledgmentError::InvalidDirectiveCodeOfAcknowledgedProtocolDataUnit),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn directive_subtype_code(&self) -> u8 {
        let mut directive_subtype_code = 0u8;

        directive_subtype_code |= self.buffer[0] & 0b0000_1111;

        directive_subtype_code
    }

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn condition_code(&self) -> ConditionCode {
        let mut condition_code = 0u8;

        condition_code |= (self.buffer[1] & 0b1111_0000) >> 4;

        match ConditionCode::try_from(condition_code) {
            Ok(condition_code) => condition_code,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn spare(&self) -> u8 {
        let mut spare = 0u8;

        spare |= (self.buffer[1] & 0b0000_1100) >> 2;

        spare
    }

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn transaction_status(&self) -> TransactionStatus {
        let mut transaction_status = 0u8;

        transaction_status |= self.buffer[1] & 0b0000_0011;

        match TransactionStatus::try_from(transaction_status) {
            Ok(transaction_status) => transaction_status,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::AcknowledgmentError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::DIRECTIVE_SUBTYPE_CODE_FINISHED;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::DirectiveCodeOfAcknowledgedProtocolDataUnit;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::acknowledgment::Acknowledgment;

    const OCTETS: [u8; 2] = [0x51, 0x12];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let acknowledgment = Acknowledgment::new(&buffer).unwrap();

        assert_eq!(acknowledgment.buffer(), &OCTETS);
        assert_eq!(acknowledgment.directive_code_of_acknowledged_protocol_data_unit(), Ok(DirectiveCodeOfAcknowledgedProtocolDataUnit::Finished));
        assert_eq!(acknowledgment.directive_subtype_code(), DIRECTIVE_SUBTYPE_CODE_FINISHED);
        assert_eq!(acknowledgment.condition_code(), ConditionCode::PositiveAcknowledgmentLimitReached);
        assert_eq!(acknowledgment.spare(), 0);
        assert_eq!(acknowledgment.transaction_status(), TransactionStatus::Terminated);
        assert_eq!(acknowledgment.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        assert_eq!(Acknowledgment::new(&[0x70, 0x00]).unwrap().validate(), Err(AcknowledgmentError::InvalidDirectiveCodeOfAcknowledgedProtocolDataUnit));
        assert_eq!(Acknowledgment::new(&[0x50, 0x00]).unwrap().validate(), Err(AcknowledgmentError::InvalidDirectiveSubtypeCode));
        assert_eq!(Acknowledgment::new(&[0x41, 0x00]).unwrap().validate(), Err(AcknowledgmentError::InvalidDirectiveSubtypeCode));
        assert_eq!(Acknowledgment::new(&[0x40, 0x04]).unwrap().validate(), Err(AcknowledgmentError::InvalidSpare));
        assert_eq!(Acknowledgment::new(&[0x40, 0x00]).unwrap().validate(), Ok(()));
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(Acknowledgment::new(&[0u8; 0]).err(), Some(AcknowledgmentError::InvalidLength));
        assert_eq!(Acknowledgment::new(&[0u8; 1]).err(), Some(AcknowledgmentError::InvalidLength));
        assert_eq!(Acknowledgment::new(&[0u8; 3]).err(), Some(AcknowledgmentError::InvalidLength));
    }

    #[test]
    fn into_buffer_outlives_view() {
        let buffer = OCTETS;
        let octets = Acknowledgment::new(&buffer).unwrap().into_buffer();

        assert_eq!(octets, &OCTETS);
    }
}
