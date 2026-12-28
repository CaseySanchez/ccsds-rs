use core::convert::Infallible;

use ccsds_io_rs::framing::DataUnitLength;
use ccsds_io_rs::framing::Framing;

use crate::protocol_data_unit::application_ams_message::CHECKSUM_LENGTH;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::application_ams_message_header::ApplicationAmsMessageHeader;

/// Frames AAMS messages in an octet stream by their application data length and checksum flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ApplicationAmsMessageFraming;

impl Framing for ApplicationAmsMessageFraming {
    type Error = Infallible;

    fn minimum_buffer_length(&self) -> usize {
        APPLICATION_AMS_MESSAGE_HEADER_LENGTH
    }

    /// CCSDS 735.1-B-1 - 5.2.1 General
    fn data_unit_length(&self, octets: &[u8]) -> Result<DataUnitLength, Self::Error> {
        let application_ams_message_header_buffer = match octets.get(..APPLICATION_AMS_MESSAGE_HEADER_LENGTH) {
            Some(application_ams_message_header_buffer) => application_ams_message_header_buffer,
            None => return Ok(DataUnitLength::Incomplete(APPLICATION_AMS_MESSAGE_HEADER_LENGTH)),
        };

        let application_ams_message_header = match ApplicationAmsMessageHeader::new(application_ams_message_header_buffer) {
            Ok(application_ams_message_header) => application_ams_message_header,
            Err(_) => unreachable!(),
        };

        let mut application_ams_message_length = APPLICATION_AMS_MESSAGE_HEADER_LENGTH + usize::from(application_ams_message_header.application_data_length());

        if application_ams_message_header.checksum_flag() {
            application_ams_message_length += CHECKSUM_LENGTH;
        }

        Ok(DataUnitLength::Complete(application_ams_message_length))
    }
}

#[cfg(test)]
mod test {
    use ccsds_io_rs::framing::DataUnitLength;
    use ccsds_io_rs::framing::Framing;

    use crate::protocol_data_unit::application_ams_message::application_ams_message_framing::ApplicationAmsMessageFraming;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::APPLICATION_AMS_MESSAGE_HEADER_LENGTH;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::application_ams_message_header_mut::ApplicationAmsMessageHeaderMut;

    fn header(application_data_length: u16, checksum_flag: bool) -> [u8; APPLICATION_AMS_MESSAGE_HEADER_LENGTH] {
        let mut buffer = [0u8; APPLICATION_AMS_MESSAGE_HEADER_LENGTH];
        let mut application_ams_message_header = ApplicationAmsMessageHeaderMut::new(&mut buffer).unwrap();

        application_ams_message_header.set_application_data_length(application_data_length);
        application_ams_message_header.set_checksum_flag(checksum_flag);

        buffer
    }

    #[test]
    fn reads_the_length_from_the_header() {
        assert_eq!(ApplicationAmsMessageFraming.minimum_buffer_length(), 16);
        assert_eq!(ApplicationAmsMessageFraming.data_unit_length(&header(0, false)), Ok(DataUnitLength::Complete(16)));
        assert_eq!(ApplicationAmsMessageFraming.data_unit_length(&header(300, false)), Ok(DataUnitLength::Complete(316)));
        assert_eq!(ApplicationAmsMessageFraming.data_unit_length(&header(300, true)), Ok(DataUnitLength::Complete(318)));
    }

    #[test]
    fn needs_the_whole_header() {
        for length in 0..APPLICATION_AMS_MESSAGE_HEADER_LENGTH {
            assert_eq!(ApplicationAmsMessageFraming.data_unit_length(&header(5, true)[..length]), Ok(DataUnitLength::Incomplete(16)));
        }
    }
}
