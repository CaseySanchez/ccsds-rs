pub use crate::protocol_data_unit::remote_ams_protocol_data_unit::RemoteAmsProtocolDataUnitError;
pub use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::envelope_header::EnvelopeHeader;

use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ENVELOPE_HEADER_LENGTH;

/// CCSDS 735.1-B-1 - 5.3.2 Remote AMS PDUs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoteAmsProtocolDataUnit<'a> {
    buffer: &'a [u8],
}

impl<'a> RemoteAmsProtocolDataUnit<'a> {
    /// CCSDS 735.1-B-1 - 5.3.2 Remote AMS PDUs
    pub fn new(buffer: &'a [u8]) -> Result<Self, RemoteAmsProtocolDataUnitError> {
        if buffer.len() < ENVELOPE_HEADER_LENGTH {
            return Err(RemoteAmsProtocolDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 735.1-B-1 - 5.3.2 Remote AMS PDUs
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn validate(&self) -> Result<(), RemoteAmsProtocolDataUnitError> {
        let envelope_header = self.envelope_header();

        if let Err(envelope_header_error) = envelope_header.validate() {
            return Err(RemoteAmsProtocolDataUnitError::EnvelopeHeaderError(envelope_header_error));
        }

        if self.buffer.len() != ENVELOPE_HEADER_LENGTH + usize::from(envelope_header.length_of_content()) {
            return Err(RemoteAmsProtocolDataUnitError::LengthOfContentMismatch);
        }

        if matches!(envelope_header.control_code(), ControlCode::PetitionAssertion | ControlCode::PetitionCancellation) && envelope_header.length_of_content() != 0 {
            return Err(RemoteAmsProtocolDataUnitError::InvalidLengthOfContent);
        }

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn envelope_header(&self) -> EnvelopeHeader<'a> {
        let envelope_header_start = 0;
        let envelope_header_end = ENVELOPE_HEADER_LENGTH;

        match EnvelopeHeader::new(&self.buffer[envelope_header_start..envelope_header_end]) {
            Ok(envelope_header) => envelope_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.3.4 Encapsulated AAMS Messages
    pub fn content(&self) -> Result<&'a [u8], RemoteAmsProtocolDataUnitError> {
        let content_start = ENVELOPE_HEADER_LENGTH;
        let content_end = content_start + usize::from(self.envelope_header().length_of_content());

        match self.buffer.get(content_start..content_end) {
            Some(content) => Ok(content),
            None => Err(RemoteAmsProtocolDataUnitError::InvalidLength),
        }
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn into_envelope_header(self) -> EnvelopeHeader<'a> {
        let envelope_header_start = 0;
        let envelope_header_end = ENVELOPE_HEADER_LENGTH;

        match EnvelopeHeader::new(&self.buffer[envelope_header_start..envelope_header_end]) {
            Ok(envelope_header) => envelope_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.3.4 Encapsulated AAMS Messages
    pub fn into_content(self) -> Result<&'a [u8], RemoteAmsProtocolDataUnitError> {
        let content_start = ENVELOPE_HEADER_LENGTH;
        let content_end = content_start + usize::from(self.envelope_header().length_of_content());

        match self.buffer.get(content_start..content_end) {
            Some(content) => Ok(content),
            None => Err(RemoteAmsProtocolDataUnitError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::RemoteAmsProtocolDataUnitError;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ENVELOPE_HEADER_LENGTH;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::EnvelopeHeaderError;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::remote_ams_protocol_data_unit::RemoteAmsProtocolDataUnit;

    #[test]
    fn reads_content() {
        let buffer = [0b0000_0101, 0, 0, 1, 0, 2, 1, 9, 0, 5, 0, 2, 0xAB, 0xCD];
        let remote_ams_protocol_data_unit = RemoteAmsProtocolDataUnit::new(&buffer).unwrap();

        assert_eq!(remote_ams_protocol_data_unit.content(), Ok(&[0xAB, 0xCD][..]));
        assert_eq!(remote_ams_protocol_data_unit.validate(), Ok(()));
    }

    #[test]
    fn rejects_length_of_content_mismatch() {
        let buffer = [0b0000_0101, 0, 0, 1, 0, 2, 1, 9, 0, 5, 0, 2, 0xAB];
        let remote_ams_protocol_data_unit = RemoteAmsProtocolDataUnit::new(&buffer).unwrap();

        assert_eq!(remote_ams_protocol_data_unit.content(), Err(RemoteAmsProtocolDataUnitError::InvalidLength));
        assert_eq!(remote_ams_protocol_data_unit.validate(), Err(RemoteAmsProtocolDataUnitError::LengthOfContentMismatch));
    }

    #[test]
    fn rejects_content_in_petitions() {
        let buffer = [0b0000_0010, 0, 0, 1, 0, 2, 1, 0, 0, 5, 0, 1, 0xAB];

        assert_eq!(RemoteAmsProtocolDataUnit::new(&buffer).unwrap().validate(), Err(RemoteAmsProtocolDataUnitError::InvalidLengthOfContent));
    }

    #[test]
    fn rejects_nonconforming_envelope_header() {
        let buffer = [0b0000_0111, 0, 0, 1, 0, 2, 1, 0, 0, 5, 0, 0];

        assert_eq!(RemoteAmsProtocolDataUnit::new(&buffer).unwrap().validate(), Err(RemoteAmsProtocolDataUnitError::EnvelopeHeaderError(EnvelopeHeaderError::InvalidControlCode)));
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(RemoteAmsProtocolDataUnit::new(&[0u8; 11]).err(), Some(RemoteAmsProtocolDataUnitError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let buffer = [0u8; ENVELOPE_HEADER_LENGTH];

        assert_eq!(RemoteAmsProtocolDataUnit::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_subfields_outlive_remote_ams_protocol_data_unit() {
        let buffer = [0b0000_0101, 0, 0, 1, 0, 2, 1, 9, 0, 5, 0, 2, 0xAB, 0xCD];
        let envelope_header = RemoteAmsProtocolDataUnit::new(&buffer).unwrap().into_envelope_header();
        let content = RemoteAmsProtocolDataUnit::new(&buffer).unwrap().into_content();

        assert_eq!(envelope_header.buffer(), &[0b0000_0101, 0, 0, 1, 0, 2, 1, 9, 0, 5, 0, 2][..]);
        assert_eq!(content, Ok(&[0xAB, 0xCD][..]));
        assert_eq!(RemoteAmsProtocolDataUnit::new(&buffer[..13]).unwrap().into_content(), Err(RemoteAmsProtocolDataUnitError::InvalidLength));
    }
}
