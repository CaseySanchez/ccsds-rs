use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH;
use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_LINK_CONTROL_WORD_VERSION_NUMBER;
use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_MAXIMUM;
use crate::protocol_data_unit::communications_link_control_word::CONTROL_WORD_TYPE;
use crate::protocol_data_unit::communications_link_control_word::FARM_B_COUNTER_MAXIMUM;
use crate::protocol_data_unit::communications_link_control_word::RESERVED_SPARE_1;
use crate::protocol_data_unit::communications_link_control_word::RESERVED_SPARE_2;
use crate::protocol_data_unit::communications_link_control_word::STATUS_FIELD_MAXIMUM;
use crate::protocol_data_unit::communications_link_control_word::VIRTUAL_CHANNEL_IDENTIFICATION_MAXIMUM;

pub use crate::protocol_data_unit::communications_link_control_word::CommunicationsLinkControlWordError;

/// CCSDS 232.0-B-4 - 4.2.1 Communications Link Control Word
pub struct CommunicationsLinkControlWordMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> CommunicationsLinkControlWordMut<'a> {
    /// CCSDS 232.0-B-4 - 4.2.1.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, CommunicationsLinkControlWordError> {
        if buffer.len() != COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH {
            return Err(CommunicationsLinkControlWordError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 232.0-B-4 - 4.2.1 Communications Link Control Word
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 232.0-B-4 - 4.2.1 Communications Link Control Word
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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

    /// CCSDS 232.0-B-4 - 4.2.1.4 Status Field
    pub fn set_status_field(&mut self, status_field: u8) -> Result<(), CommunicationsLinkControlWordError> {
        if status_field > STATUS_FIELD_MAXIMUM {
            return Err(CommunicationsLinkControlWordError::InvalidStatusField);
        }

        self.buffer[0] &= !0b0001_1100;
        self.buffer[0] |= (status_field << 2) & 0b0001_1100;

        Ok(())
    }

    /// CCSDS 232.0-B-4 - 4.2.1.5 COP in Effect
    pub fn set_communications_operation_procedure_in_effect(&mut self, communications_operation_procedure_in_effect: u8) -> Result<(), CommunicationsLinkControlWordError> {
        if communications_operation_procedure_in_effect > COMMUNICATIONS_OPERATION_PROCEDURE_IN_EFFECT_MAXIMUM {
            return Err(CommunicationsLinkControlWordError::InvalidCommunicationsOperationProcedureInEffect);
        }

        self.buffer[0] &= !0b0000_0011;
        self.buffer[0] |= communications_operation_procedure_in_effect & 0b0000_0011;

        Ok(())
    }

    /// CCSDS 232.0-B-4 - 4.2.1.6 Virtual Channel Identification
    pub fn set_virtual_channel_identification(&mut self, virtual_channel_identification: u8) -> Result<(), CommunicationsLinkControlWordError> {
        if virtual_channel_identification > VIRTUAL_CHANNEL_IDENTIFICATION_MAXIMUM {
            return Err(CommunicationsLinkControlWordError::InvalidVirtualChannelIdentification);
        }

        self.buffer[1] &= !0b1111_1100;
        self.buffer[1] |= (virtual_channel_identification << 2) & 0b1111_1100;

        Ok(())
    }

    /// CCSDS 232.0-B-4 - 4.2.1.8.2 No RF Available Flag
    pub fn set_no_radio_frequency_available_flag(&mut self, no_radio_frequency_available_flag: bool) {
        self.set_flag(0b1000_0000, no_radio_frequency_available_flag);
    }

    /// CCSDS 232.0-B-4 - 4.2.1.8.3 No Bit Lock Flag
    pub fn set_no_bit_lock_flag(&mut self, no_bit_lock_flag: bool) {
        self.set_flag(0b0100_0000, no_bit_lock_flag);
    }

    /// CCSDS 232.0-B-4 - 4.2.1.8.4 Lockout Flag
    pub fn set_lockout_flag(&mut self, lockout_flag: bool) {
        self.set_flag(0b0010_0000, lockout_flag);
    }

    /// CCSDS 232.0-B-4 - 4.2.1.8.5 Wait Flag
    pub fn set_wait_flag(&mut self, wait_flag: bool) {
        self.set_flag(0b0001_0000, wait_flag);
    }

    /// CCSDS 232.0-B-4 - 4.2.1.8.6 Retransmit Flag
    pub fn set_retransmit_flag(&mut self, retransmit_flag: bool) {
        self.set_flag(0b0000_1000, retransmit_flag);
    }

    /// CCSDS 232.0-B-4 - 4.2.1.9 FARM-B Counter
    pub fn set_farm_b_counter(&mut self, farm_b_counter: u8) -> Result<(), CommunicationsLinkControlWordError> {
        if farm_b_counter > FARM_B_COUNTER_MAXIMUM {
            return Err(CommunicationsLinkControlWordError::InvalidFarmBCounter);
        }

        self.buffer[2] &= !0b0000_0110;
        self.buffer[2] |= (farm_b_counter << 1) & 0b0000_0110;

        Ok(())
    }

    /// CCSDS 232.0-B-4 - 4.2.1.11 Report Value
    pub fn set_report_value(&mut self, report_value: u8) {
        self.buffer[3] = report_value;
    }

    /// CCSDS 232.0-B-4 - 4.2.1.8 Flags
    fn set_flag(&mut self, mask: u8, flag: bool) {
        if flag {
            self.buffer[2] |= mask;
        } else {
            self.buffer[2] &= !mask;
        }
    }

    /// CCSDS 232.0-B-4 - 4.2.1 Communications Link Control Word
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::communications_link_control_word::COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH;
    use crate::protocol_data_unit::communications_link_control_word::communications_link_control_word_mut::CommunicationsLinkControlWordError;
    use crate::protocol_data_unit::communications_link_control_word::communications_link_control_word_mut::CommunicationsLinkControlWordMut;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8; 4];

        let mut communications_link_control_word = match CommunicationsLinkControlWordMut::new(&mut buffer) {
            Ok(communications_link_control_word) => communications_link_control_word,
            Err(_) => panic!("invalid communications link control word"),
        };

        assert_eq!(communications_link_control_word.set_status_field(0b101), Ok(()));
        assert_eq!(communications_link_control_word.set_communications_operation_procedure_in_effect(0b01), Ok(()));
        assert_eq!(communications_link_control_word.set_virtual_channel_identification(0b10_1010), Ok(()));

        communications_link_control_word.set_no_radio_frequency_available_flag(true);
        communications_link_control_word.set_no_bit_lock_flag(true);
        communications_link_control_word.set_no_bit_lock_flag(false);
        communications_link_control_word.set_lockout_flag(true);
        communications_link_control_word.set_wait_flag(false);
        communications_link_control_word.set_retransmit_flag(true);

        assert_eq!(communications_link_control_word.set_farm_b_counter(0b10), Ok(()));

        communications_link_control_word.set_report_value(0x5A);

        assert_eq!(communications_link_control_word.report_value(), 0x5A);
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
        assert_eq!(communications_link_control_word.validate(), Ok(()));
        assert_eq!(buffer, [0b0001_0101, 0b1010_1000, 0b1010_1100, 0x5A]);
    }

    #[test]
    fn rejects_out_of_range_fields() {
        let mut buffer = [0u8; 4];

        let mut communications_link_control_word = match CommunicationsLinkControlWordMut::new(&mut buffer) {
            Ok(communications_link_control_word) => communications_link_control_word,
            Err(_) => panic!("invalid communications link control word"),
        };

        assert_eq!(communications_link_control_word.set_status_field(8), Err(CommunicationsLinkControlWordError::InvalidStatusField));
        assert_eq!(communications_link_control_word.set_communications_operation_procedure_in_effect(4), Err(CommunicationsLinkControlWordError::InvalidCommunicationsOperationProcedureInEffect));
        assert_eq!(communications_link_control_word.set_virtual_channel_identification(64), Err(CommunicationsLinkControlWordError::InvalidVirtualChannelIdentification));
        assert_eq!(communications_link_control_word.set_farm_b_counter(4), Err(CommunicationsLinkControlWordError::InvalidFarmBCounter));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH];

        let mut communications_link_control_word = match CommunicationsLinkControlWordMut::new(&mut buffer) {
            Ok(communications_link_control_word) => communications_link_control_word,
            Err(communications_link_control_word_error) => panic!("invalid communications link control word: {:?}", communications_link_control_word_error),
        };

        assert_eq!(communications_link_control_word.buffer(), &[0u8; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH]);

        communications_link_control_word.buffer_mut().fill(0xFF);

        assert_eq!(communications_link_control_word.buffer(), &[0xFF; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH]);
        assert_eq!(buffer, [0xFF; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_communications_link_control_word_mut() {
        let mut buffer = [0u8; COMMUNICATIONS_LINK_CONTROL_WORD_LENGTH];

        let octets = match CommunicationsLinkControlWordMut::new(&mut buffer) {
            Ok(communications_link_control_word) => communications_link_control_word.into_buffer_mut(),
            Err(communications_link_control_word_error) => panic!("invalid communications link control word: {:?}", communications_link_control_word_error),
        };

        octets.copy_from_slice(&[0b0001_0101, 0b1010_1000, 0b1010_1100, 0x5A]);

        assert_eq!(buffer, [0b0001_0101, 0b1010_1000, 0b1010_1100, 0x5A]);
    }
}
