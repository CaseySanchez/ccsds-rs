pub mod communications_link_control_word;
pub mod communications_link_control_word_mut;

/// CCSDS 232.0-B-4 - 4.2.1.1 General
pub const COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH: usize = 4;

/// CCSDS 232.0-B-4 - 4.2.1.2 Control Word Type
pub const CONTROL_WORD_TYPE: u8 = 0b0;

/// CCSDS 232.0-B-4 - 4.2.1.3 CLCW Version Number
pub const COMMUNICATIONS_LINK_CONTROL_WORD_VERSION_NUMBER: u8 = 0b00;

/// CCSDS 232.0-B-4 - 4.2.1.4 Status Field
pub const STATUS_FIELD_MAXIMUM: u8 = 0b111;

/// CCSDS 232.0-B-4 - 4.2.1.5 COP in Effect
pub const COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_COMMUNICATIONS_OPERATION_PROCEDURE_1: u8 = 0b01;

/// CCSDS 232.0-B-4 - 4.2.1.5 COP in Effect
pub const COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_MAXIMUM: u8 = 0b11;

/// CCSDS 232.0-B-4 - 4.2.1.6 Virtual Channel Identification
pub const VIRTUAL_CHANNEL_IDENTIFICATION_MAXIMUM: u8 = 0b11_1111;

/// CCSDS 232.0-B-4 - 4.2.1.7 Reserved Spare
pub const RESERVED_SPARE: u8 = 0b00;

/// CCSDS 232.0-B-4 - 4.2.1.9 FARM-B Counter
pub const FARM_B_COUNTER_MAXIMUM: u8 = 0b11;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommunicationsLinkControlWordError {
    InvalidLength,
    InvalidControlWordType,
    InvalidCommunicationsLinkControlWordVersionNumber,
    InvalidReservedSpare,
    InvalidStatusField,
    InvalidCommunicationsOperationProcedureInEffect,
    InvalidVirtualChannelIdentification,
    InvalidFarmBCounter,
}

/// CCSDS 232.0-B-4 - 4.2.1 Communications Link Control Word
pub(crate) fn validate_communications_link_control_word(buffer: &[u8]) -> Result<(), CommunicationsLinkControlWordError> {
    if buffer.len() != COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH {
        return Err(CommunicationsLinkControlWordError::InvalidLength);
    }

    if (buffer[0] & 0b1000_0000) >> 7 != CONTROL_WORD_TYPE {
        return Err(CommunicationsLinkControlWordError::InvalidControlWordType);
    }

    if (buffer[0] & 0b0110_0000) >> 5 != COMMUNICATIONS_LINK_CONTROL_WORD_VERSION_NUMBER {
        return Err(CommunicationsLinkControlWordError::InvalidCommunicationsLinkControlWordVersionNumber);
    }

    if buffer[1] & 0b0000_0011 != RESERVED_SPARE || buffer[2] & 0b0000_0001 != 0 {
        return Err(CommunicationsLinkControlWordError::InvalidReservedSpare);
    }

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::communications_link_control_word::CommunicationsLinkControlWordError;
    use crate::protocol_data_unit::communications_link_control_word::validate_communications_link_control_word;

    #[test]
    fn validates_fixed_fields() {
        assert_eq!(validate_communications_link_control_word(&[0x01, 0x00, 0x00, 0x00]), Ok(()));
        assert_eq!(validate_communications_link_control_word(&[0x01, 0x00, 0x00]), Err(CommunicationsLinkControlWordError::InvalidLength));
        assert_eq!(validate_communications_link_control_word(&[0x81, 0x00, 0x00, 0x00]), Err(CommunicationsLinkControlWordError::InvalidControlWordType));
        assert_eq!(validate_communications_link_control_word(&[0x21, 0x00, 0x00, 0x00]), Err(CommunicationsLinkControlWordError::InvalidCommunicationsLinkControlWordVersionNumber));
        assert_eq!(validate_communications_link_control_word(&[0x01, 0x01, 0x00, 0x00]), Err(CommunicationsLinkControlWordError::InvalidReservedSpare));
        assert_eq!(validate_communications_link_control_word(&[0x01, 0x00, 0x01, 0x00]), Err(CommunicationsLinkControlWordError::InvalidReservedSpare));
    }
}
