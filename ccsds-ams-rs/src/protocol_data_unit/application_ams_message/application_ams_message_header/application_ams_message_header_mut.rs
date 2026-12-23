pub use crate::protocol_data_unit::application_ams_message::application_ams_message_header::ApplicationAmsMessageHeaderError;
pub use crate::protocol_data_unit::application_ams_message::application_ams_message_header::MessageType;

use crate::protocol_data_unit::application_ams_message::application_ams_message_header::APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::APPLICATION_DATA_LENGTH_MAXIMUM;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::MESSAGE_TYPE_MAXIMUM;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::PRIORITY_MAXIMUM;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::PRIORITY_MINIMUM;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::RESERVED;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::SOURCE_CONTINUUM_NUMBER_MAXIMUM;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::VERSION_NUMBER_APPLICATION_AMS;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::VERSION_NUMBER_MAXIMUM;

/// CCSDS 735.1-B-1 - 5.2.1 General
pub struct ApplicationAmsMessageHeaderMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> ApplicationAmsMessageHeaderMut<'a> {
    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, ApplicationAmsMessageHeaderError> {
        if buffer.len() != APPLICATION_AMS_MESSAGE_HEADER_LENGTH {
            return Err(ApplicationAmsMessageHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn validate(&self) -> Result<(), ApplicationAmsMessageHeaderError> {
        if self.version_number() != VERSION_NUMBER_APPLICATION_AMS {
            return Err(ApplicationAmsMessageHeaderError::InvalidVersionNumber);
        }

        if let MessageType::Reserved(_) = self.message_type() {
            return Err(ApplicationAmsMessageHeaderError::InvalidMessageType);
        }

        if self.priority() < PRIORITY_MINIMUM {
            return Err(ApplicationAmsMessageHeaderError::InvalidPriority);
        }

        if self.reserved() != RESERVED {
            return Err(ApplicationAmsMessageHeaderError::InvalidReserved);
        }

        if self.application_data_length() > APPLICATION_DATA_LENGTH_MAXIMUM {
            return Err(ApplicationAmsMessageHeaderError::InvalidApplicationDataLength);
        }

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn version_number(&self) -> u8 {
        let mut version_number = 0u8;

        version_number |= (self.buffer[0] & 0b1100_0000) >> 6;

        version_number
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn message_type(&self) -> MessageType {
        let mut message_type = 0u8;

        message_type |= (self.buffer[0] & 0b0011_0000) >> 4;

        MessageType::from(message_type)
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn priority(&self) -> u8 {
        let mut priority = 0u8;

        priority |= self.buffer[0] & 0b0000_1111;

        priority
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn flow_label(&self) -> u8 {
        let mut flow_label = 0u8;

        flow_label |= self.buffer[1];

        flow_label
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn checksum_flag(&self) -> bool {
        let mut checksum_flag = 0u8;

        checksum_flag |= self.buffer[2] & 0b1000_0000;

        checksum_flag != 0
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn source_continuum_number(&self) -> u16 {
        let mut source_continuum_number = 0u16;

        source_continuum_number |= ((self.buffer[2] & 0b0111_1111) as u16) << 8;
        source_continuum_number |= self.buffer[3] as u16;

        source_continuum_number
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn source_unit_number(&self) -> u16 {
        let mut source_unit_number = 0u16;

        source_unit_number |= (self.buffer[4] as u16) << 8;
        source_unit_number |= self.buffer[5] as u16;

        source_unit_number
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn source_module_number(&self) -> u8 {
        let mut source_module_number = 0u8;

        source_module_number |= self.buffer[6];

        source_module_number
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn reserved(&self) -> u8 {
        let mut reserved = 0u8;

        reserved |= self.buffer[7];

        reserved
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn context_number(&self) -> u32 {
        let mut context_number = 0u32;

        context_number |= (self.buffer[8] as u32) << 24;
        context_number |= (self.buffer[9] as u32) << 16;
        context_number |= (self.buffer[10] as u32) << 8;
        context_number |= self.buffer[11] as u32;

        context_number
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn message_subject_number(&self) -> i16 {
        let mut message_subject_number = 0u16;

        message_subject_number |= (self.buffer[12] as u16) << 8;
        message_subject_number |= self.buffer[13] as u16;

        message_subject_number as i16
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn application_data_length(&self) -> u16 {
        let mut application_data_length = 0u16;

        application_data_length |= (self.buffer[14] as u16) << 8;
        application_data_length |= self.buffer[15] as u16;

        application_data_length
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn set_version_number(&mut self, version_number: u8) -> Result<(), ApplicationAmsMessageHeaderError> {
        if version_number > VERSION_NUMBER_MAXIMUM {
            return Err(ApplicationAmsMessageHeaderError::InvalidVersionNumber);
        }

        self.buffer[0] &= !0b1100_0000;
        self.buffer[0] |= (version_number << 6) & 0b1100_0000;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn set_message_type(&mut self, message_type: MessageType) -> Result<(), ApplicationAmsMessageHeaderError> {
        let message_type = u8::from(message_type);

        if message_type > MESSAGE_TYPE_MAXIMUM {
            return Err(ApplicationAmsMessageHeaderError::InvalidMessageType);
        }

        self.buffer[0] &= !0b0011_0000;
        self.buffer[0] |= (message_type << 4) & 0b0011_0000;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn set_priority(&mut self, priority: u8) -> Result<(), ApplicationAmsMessageHeaderError> {
        if priority > PRIORITY_MAXIMUM {
            return Err(ApplicationAmsMessageHeaderError::InvalidPriority);
        }

        self.buffer[0] &= !0b0000_1111;
        self.buffer[0] |= priority & 0b0000_1111;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn set_flow_label(&mut self, flow_label: u8) {
        self.buffer[1] = flow_label;
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn set_checksum_flag(&mut self, checksum_flag: bool) {
        if checksum_flag {
            self.buffer[2] |= 0b1000_0000;
        } else {
            self.buffer[2] &= !0b1000_0000;
        }
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn set_source_continuum_number(&mut self, source_continuum_number: u16) -> Result<(), ApplicationAmsMessageHeaderError> {
        if source_continuum_number > SOURCE_CONTINUUM_NUMBER_MAXIMUM {
            return Err(ApplicationAmsMessageHeaderError::InvalidSourceContinuumNumber);
        }

        self.buffer[2] &= !0b0111_1111;
        self.buffer[2] |= ((source_continuum_number >> 8) as u8) & 0b0111_1111;
        self.buffer[3] = source_continuum_number as u8;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn set_source_unit_number(&mut self, source_unit_number: u16) {
        self.buffer[4] = (source_unit_number >> 8) as u8;
        self.buffer[5] = source_unit_number as u8;
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn set_source_module_number(&mut self, source_module_number: u8) {
        self.buffer[6] = source_module_number;
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn set_reserved(&mut self, reserved: u8) {
        self.buffer[7] = reserved;
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn set_context_number(&mut self, context_number: u32) {
        self.buffer[8] = (context_number >> 24) as u8;
        self.buffer[9] = (context_number >> 16) as u8;
        self.buffer[10] = (context_number >> 8) as u8;
        self.buffer[11] = context_number as u8;
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn set_message_subject_number(&mut self, message_subject_number: i16) {
        let message_subject_number = message_subject_number as u16;

        self.buffer[12] = (message_subject_number >> 8) as u8;
        self.buffer[13] = message_subject_number as u8;
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn set_application_data_length(&mut self, application_data_length: u16) {
        self.buffer[14] = (application_data_length >> 8) as u8;
        self.buffer[15] = application_data_length as u8;
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::ApplicationAmsMessageHeaderError;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::MessageType;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::application_ams_message_header_mut::ApplicationAmsMessageHeaderMut;

    #[test]
    fn writes_each_field() {
        let mut buffer = [0u8; APPLICATION_AMS_MESSAGE_HEADER_LENGTH];
        let mut application_ams_message_header_mut = ApplicationAmsMessageHeaderMut::new(&mut buffer).unwrap();

        assert_eq!(application_ams_message_header_mut.set_version_number(0), Ok(()));
        assert_eq!(application_ams_message_header_mut.set_message_type(MessageType::Reply), Ok(()));
        assert_eq!(application_ams_message_header_mut.set_priority(15), Ok(()));
        application_ams_message_header_mut.set_flow_label(0xA5);
        application_ams_message_header_mut.set_checksum_flag(true);
        assert_eq!(application_ams_message_header_mut.set_source_continuum_number(0x7FFF), Ok(()));
        application_ams_message_header_mut.set_source_unit_number(0x1234);
        application_ams_message_header_mut.set_source_module_number(0x56);
        application_ams_message_header_mut.set_reserved(0);
        application_ams_message_header_mut.set_context_number(0x89AB_CDEF);
        application_ams_message_header_mut.set_message_subject_number(-3);
        application_ams_message_header_mut.set_application_data_length(65000);

        assert_eq!(application_ams_message_header_mut.version_number(), 0);
        assert_eq!(application_ams_message_header_mut.message_type(), MessageType::Reply);
        assert_eq!(application_ams_message_header_mut.priority(), 15);
        assert_eq!(application_ams_message_header_mut.flow_label(), 0xA5);
        assert!(application_ams_message_header_mut.checksum_flag());
        assert_eq!(application_ams_message_header_mut.source_continuum_number(), 0x7FFF);
        assert_eq!(application_ams_message_header_mut.source_unit_number(), 0x1234);
        assert_eq!(application_ams_message_header_mut.source_module_number(), 0x56);
        assert_eq!(application_ams_message_header_mut.reserved(), 0);
        assert_eq!(application_ams_message_header_mut.context_number(), 0x89AB_CDEF);
        assert_eq!(application_ams_message_header_mut.message_subject_number(), -3);
        assert_eq!(application_ams_message_header_mut.application_data_length(), 65000);
    }

    #[test]
    fn rejects_out_of_range_values() {
        let mut buffer = [0u8; APPLICATION_AMS_MESSAGE_HEADER_LENGTH];
        let mut application_ams_message_header_mut = ApplicationAmsMessageHeaderMut::new(&mut buffer).unwrap();

        assert_eq!(application_ams_message_header_mut.set_version_number(4), Err(ApplicationAmsMessageHeaderError::InvalidVersionNumber));
        assert_eq!(application_ams_message_header_mut.set_message_type(MessageType::Reserved(4)), Err(ApplicationAmsMessageHeaderError::InvalidMessageType));
        assert_eq!(application_ams_message_header_mut.set_priority(16), Err(ApplicationAmsMessageHeaderError::InvalidPriority));
        assert_eq!(application_ams_message_header_mut.set_source_continuum_number(0x8000), Err(ApplicationAmsMessageHeaderError::InvalidSourceContinuumNumber));
    }

    #[test]
    fn rejects_invalid_length() {
        let mut buffer = [0u8; 17];

        assert_eq!(ApplicationAmsMessageHeaderMut::new(&mut buffer).err(), Some(ApplicationAmsMessageHeaderError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let mut buffer = [0u8; APPLICATION_AMS_MESSAGE_HEADER_LENGTH];
        let expected = buffer;
        let mut application_ams_message_header_mut = ApplicationAmsMessageHeaderMut::new(&mut buffer).unwrap();

        assert_eq!(application_ams_message_header_mut.buffer(), &expected[..]);

        application_ams_message_header_mut.buffer_mut()[0] = 0xFF;

        assert_eq!(application_ams_message_header_mut.buffer()[0], 0xFF);
    }

    #[test]
    fn into_buffer_mut_outlives_application_ams_message_header_mut() {
        let mut buffer = [0u8; APPLICATION_AMS_MESSAGE_HEADER_LENGTH];
        let application_ams_message_header_buffer = ApplicationAmsMessageHeaderMut::new(&mut buffer).unwrap().into_buffer_mut();

        application_ams_message_header_buffer.copy_from_slice(&[0b0010_0001, 0x07, 0b1000_0000, 0x02, 0x00, 0x03, 0x04, 0x00, 0x00, 0x00, 0x00, 0x05, 0xFF, 0xFF, 0x00, 0x01]);

        assert_eq!(buffer, [0b0010_0001, 0x07, 0b1000_0000, 0x02, 0x00, 0x03, 0x04, 0x00, 0x00, 0x00, 0x00, 0x05, 0xFF, 0xFF, 0x00, 0x01]);
    }
}
