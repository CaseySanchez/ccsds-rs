use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH;
use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_LINK_CONTROL_WORD_VERSION_NUMBER;
use crate::protocol_data_unit::communications_link_control_word::CONTROL_WORD_TYPE;
use crate::protocol_data_unit::communications_link_control_word::RESERVED_SPARE_1;
use crate::protocol_data_unit::communications_link_control_word::RESERVED_SPARE_2;

pub use crate::protocol_data_unit::communications_link_control_word::CommunicationsLinkControlWordError;

/// CCSDS 232.0-B-4 - 4.2.1 Communications Link Control Word
pub struct CommunicationsLinkControlWord<'a> {
    buffer: &'a [u8],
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
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 232.0-B-4 - 4.2.1 Communications Link Control Word
    pub fn validate(&self) -> Result<(), CommunicationsLinkControlWordError> {
        if self.control_word_type() != CONTROL_WORD_TYPE {
            return Err(CommunicationsLinkControlWordError::InvalidControlWordType);
        }

        if self.communications_link_control_word_version_number() != COMMUNICATIONS_LINK_CONTROL_WORD_VERSION_NUMBER {
            return Err(CommunicationsLinkControlWordError::InvalidCommunicationsLinkControlWordVersionNumber);
        }

        if self.reserved_spare_1() != RESERVED_SPARE_1 || self.reserved_spare_2() != RESERVED_SPARE_2 {
            return Err(CommunicationsLinkControlWordError::InvalidReservedSpare);
        }

        Ok(())
    }

    /// CCSDS 232.0-B-4 - 4.2.1.2 Control Word Type
    pub fn control_word_type(&self) -> u8 {
        let mut control_word_type = 0u8;

        control_word_type |= (self.buffer[0] & 0b1000_0000) >> 7;

        control_word_type
    }

    /// CCSDS 232.0-B-4 - 4.2.1.3 CLCW Version Number
    pub fn communications_link_control_word_version_number(&self) -> u8 {
        let mut communications_link_control_word_version_number = 0u8;

        communications_link_control_word_version_number |= (self.buffer[0] & 0b0110_0000) >> 5;

        communications_link_control_word_version_number
    }

    /// CCSDS 232.0-B-4 - 4.2.1.4 Status Field
    pub fn status_field(&self) -> u8 {
        let mut status_field = 0u8;

        status_field |= (self.buffer[0] & 0b0001_1100) >> 2;

        status_field
    }

    /// CCSDS 232.0-B-4 - 4.2.1.5 COP in Effect
    pub fn communications_operation_procedure_in_effect(&self) -> u8 {
        let mut communications_operation_procedure_in_effect = 0u8;

        communications_operation_procedure_in_effect |= self.buffer[0] & 0b0000_0011;

        communications_operation_procedure_in_effect
    }

    /// CCSDS 232.0-B-4 - 4.2.1.6 Virtual Channel Identification
    pub fn virtual_channel_identification(&self) -> u8 {
        let mut virtual_channel_identification = 0u8;

        virtual_channel_identification |= (self.buffer[1] & 0b1111_1100) >> 2;

        virtual_channel_identification
    }

    /// CCSDS 232.0-B-4 - 4.2.1.7 Reserved Spare
    pub fn reserved_spare_1(&self) -> u8 {
        let mut reserved_spare_1 = 0u8;

        reserved_spare_1 |= self.buffer[1] & 0b0000_0011;

        reserved_spare_1
    }

    /// CCSDS 232.0-B-4 - 4.2.1.8.2 No RF Available Flag
    pub fn no_radio_frequency_available_flag(&self) -> bool {
        let mut no_radio_frequency_available_flag = 0u8;

        no_radio_frequency_available_flag |= (self.buffer[2] & 0b1000_0000) >> 7;

        no_radio_frequency_available_flag != 0
    }

    /// CCSDS 232.0-B-4 - 4.2.1.8.3 No Bit Lock Flag
    pub fn no_bit_lock_flag(&self) -> bool {
        let mut no_bit_lock_flag = 0u8;

        no_bit_lock_flag |= (self.buffer[2] & 0b0100_0000) >> 6;

        no_bit_lock_flag != 0
    }

    /// CCSDS 232.0-B-4 - 4.2.1.8.4 Lockout Flag
    pub fn lockout_flag(&self) -> bool {
        let mut lockout_flag = 0u8;

        lockout_flag |= (self.buffer[2] & 0b0010_0000) >> 5;

        lockout_flag != 0
    }

    /// CCSDS 232.0-B-4 - 4.2.1.8.5 Wait Flag
    pub fn wait_flag(&self) -> bool {
        let mut wait_flag = 0u8;

        wait_flag |= (self.buffer[2] & 0b0001_0000) >> 4;

        wait_flag != 0
    }

    /// CCSDS 232.0-B-4 - 4.2.1.8.6 Retransmit Flag
    pub fn retransmit_flag(&self) -> bool {
        let mut retransmit_flag = 0u8;

        retransmit_flag |= (self.buffer[2] & 0b0000_1000) >> 3;

        retransmit_flag != 0
    }

    /// CCSDS 232.0-B-4 - 4.2.1.9 FARM-B Counter
    pub fn farm_b_counter(&self) -> u8 {
        let mut farm_b_counter = 0u8;

        farm_b_counter |= (self.buffer[2] & 0b0000_0110) >> 1;

        farm_b_counter
    }

    /// CCSDS 232.0-B-4 - 4.2.1.10 Reserved Spare
    pub fn reserved_spare_2(&self) -> u8 {
        let mut reserved_spare_2 = 0u8;

        reserved_spare_2 |= self.buffer[2] & 0b0000_0001;

        reserved_spare_2
    }

    /// CCSDS 232.0-B-4 - 4.2.1.11 Report Value
    pub fn report_value(&self) -> u8 {
        self.buffer[3]
    }

    /// CCSDS 232.0-B-4 - 4.2.1 Communications Link Control Word
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH;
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
        assert_eq!(communications_link_control_word.reserved_spare_1(), 0b00);
        assert_eq!(communications_link_control_word.reserved_spare_2(), 0b0);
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

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH];

        let octets = match CommunicationsLinkControlWord::new(&buffer) {
            Ok(communications_link_control_word) => communications_link_control_word.buffer(),
            Err(communications_link_control_word_error) => panic!("invalid communications link control word: {:?}", communications_link_control_word_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_communications_link_control_word() {
        let buffer = [0b0001_0101, 0b1010_1000, 0b1010_1100, 0x5A];

        let octets = match CommunicationsLinkControlWord::new(&buffer) {
            Ok(communications_link_control_word) => communications_link_control_word.into_buffer(),
            Err(communications_link_control_word_error) => panic!("invalid communications link control word: {:?}", communications_link_control_word_error),
        };

        assert_eq!(octets, &buffer);
    }
}
