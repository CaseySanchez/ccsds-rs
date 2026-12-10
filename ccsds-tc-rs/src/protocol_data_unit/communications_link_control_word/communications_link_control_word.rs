use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH;
use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_LINK_CONTROL_WORD_VERSION_NUMBER;
use crate::protocol_data_unit::communications_link_control_word::CONTROL_WORD_TYPE;
use crate::protocol_data_unit::communications_link_control_word::RESERVED_SPARE;

pub use crate::protocol_data_unit::communications_link_control_word::CommunicationsLinkControlWordError;

/// CCSDS 232.0-B-4 - 4.2.1 Communications Link Control Word
pub struct CommunicationsLinkControlWord<'a> {
    pub buffer: &'a [u8],
}

impl<'a> CommunicationsLinkControlWord<'a> {
    /// CCSDS 232.0-B-4 - 4.2.1.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, CommunicationsLinkControlWordError> {
        if buffer.len() != COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH {
            return Err(CommunicationsLinkControlWordError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 232.0-B-4 - 4.2.1 Communications Link Control Word
    pub fn validate(&self) -> Result<(), CommunicationsLinkControlWordError> {
        if self.control_word_type() != CONTROL_WORD_TYPE {
            return Err(CommunicationsLinkControlWordError::InvalidControlWordType);
        }

        if self.communications_link_control_word_version_number() != COMMUNICATIONS_LINK_CONTROL_WORD_VERSION_NUMBER {
            return Err(CommunicationsLinkControlWordError::InvalidCommunicationsLinkControlWordVersionNumber);
        }

        if self.buffer[1] & 0b0000_0011 != RESERVED_SPARE || self.buffer[2] & 0b0000_0001 != 0 {
            return Err(CommunicationsLinkControlWordError::InvalidReservedSpare);
        }

        Ok(())
    }

    /// CCSDS 232.0-B-4 - 4.2.1.2 Control Word Type
    pub fn control_word_type(&self) -> u8 {
        (self.buffer[0] & 0b1000_0000) >> 7
    }

    /// CCSDS 232.0-B-4 - 4.2.1.3 CLCW Version Number
    pub fn communications_link_control_word_version_number(&self) -> u8 {
        (self.buffer[0] & 0b0110_0000) >> 5
    }

    /// CCSDS 232.0-B-4 - 4.2.1.4 Status Field
    pub fn status_field(&self) -> u8 {
        (self.buffer[0] & 0b0001_1100) >> 2
    }

    /// CCSDS 232.0-B-4 - 4.2.1.5 COP in Effect
    pub fn communications_operation_procedure_in_effect(&self) -> u8 {
        self.buffer[0] & 0b0000_0011
    }

    /// CCSDS 232.0-B-4 - 4.2.1.6 Virtual Channel Identification
    pub fn virtual_channel_identification(&self) -> u8 {
        (self.buffer[1] & 0b1111_1100) >> 2
    }

    /// CCSDS 232.0-B-4 - 4.2.1.8.2 No RF Available Flag
    pub fn no_radio_frequency_available_flag(&self) -> bool {
        self.buffer[2] & 0b1000_0000 != 0
    }

    /// CCSDS 232.0-B-4 - 4.2.1.8.3 No Bit Lock Flag
    pub fn no_bit_lock_flag(&self) -> bool {
        self.buffer[2] & 0b0100_0000 != 0
    }

    /// CCSDS 232.0-B-4 - 4.2.1.8.4 Lockout Flag
    pub fn lockout_flag(&self) -> bool {
        self.buffer[2] & 0b0010_0000 != 0
    }

    /// CCSDS 232.0-B-4 - 4.2.1.8.5 Wait Flag
    pub fn wait_flag(&self) -> bool {
        self.buffer[2] & 0b0001_0000 != 0
    }

    /// CCSDS 232.0-B-4 - 4.2.1.8.6 Retransmit Flag
    pub fn retransmit_flag(&self) -> bool {
        self.buffer[2] & 0b0000_1000 != 0
    }

    /// CCSDS 232.0-B-4 - 4.2.1.9 FARM-B Counter
    pub fn farm_b_counter(&self) -> u8 {
        (self.buffer[2] & 0b0000_0110) >> 1
    }

    /// CCSDS 232.0-B-4 - 4.2.1.11 Report Value
    pub fn report_value(&self) -> u8 {
        self.buffer[3]
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::communications_link_control_word::communications_link_control_word::CommunicationsLinkControlWord;
    use crate::protocol_data_unit::communications_link_control_word::communications_link_control_word::CommunicationsLinkControlWordError;

    #[test]
    fn decodes_fields() {
        let buffer = [0b0001_0101, 0b1010_1000, 0b1010_1100, 0x5A];

        let communications_link_control_word = match CommunicationsLinkControlWord::new(&buffer) {
            Ok(communications_link_control_word) => communications_link_control_word,
            Err(_) => panic!("invalid communications link control word"),
        };

        assert_eq!(communications_link_control_word.control_word_type(), 0);
        assert_eq!(communications_link_control_word.communications_link_control_word_version_number(), 0);
        assert_eq!(communications_link_control_word.status_field(), 0b101);
        assert_eq!(communications_link_control_word.communications_operation_procedure_in_effect(), 0b01);
        assert_eq!(communications_link_control_word.virtual_channel_identification(), 0b10_1010);
        assert!(communications_link_control_word.no_radio_frequency_available_flag());
        assert!(!communications_link_control_word.no_bit_lock_flag());
        assert!(communications_link_control_word.lockout_flag());
        assert!(!communications_link_control_word.wait_flag());
        assert!(communications_link_control_word.retransmit_flag());
        assert_eq!(communications_link_control_word.farm_b_counter(), 0b10);
        assert_eq!(communications_link_control_word.report_value(), 0x5A);
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(CommunicationsLinkControlWord::new(&[0x01, 0x00, 0x00]), Err(CommunicationsLinkControlWordError::InvalidLength)));
    }

    #[test]
    fn validates_fields() {
        let cases = [
            ([0x01, 0x00, 0x00, 0x00], Ok(())),
            ([0x81, 0x00, 0x00, 0x00], Err(CommunicationsLinkControlWordError::InvalidControlWordType)),
            ([0x21, 0x00, 0x00, 0x00], Err(CommunicationsLinkControlWordError::InvalidCommunicationsLinkControlWordVersionNumber)),
            ([0x01, 0x01, 0x00, 0x00], Err(CommunicationsLinkControlWordError::InvalidReservedSpare)),
            ([0x01, 0x00, 0x01, 0x00], Err(CommunicationsLinkControlWordError::InvalidReservedSpare)),
        ];

        for (buffer, expected) in cases {
            match CommunicationsLinkControlWord::new(&buffer) {
                Ok(communications_link_control_word) => assert_eq!(communications_link_control_word.validate(), expected),
                Err(_) => panic!("invalid communications link control word length"),
            }
        }
    }
}
