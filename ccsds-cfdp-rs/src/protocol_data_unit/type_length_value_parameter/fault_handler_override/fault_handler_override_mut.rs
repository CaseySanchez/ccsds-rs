pub use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::FaultHandlerOverrideError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::FAULT_HANDLER_OVERRIDE_LENGTH;
use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;

/// CCSDS 727.0-B-5 - 5.4.4 Fault Handler Override TLV
pub struct FaultHandlerOverrideMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> FaultHandlerOverrideMut<'a> {
    /// CCSDS 727.0-B-5 - 5.4.4 Fault Handler Override TLV
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, FaultHandlerOverrideError> {
        if buffer.len() != FAULT_HANDLER_OVERRIDE_LENGTH {
            return Err(FaultHandlerOverrideError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 727.0-B-5 - 5.4.4 Fault Handler Override TLV
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.4.4 Fault Handler Override TLV
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_condition_code(&mut self, condition_code: ConditionCode) {
        self.buffer[0] = (self.buffer[0] & 0b0000_1111) | (u8::from(condition_code) << 4);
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
    pub fn set_handler_code(&mut self, handler_code: HandlerCode) {
        self.buffer[0] = (self.buffer[0] & 0b1111_0000) | (u8::from(handler_code) & 0b0000_1111);
    }

    /// CCSDS 727.0-B-5 - 5.4.4 Fault Handler Override TLV
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::FaultHandlerOverrideError;
    use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::HandlerCode;
    use crate::protocol_data_unit::type_length_value_parameter::fault_handler_override::fault_handler_override_mut::FaultHandlerOverrideMut;

    const OCTETS: [u8; 1] = [0x73];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let fault_handler_override = FaultHandlerOverrideMut::new(&mut buffer).unwrap();

        assert_eq!(fault_handler_override.buffer(), &OCTETS);
        assert_eq!(fault_handler_override.condition_code(), ConditionCode::NakLimitReached);
        assert_eq!(fault_handler_override.handler_code(), HandlerCode::IgnoreError);
        assert_eq!(fault_handler_override.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        for condition_code in [0x0, 0xC, 0xD, 0xE, 0xF] {
            assert_eq!(FaultHandlerOverrideMut::new(&mut [(condition_code << 4) | 1]).unwrap().validate(), Err(FaultHandlerOverrideError::InvalidConditionCode));
        }

        assert_eq!(FaultHandlerOverrideMut::new(&mut [0x10]).unwrap().validate(), Err(FaultHandlerOverrideError::InvalidHandlerCode));
        assert_eq!(FaultHandlerOverrideMut::new(&mut [0x15]).unwrap().validate(), Err(FaultHandlerOverrideError::InvalidHandlerCode));
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(FaultHandlerOverrideMut::new(&mut [0u8; 0]).err(), Some(FaultHandlerOverrideError::InvalidLength));
        assert_eq!(FaultHandlerOverrideMut::new(&mut [0u8; 2]).err(), Some(FaultHandlerOverrideError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 1];
        let mut fault_handler_override = FaultHandlerOverrideMut::new(&mut buffer).unwrap();

        fault_handler_override.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(fault_handler_override.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 1];
        let mut fault_handler_override = FaultHandlerOverrideMut::new(&mut buffer).unwrap();

        fault_handler_override.set_condition_code(ConditionCode::NakLimitReached);
        fault_handler_override.set_handler_code(HandlerCode::IgnoreError);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_buffer_mut_outlives_view() {
        let mut buffer = OCTETS;
        let octets = FaultHandlerOverrideMut::new(&mut buffer).unwrap().into_buffer_mut();

        assert_eq!(octets, &OCTETS);
    }
}
