pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::AcknowledgmentError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::ACKNOWLEDGMENT_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::DIRECTIVE_SUBTYPE_CODE_FINISHED;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::DIRECTIVE_SUBTYPE_CODE_MAXIMUM;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::DIRECTIVE_SUBTYPE_CODE_OTHER;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::DirectiveCodeOfAcknowledgedProtocolDataUnit;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::TransactionStatus;

/// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
pub struct AcknowledgmentMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> AcknowledgmentMut<'a> {
    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, AcknowledgmentError> {
        if buffer.len() != ACKNOWLEDGMENT_LENGTH {
            return Err(AcknowledgmentError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_directive_code_of_acknowledged_protocol_data_unit(&mut self, directive_code_of_acknowledged_protocol_data_unit: DirectiveCodeOfAcknowledgedProtocolDataUnit) {
        self.buffer[0] = (self.buffer[0] & 0b0000_1111) | (u8::from(directive_code_of_acknowledged_protocol_data_unit) << 4);
    }

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn directive_subtype_code(&self) -> u8 {
        let mut directive_subtype_code = 0u8;

        directive_subtype_code |= self.buffer[0] & 0b0000_1111;

        directive_subtype_code
    }

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn set_directive_subtype_code(&mut self, directive_subtype_code: u8) -> Result<(), AcknowledgmentError> {
        if directive_subtype_code > DIRECTIVE_SUBTYPE_CODE_MAXIMUM {
            return Err(AcknowledgmentError::InvalidDirectiveSubtypeCode);
        }

        self.buffer[0] = (self.buffer[0] & 0b1111_0000) | directive_subtype_code;

        Ok(())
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
    pub fn set_condition_code(&mut self, condition_code: ConditionCode) {
        self.buffer[1] = (self.buffer[1] & 0b0000_1111) | (u8::from(condition_code) << 4);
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
    pub fn set_transaction_status(&mut self, transaction_status: TransactionStatus) {
        self.buffer[1] = (self.buffer[1] & 0b1111_1100) | u8::from(transaction_status);
    }

    /// CCSDS 727.0-B-5 - 5.2.4 ACK PDU
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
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
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::acknowledgment::acknowledgment_mut::AcknowledgmentMut;

    const OCTETS: [u8; 2] = [0x51, 0x12];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let acknowledgment = AcknowledgmentMut::new(&mut buffer).unwrap();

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
        assert_eq!(AcknowledgmentMut::new(&mut [0x70, 0x00]).unwrap().validate(), Err(AcknowledgmentError::InvalidDirectiveCodeOfAcknowledgedProtocolDataUnit));
        assert_eq!(AcknowledgmentMut::new(&mut [0x50, 0x00]).unwrap().validate(), Err(AcknowledgmentError::InvalidDirectiveSubtypeCode));
        assert_eq!(AcknowledgmentMut::new(&mut [0x41, 0x00]).unwrap().validate(), Err(AcknowledgmentError::InvalidDirectiveSubtypeCode));
        assert_eq!(AcknowledgmentMut::new(&mut [0x40, 0x04]).unwrap().validate(), Err(AcknowledgmentError::InvalidSpare));
        assert_eq!(AcknowledgmentMut::new(&mut [0x40, 0x00]).unwrap().validate(), Ok(()));
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(AcknowledgmentMut::new(&mut [0u8; 0]).err(), Some(AcknowledgmentError::InvalidLength));
        assert_eq!(AcknowledgmentMut::new(&mut [0u8; 1]).err(), Some(AcknowledgmentError::InvalidLength));
        assert_eq!(AcknowledgmentMut::new(&mut [0u8; 3]).err(), Some(AcknowledgmentError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 2];
        let mut acknowledgment = AcknowledgmentMut::new(&mut buffer).unwrap();

        acknowledgment.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(acknowledgment.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 2];
        let mut acknowledgment = AcknowledgmentMut::new(&mut buffer).unwrap();

        acknowledgment.set_directive_code_of_acknowledged_protocol_data_unit(DirectiveCodeOfAcknowledgedProtocolDataUnit::Finished);
        assert_eq!(acknowledgment.set_directive_subtype_code(16), Err(AcknowledgmentError::InvalidDirectiveSubtypeCode));
        assert_eq!(acknowledgment.set_directive_subtype_code(DIRECTIVE_SUBTYPE_CODE_FINISHED), Ok(()));
        acknowledgment.set_condition_code(ConditionCode::PositiveAcknowledgmentLimitReached);
        acknowledgment.set_transaction_status(TransactionStatus::Terminated);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_buffer_mut_outlives_view() {
        let mut buffer = OCTETS;
        let octets = AcknowledgmentMut::new(&mut buffer).unwrap().into_buffer_mut();

        assert_eq!(octets, &OCTETS);
    }
}
