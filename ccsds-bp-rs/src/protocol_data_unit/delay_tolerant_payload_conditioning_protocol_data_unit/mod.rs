pub mod data_item_block;
pub mod delay_tolerant_payload_conditioning_protocol_data_unit;
pub mod delay_tolerant_payload_conditioning_protocol_data_unit_header;
pub mod topic_block;

use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

/// CCSDS 734.2-B-1 - E4.2 DTPC PDU Header
pub const VERSION_NUMBER: u8 = 0b00;

/// CCSDS 734.2-B-1 - E4.2 DTPC PDU Header
pub const RESERVED: u8 = 0b0_0000;

/// CCSDS 734.2-B-1 - E4.2 DTPC PDU Header
pub const PROTOCOL_DATA_UNIT_TYPE_DATA: u8 = 0;

/// CCSDS 734.2-B-1 - E4.2 DTPC PDU Header
pub const PROTOCOL_DATA_UNIT_TYPE_ACKNOWLEDGMENT: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DelayTolerantPayloadConditioningProtocolDataUnitError {
    InvalidLength,
    InvalidVersionNumber,
    InvalidReserved,
    InvalidContent,
    InvalidPayloadRecordCount,
    SelfDelimitingNumericValueError(SelfDelimitingNumericValueError),
}

/// CCSDS 734.2-B-1 - E4.2 DTPC PDU Header
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolDataUnitType {
    Data,
    Acknowledgment,
}

impl From<ProtocolDataUnitType> for u8 {
    fn from(protocol_data_unit_type: ProtocolDataUnitType) -> Self {
        match protocol_data_unit_type {
            ProtocolDataUnitType::Data => PROTOCOL_DATA_UNIT_TYPE_DATA,
            ProtocolDataUnitType::Acknowledgment => PROTOCOL_DATA_UNIT_TYPE_ACKNOWLEDGMENT,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::PROTOCOL_DATA_UNIT_TYPE_ACKNOWLEDGMENT;
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::PROTOCOL_DATA_UNIT_TYPE_DATA;
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::ProtocolDataUnitType;

    #[test]
    fn converts_protocol_data_unit_types() {
        assert_eq!(u8::from(ProtocolDataUnitType::Data), PROTOCOL_DATA_UNIT_TYPE_DATA);
        assert_eq!(u8::from(ProtocolDataUnitType::Acknowledgment), PROTOCOL_DATA_UNIT_TYPE_ACKNOWLEDGMENT);
    }
}
