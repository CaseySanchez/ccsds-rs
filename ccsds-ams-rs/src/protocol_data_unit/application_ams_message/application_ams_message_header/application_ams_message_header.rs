pub use crate::protocol_data_unit::application_ams_message::application_ams_message_header::ApplicationAmsMessageHeaderError;
pub use crate::protocol_data_unit::application_ams_message::application_ams_message_header::MessageType;

use crate::protocol_data_unit::application_ams_message::application_ams_message_header::APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::APPLICATION_DATA_LENGTH_MAXIMUM;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::PRIORITY_MINIMUM;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::RESERVED;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::VERSION_NUMBER_APPLICATION_AMS;

/// CCSDS 735.1-B-1 - 5.2.1 General
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApplicationAmsMessageHeader<'a> {
    buffer: &'a [u8],
}

impl<'a> ApplicationAmsMessageHeader<'a> {
    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, ApplicationAmsMessageHeaderError> {
        if buffer.len() != APPLICATION_AMS_MESSAGE_HEADER_LENGTH {
            return Err(ApplicationAmsMessageHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn buffer(&self) -> &'a [u8] {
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
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::ApplicationAmsMessageHeaderError;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::MessageType;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::application_ams_message_header::ApplicationAmsMessageHeader;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::application_ams_message_header_mut::ApplicationAmsMessageHeaderMut;

    #[test]
    fn reads_each_field() {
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

        let application_ams_message_header = ApplicationAmsMessageHeader::new(&buffer).unwrap();

        assert_eq!(application_ams_message_header.version_number(), 0);
        assert_eq!(application_ams_message_header.message_type(), MessageType::Reply);
        assert_eq!(application_ams_message_header.priority(), 15);
        assert_eq!(application_ams_message_header.flow_label(), 0xA5);
        assert!(application_ams_message_header.checksum_flag());
        assert_eq!(application_ams_message_header.source_continuum_number(), 0x7FFF);
        assert_eq!(application_ams_message_header.source_unit_number(), 0x1234);
        assert_eq!(application_ams_message_header.source_module_number(), 0x56);
        assert_eq!(application_ams_message_header.reserved(), 0);
        assert_eq!(application_ams_message_header.context_number(), 0x89AB_CDEF);
        assert_eq!(application_ams_message_header.message_subject_number(), -3);
        assert_eq!(application_ams_message_header.application_data_length(), 65000);
        assert_eq!(application_ams_message_header.validate(), Ok(()));
    }

    #[test]
    fn reads_header_octets() {
        let buffer = [0b0010_0001, 0x07, 0b1000_0000, 0x02, 0x00, 0x03, 0x04, 0x00, 0x00, 0x00, 0x00, 0x05, 0xFF, 0xFF, 0x00, 0x01];
        let application_ams_message_header = ApplicationAmsMessageHeader::new(&buffer).unwrap();

        assert_eq!(application_ams_message_header.message_type(), MessageType::Reply);
        assert_eq!(application_ams_message_header.priority(), 1);
        assert_eq!(application_ams_message_header.flow_label(), 7);
        assert!(application_ams_message_header.checksum_flag());
        assert_eq!(application_ams_message_header.source_continuum_number(), 2);
        assert_eq!(application_ams_message_header.source_unit_number(), 3);
        assert_eq!(application_ams_message_header.source_module_number(), 4);
        assert_eq!(application_ams_message_header.context_number(), 5);
        assert_eq!(application_ams_message_header.message_subject_number(), -1);
        assert_eq!(application_ams_message_header.application_data_length(), 1);
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(ApplicationAmsMessageHeader::new(&[0u8; 15]).err(), Some(ApplicationAmsMessageHeaderError::InvalidLength));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let valid = [0b0000_1000, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0];

        assert_eq!(ApplicationAmsMessageHeader::new(&valid).unwrap().validate(), Ok(()));

        let mut version_number = valid;
        version_number[0] |= 0b0100_0000;
        assert_eq!(ApplicationAmsMessageHeader::new(&version_number).unwrap().validate(), Err(ApplicationAmsMessageHeaderError::InvalidVersionNumber));

        let mut message_type = valid;
        message_type[0] |= 0b0011_0000;
        assert_eq!(ApplicationAmsMessageHeader::new(&message_type).unwrap().validate(), Err(ApplicationAmsMessageHeaderError::InvalidMessageType));

        let mut priority = valid;
        priority[0] &= 0b1111_0000;
        assert_eq!(ApplicationAmsMessageHeader::new(&priority).unwrap().validate(), Err(ApplicationAmsMessageHeaderError::InvalidPriority));

        let mut reserved = valid;
        reserved[7] = 1;
        assert_eq!(ApplicationAmsMessageHeader::new(&reserved).unwrap().validate(), Err(ApplicationAmsMessageHeaderError::InvalidReserved));

        let mut application_data_length = valid;
        application_data_length[14] = 0xFD;
        application_data_length[15] = 0xE9;
        assert_eq!(ApplicationAmsMessageHeader::new(&application_data_length).unwrap().validate(), Err(ApplicationAmsMessageHeaderError::InvalidApplicationDataLength));
    }

    #[test]
    fn returns_buffer() {
        let buffer = [0u8; APPLICATION_AMS_MESSAGE_HEADER_LENGTH];

        assert_eq!(ApplicationAmsMessageHeader::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_buffer_outlives_application_ams_message_header() {
        let buffer = [0b0010_0001, 0x07, 0b1000_0000, 0x02, 0x00, 0x03, 0x04, 0x00, 0x00, 0x00, 0x00, 0x05, 0xFF, 0xFF, 0x00, 0x01];
        let application_ams_message_header_buffer = ApplicationAmsMessageHeader::new(&buffer).unwrap().into_buffer();

        assert_eq!(application_ams_message_header_buffer, &[0b0010_0001, 0x07, 0b1000_0000, 0x02, 0x00, 0x03, 0x04, 0x00, 0x00, 0x00, 0x00, 0x05, 0xFF, 0xFF, 0x00, 0x01][..]);
    }
}
