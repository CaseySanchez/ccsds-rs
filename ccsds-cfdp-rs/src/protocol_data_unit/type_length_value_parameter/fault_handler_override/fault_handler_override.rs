pub use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::FaultHandlerOverrideError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::FAULT_HANDLER_OVERRIDE_LENGTH;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;

/// CCSDS 727.0-B-5 - 5.4.4 Fault Handler Override TLV
pub struct FaultHandlerOverride<'a> {
    buffer: &'a [u8],
}

impl<'a> FaultHandlerOverride<'a> {
    /// CCSDS 727.0-B-5 - 5.4.4 Fault Handler Override TLV
    pub fn new(buffer: &'a [u8]) -> Result<Self, FaultHandlerOverrideError> {
        if buffer.len() != FAULT_HANDLER_OVERRIDE_LENGTH {
            return Err(FaultHandlerOverrideError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.4.4 Fault Handler Override TLV
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.4.4 Fault Handler Override TLV
    pub fn validate(&self) -> Result<(), FaultHandlerOverrideError> {
        if !self.condition_code().is_fault() {
            return Err(FaultHandlerOverrideError::InvalidConditionCode);
        }

        if let HandlerCode::Reserved(_) = self.handler_code() {
            return Err(FaultHandlerOverrideError::InvalidHandlerCode);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.4.4 Fault Handler Override TLV
    pub fn condition_code(&self) -> ConditionCode {
        let mut condition_code = 0u8;

        condition_code |= (self.buffer[0] & 0b1111_0000) >> 4;

        match ConditionCode::try_from(condition_code) {
            Ok(condition_code) => condition_code,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.4 Fault Handler Override TLV
    pub fn handler_code(&self) -> HandlerCode {
        let mut handler_code = 0u8;

        handler_code |= self.buffer[0] & 0b0000_1111;

        match HandlerCode::try_from(handler_code) {
            Ok(handler_code) => handler_code,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.4.4 Fault Handler Override TLV
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::FaultHandlerOverrideError;
    use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
    use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::fault_handler_override::FaultHandlerOverride;

    const OCTETS: [u8; 1] = [0x73];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let fault_handler_override = FaultHandlerOverride::new(&buffer).unwrap();

        assert_eq!(fault_handler_override.buffer(), &OCTETS);
        assert_eq!(fault_handler_override.condition_code(), ConditionCode::NakLimitReached);
        assert_eq!(fault_handler_override.handler_code(), HandlerCode::IgnoreError);
        assert_eq!(fault_handler_override.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        for condition_code in [0x0, 0xC, 0xD, 0xE, 0xF] {
            assert_eq!(FaultHandlerOverride::new(&[(condition_code << 4) | 1]).unwrap().validate(), Err(FaultHandlerOverrideError::InvalidConditionCode));
        }

        assert_eq!(FaultHandlerOverride::new(&[0x10]).unwrap().validate(), Err(FaultHandlerOverrideError::InvalidHandlerCode));
        assert_eq!(FaultHandlerOverride::new(&[0x15]).unwrap().validate(), Err(FaultHandlerOverrideError::InvalidHandlerCode));
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(FaultHandlerOverride::new(&[0u8; 0]).err(), Some(FaultHandlerOverrideError::InvalidLength));
        assert_eq!(FaultHandlerOverride::new(&[0u8; 2]).err(), Some(FaultHandlerOverrideError::InvalidLength));
    }

    #[test]
    fn into_buffer_outlives_view() {
        let buffer = OCTETS;
        let octets = FaultHandlerOverride::new(&buffer).unwrap().into_buffer();

        assert_eq!(octets, &OCTETS);
    }
}
