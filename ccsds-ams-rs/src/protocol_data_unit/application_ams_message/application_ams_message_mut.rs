pub use crate::protocol_data_unit::application_ams_message::ApplicationAmsMessageError;
pub use crate::protocol_data_unit::application_ams_message::application_ams_message_header::application_ams_message_header::ApplicationAmsMessageHeader;
pub use crate::protocol_data_unit::application_ams_message::application_ams_message_header::application_ams_message_header_mut::ApplicationAmsMessageHeaderMut;

use crate::protocol_data_unit::application_ams_message::CHECKSUM_LENGTH;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::APPLICATION_AMS_MESSAGE_HEADER_LENGTH;

/// CCSDS 735.1-B-1 - 5.2.1 General
pub struct ApplicationAmsMessageMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> ApplicationAmsMessageMut<'a> {
    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, ApplicationAmsMessageError> {
        if buffer.len() < APPLICATION_AMS_MESSAGE_HEADER_LENGTH {
            return Err(ApplicationAmsMessageError::InvalidLength);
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
    pub fn validate(&self) -> Result<(), ApplicationAmsMessageError> {
        let application_ams_message_header = self.application_ams_message_header();

        if let Err(application_ams_message_header_error) = application_ams_message_header.validate() {
            return Err(ApplicationAmsMessageError::ApplicationAmsMessageHeaderError(application_ams_message_header_error));
        }

        let mut application_ams_message_length = APPLICATION_AMS_MESSAGE_HEADER_LENGTH + usize::from(application_ams_message_header.application_data_length());

        if application_ams_message_header.checksum_flag() {
            application_ams_message_length += CHECKSUM_LENGTH;
        }

        if self.buffer.len() != application_ams_message_length {
            return Err(ApplicationAmsMessageError::ApplicationDataLengthMismatch);
        }

        let checksum = match self.checksum() {
            Ok(checksum) => checksum,
            Err(application_ams_message_error) => return Err(application_ams_message_error),
        };

        if let Some(checksum) = checksum {
            let computed_checksum = match self.computed_checksum() {
                Ok(computed_checksum) => computed_checksum,
                Err(application_ams_message_error) => return Err(application_ams_message_error),
            };

            if checksum != computed_checksum {
                return Err(ApplicationAmsMessageError::ChecksumMismatch);
            }
        }

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn application_ams_message_header(&self) -> ApplicationAmsMessageHeader<'_> {
        let application_ams_message_header_start = 0;
        let application_ams_message_header_end = APPLICATION_AMS_MESSAGE_HEADER_LENGTH;

        match ApplicationAmsMessageHeader::new(&self.buffer[application_ams_message_header_start..application_ams_message_header_end]) {
            Ok(application_ams_message_header) => application_ams_message_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn application_ams_message_header_mut(&mut self) -> ApplicationAmsMessageHeaderMut<'_> {
        let application_ams_message_header_start = 0;
        let application_ams_message_header_end = APPLICATION_AMS_MESSAGE_HEADER_LENGTH;

        match ApplicationAmsMessageHeaderMut::new(&mut self.buffer[application_ams_message_header_start..application_ams_message_header_end]) {
            Ok(application_ams_message_header) => application_ams_message_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn application_data(&self) -> Result<&[u8], ApplicationAmsMessageError> {
        let application_data_start = APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
        let application_data_end = application_data_start + usize::from(self.application_ams_message_header().application_data_length());

        match self.buffer.get(application_data_start..application_data_end) {
            Some(application_data) => Ok(application_data),
            None => Err(ApplicationAmsMessageError::InvalidLength),
        }
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn application_data_mut(&mut self) -> Result<&mut [u8], ApplicationAmsMessageError> {
        let application_data_start = APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
        let application_data_end = application_data_start + usize::from(self.application_ams_message_header().application_data_length());

        match self.buffer.get_mut(application_data_start..application_data_end) {
            Some(application_data) => Ok(application_data),
            None => Err(ApplicationAmsMessageError::InvalidLength),
        }
    }

    fn checksum_flag(&self) -> bool {
        self.application_ams_message_header().checksum_flag()
    }

    /// CCSDS 735.1-B-1 - 4.1 General
    pub fn checksum(&self) -> Result<Option<u16>, ApplicationAmsMessageError> {
        if !self.checksum_flag() {
            return Ok(None);
        }

        let application_data_start = APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
        let non_checksum_end = application_data_start + usize::from(self.application_ams_message_header().application_data_length());

        let checksum_start = non_checksum_end;
        let checksum_end = checksum_start + CHECKSUM_LENGTH;

        let checksum_field = match self.buffer.get(checksum_start..checksum_end) {
            Some(checksum_field) => checksum_field,
            None => return Err(ApplicationAmsMessageError::InvalidLength),
        };

        let mut checksum = 0u16;

        checksum |= (checksum_field[0] as u16) << 8;
        checksum |= checksum_field[1] as u16;

        Ok(Some(checksum))
    }

    /// CCSDS 735.1-B-1 - 4.1 General
    pub fn computed_checksum(&self) -> Result<u16, ApplicationAmsMessageError> {
        let application_data_start = APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
        let non_checksum_end = application_data_start + usize::from(self.application_ams_message_header().application_data_length());

        let non_checksum_portion = match self.buffer.get(..non_checksum_end) {
            Some(non_checksum_portion) => non_checksum_portion,
            None => return Err(ApplicationAmsMessageError::InvalidLength),
        };

        let mut computed_checksum = 0u16;

        for octets in non_checksum_portion.chunks(2) {
            let mut word = 0u16;

            word |= (octets[0] as u16) << 8;

            if let Some(octet) = octets.get(1) {
                word |= *octet as u16;
            }

            computed_checksum = computed_checksum.wrapping_add(word);
        }

        Ok(computed_checksum)
    }

    /// CCSDS 735.1-B-1 - 4.1 General
    pub fn set_checksum(&mut self, checksum: u16) -> Result<(), ApplicationAmsMessageError> {
        let application_data_start = APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
        let non_checksum_end = application_data_start + usize::from(self.application_ams_message_header().application_data_length());

        let checksum_start = non_checksum_end;
        let checksum_end = checksum_start + CHECKSUM_LENGTH;

        let checksum_field = match self.buffer.get_mut(checksum_start..checksum_end) {
            Some(checksum_field) => checksum_field,
            None => return Err(ApplicationAmsMessageError::InvalidLength),
        };

        checksum_field[0] = (checksum >> 8) as u8;
        checksum_field[1] = checksum as u8;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn into_application_ams_message_header_mut(self) -> ApplicationAmsMessageHeaderMut<'a> {
        let application_ams_message_header_start = 0;
        let application_ams_message_header_end = APPLICATION_AMS_MESSAGE_HEADER_LENGTH;

        let buffer = self.buffer;

        match ApplicationAmsMessageHeaderMut::new(&mut buffer[application_ams_message_header_start..application_ams_message_header_end]) {
            Ok(application_ams_message_header) => application_ams_message_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn into_application_data_mut(self) -> Result<&'a mut [u8], ApplicationAmsMessageError> {
        let application_data_start = APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
        let application_data_end = application_data_start + usize::from(self.application_ams_message_header().application_data_length());

        let buffer = self.buffer;

        match buffer.get_mut(application_data_start..application_data_end) {
            Some(application_data) => Ok(application_data),
            None => Err(ApplicationAmsMessageError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::application_ams_message::ApplicationAmsMessageError;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_mut::ApplicationAmsMessageMut;

    #[test]
    fn writes_header_application_data_and_checksum() {
        let mut buffer = [0u8; 20];
        let mut application_ams_message_mut = ApplicationAmsMessageMut::new(&mut buffer).unwrap();

        application_ams_message_mut.application_ams_message_header_mut().set_priority(1).unwrap();
        application_ams_message_mut.application_ams_message_header_mut().set_checksum_flag(true);
        application_ams_message_mut.application_ams_message_header_mut().set_application_data_length(2);
        application_ams_message_mut.application_data_mut().unwrap().copy_from_slice(&[0x12, 0x34]);

        let computed_checksum = application_ams_message_mut.computed_checksum().unwrap();

        assert_eq!(application_ams_message_mut.set_checksum(computed_checksum), Ok(()));
        assert_eq!(application_ams_message_mut.validate(), Ok(()));
        assert_eq!(application_ams_message_mut.checksum(), Ok(Some(computed_checksum)));
    }

    #[test]
    fn rejects_application_data_beyond_buffer() {
        let mut buffer = [0u8; 16];
        let mut application_ams_message_mut = ApplicationAmsMessageMut::new(&mut buffer).unwrap();

        application_ams_message_mut.application_ams_message_header_mut().set_application_data_length(1);

        assert_eq!(application_ams_message_mut.application_data_mut().err(), Some(ApplicationAmsMessageError::InvalidLength));
        assert_eq!(application_ams_message_mut.set_checksum(0), Err(ApplicationAmsMessageError::InvalidLength));
    }

    #[test]
    fn rejects_invalid_length() {
        let mut buffer = [0u8; 15];

        assert_eq!(ApplicationAmsMessageMut::new(&mut buffer).err(), Some(ApplicationAmsMessageError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let mut buffer = [0u8; APPLICATION_AMS_MESSAGE_HEADER_LENGTH];
        let expected = buffer;
        let mut application_ams_message_mut = ApplicationAmsMessageMut::new(&mut buffer).unwrap();

        assert_eq!(application_ams_message_mut.buffer(), &expected[..]);

        application_ams_message_mut.buffer_mut()[0] = 0xFF;

        assert_eq!(application_ams_message_mut.buffer()[0], 0xFF);
    }

    #[test]
    fn into_subfields_outlive_application_ams_message_mut() {
        let mut buffer = [0u8; 18];
        let mut application_ams_message_header_mut = ApplicationAmsMessageMut::new(&mut buffer).unwrap().into_application_ams_message_header_mut();

        application_ams_message_header_mut.set_application_data_length(2);

        let application_data = ApplicationAmsMessageMut::new(&mut buffer).unwrap().into_application_data_mut().unwrap();

        application_data.copy_from_slice(&[0x12, 0x34]);

        assert_eq!(buffer, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0x12, 0x34]);

        let mut header_only_buffer = [0u8; APPLICATION_AMS_MESSAGE_HEADER_LENGTH];

        ApplicationAmsMessageMut::new(&mut header_only_buffer).unwrap().into_application_ams_message_header_mut().set_application_data_length(1);

        assert_eq!(ApplicationAmsMessageMut::new(&mut header_only_buffer).unwrap().into_application_data_mut().err(), Some(ApplicationAmsMessageError::InvalidLength));
    }
}
