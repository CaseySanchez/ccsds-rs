pub use crate::protocol_data_unit::application_ams_message::ApplicationAmsMessageError;
pub use crate::protocol_data_unit::application_ams_message::application_ams_message_header::application_ams_message_header::ApplicationAmsMessageHeader;

use crate::protocol_data_unit::application_ams_message::CHECKSUM_LENGTH;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::APPLICATION_AMS_MESSAGE_HEADER_LENGTH;

/// CCSDS 735.1-B-1 - 5.2.1 General
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApplicationAmsMessage<'a> {
    buffer: &'a [u8],
}

impl<'a> ApplicationAmsMessage<'a> {
    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, ApplicationAmsMessageError> {
        if buffer.len() < APPLICATION_AMS_MESSAGE_HEADER_LENGTH {
            return Err(ApplicationAmsMessageError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn buffer(&self) -> &'a [u8] {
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
    pub fn application_ams_message_header(&self) -> ApplicationAmsMessageHeader<'a> {
        let application_ams_message_header_start = 0;
        let application_ams_message_header_end = APPLICATION_AMS_MESSAGE_HEADER_LENGTH;

        match ApplicationAmsMessageHeader::new(&self.buffer[application_ams_message_header_start..application_ams_message_header_end]) {
            Ok(application_ams_message_header) => application_ams_message_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn application_data(&self) -> Result<&'a [u8], ApplicationAmsMessageError> {
        let application_data_start = APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
        let application_data_end = application_data_start + usize::from(self.application_ams_message_header().application_data_length());

        match self.buffer.get(application_data_start..application_data_end) {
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

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn into_application_ams_message_header(self) -> ApplicationAmsMessageHeader<'a> {
        let application_ams_message_header_start = 0;
        let application_ams_message_header_end = APPLICATION_AMS_MESSAGE_HEADER_LENGTH;

        match ApplicationAmsMessageHeader::new(&self.buffer[application_ams_message_header_start..application_ams_message_header_end]) {
            Ok(application_ams_message_header) => application_ams_message_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    pub fn into_application_data(self) -> Result<&'a [u8], ApplicationAmsMessageError> {
        let application_data_start = APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
        let application_data_end = application_data_start + usize::from(self.application_ams_message_header().application_data_length());

        match self.buffer.get(application_data_start..application_data_end) {
            Some(application_data) => Ok(application_data),
            None => Err(ApplicationAmsMessageError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::application_ams_message::ApplicationAmsMessageError;
    use crate::protocol_data_unit::application_ams_message::application_ams_message::ApplicationAmsMessage;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::ApplicationAmsMessageHeaderError;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_mut::ApplicationAmsMessageMut;

    const MESSAGE: [u8; 21] = [0b0000_0001, 0, 0b1000_0000, 1, 0, 2, 3, 0, 0, 0, 0, 4, 0, 5, 0, 3, 0xAA, 0xBB, 0xCC, 0, 0];

    fn message_with_checksum() -> [u8; 21] {
        let mut buffer = MESSAGE;
        let mut application_ams_message_mut = ApplicationAmsMessageMut::new(&mut buffer).unwrap();
        let computed_checksum = application_ams_message_mut.computed_checksum().unwrap();

        application_ams_message_mut.set_checksum(computed_checksum).unwrap();

        buffer
    }

    #[test]
    fn reads_application_data_and_checksum() {
        let buffer = message_with_checksum();
        let application_ams_message = ApplicationAmsMessage::new(&buffer).unwrap();

        assert_eq!(application_ams_message.application_data(), Ok(&[0xAA, 0xBB, 0xCC][..]));
        assert_eq!(application_ams_message.checksum(), Ok(Some(0xFACA)));
        assert_eq!(application_ams_message.validate(), Ok(()));
    }

    #[test]
    fn computes_checksum_over_padded_non_checksum_portion() {
        let buffer = MESSAGE;
        let application_ams_message = ApplicationAmsMessage::new(&buffer).unwrap();

        assert_eq!(application_ams_message.computed_checksum(), Ok(0xFACA));
    }

    #[test]
    fn rejects_checksum_mismatch() {
        let mut buffer = message_with_checksum();

        buffer[20] ^= 1;

        assert_eq!(ApplicationAmsMessage::new(&buffer).unwrap().validate(), Err(ApplicationAmsMessageError::ChecksumMismatch));
    }

    #[test]
    fn rejects_application_data_length_mismatch() {
        let buffer = message_with_checksum();

        assert_eq!(ApplicationAmsMessage::new(&buffer[..20]).unwrap().validate(), Err(ApplicationAmsMessageError::ApplicationDataLengthMismatch));
    }

    #[test]
    fn omits_checksum_when_flag_is_clear() {
        let mut buffer = MESSAGE;

        buffer[2] = 0;

        let application_ams_message = ApplicationAmsMessage::new(&buffer[..19]).unwrap();

        assert_eq!(application_ams_message.checksum(), Ok(None));
        assert_eq!(application_ams_message.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_header() {
        let mut buffer = message_with_checksum();

        buffer[0] = 0;

        assert_eq!(ApplicationAmsMessage::new(&buffer).unwrap().validate(), Err(ApplicationAmsMessageError::ApplicationAmsMessageHeaderError(ApplicationAmsMessageHeaderError::InvalidPriority)));
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(ApplicationAmsMessage::new(&MESSAGE[..15]).err(), Some(ApplicationAmsMessageError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let buffer = [0u8; APPLICATION_AMS_MESSAGE_HEADER_LENGTH];

        assert_eq!(ApplicationAmsMessage::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_subfields_outlive_application_ams_message() {
        let buffer = MESSAGE;
        let application_ams_message_header = ApplicationAmsMessage::new(&buffer).unwrap().into_application_ams_message_header();
        let application_data = ApplicationAmsMessage::new(&buffer).unwrap().into_application_data();

        assert_eq!(application_ams_message_header.buffer(), &MESSAGE[..APPLICATION_AMS_MESSAGE_HEADER_LENGTH]);
        assert_eq!(application_data, Ok(&[0xAA, 0xBB, 0xCC][..]));
        assert_eq!(ApplicationAmsMessage::new(&buffer[..APPLICATION_AMS_MESSAGE_HEADER_LENGTH]).unwrap().into_application_data(), Err(ApplicationAmsMessageError::InvalidLength));
    }
}
