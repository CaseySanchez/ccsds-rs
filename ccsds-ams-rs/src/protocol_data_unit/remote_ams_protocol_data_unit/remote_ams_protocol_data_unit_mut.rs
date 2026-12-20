pub use crate::protocol_data_unit::remote_ams_protocol_data_unit::RemoteAmsProtocolDataUnitError;
pub use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::envelope_header::EnvelopeHeader;
pub use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::envelope_header_mut::EnvelopeHeaderMut;

use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ENVELOPE_HEADER_LENGTH;

/// CCSDS 735.1-B-1 - 5.3.2 Remote AMS PDUs
pub struct RemoteAmsProtocolDataUnitMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> RemoteAmsProtocolDataUnitMut<'a> {
    /// CCSDS 735.1-B-1 - 5.3.2 Remote AMS PDUs
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, RemoteAmsProtocolDataUnitError> {
        if buffer.len() < ENVELOPE_HEADER_LENGTH {
            return Err(RemoteAmsProtocolDataUnitError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 735.1-B-1 - 5.3.2 Remote AMS PDUs
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.3.2 Remote AMS PDUs
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn envelope_header(&self) -> EnvelopeHeader<'_> {
        let envelope_header_start = 0;
        let envelope_header_end = ENVELOPE_HEADER_LENGTH;

        match EnvelopeHeader::new(&self.buffer[envelope_header_start..envelope_header_end]) {
            Ok(envelope_header) => envelope_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.3.4 Encapsulated AAMS Messages
    pub fn content(&self) -> Result<&[u8], RemoteAmsProtocolDataUnitError> {
        let content_start = ENVELOPE_HEADER_LENGTH;
        let content_end = content_start + usize::from(self.envelope_header().length_of_content());

        match self.buffer.get(content_start..content_end) {
            Some(content) => Ok(content),
            None => Err(RemoteAmsProtocolDataUnitError::InvalidLength),
        }
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn envelope_header_mut(&mut self) -> EnvelopeHeaderMut<'_> {
        let envelope_header_start = 0;
        let envelope_header_end = ENVELOPE_HEADER_LENGTH;

        match EnvelopeHeaderMut::new(&mut self.buffer[envelope_header_start..envelope_header_end]) {
            Ok(envelope_header) => envelope_header,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 735.1-B-1 - 5.3.4 Encapsulated AAMS Messages
    pub fn content_mut(&mut self) -> Result<&mut [u8], RemoteAmsProtocolDataUnitError> {
        let content_start = ENVELOPE_HEADER_LENGTH;
        let content_end = content_start + usize::from(self.envelope_header().length_of_content());

        match self.buffer.get_mut(content_start..content_end) {
            Some(content) => Ok(content),
            None => Err(RemoteAmsProtocolDataUnitError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::RemoteAmsProtocolDataUnitError;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ENVELOPE_HEADER_LENGTH;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::remote_ams_protocol_data_unit_mut::RemoteAmsProtocolDataUnitMut;

    #[test]
    fn writes_header_and_content() {
        let mut buffer = [0u8; 14];
        let mut remote_ams_protocol_data_unit_mut = RemoteAmsProtocolDataUnitMut::new(&mut buffer).unwrap();

        remote_ams_protocol_data_unit_mut.envelope_header_mut().set_control_code(ControlCode::SendOnReception).unwrap();
        remote_ams_protocol_data_unit_mut.envelope_header_mut().set_length_of_content(2);
        remote_ams_protocol_data_unit_mut.content_mut().unwrap().copy_from_slice(&[1, 2]);

        assert_eq!(remote_ams_protocol_data_unit_mut.content(), Ok(&[1, 2][..]));
        assert_eq!(remote_ams_protocol_data_unit_mut.validate(), Ok(()));
    }

    #[test]
    fn rejects_content_beyond_buffer() {
        let mut buffer = [0u8; 12];
        let mut remote_ams_protocol_data_unit_mut = RemoteAmsProtocolDataUnitMut::new(&mut buffer).unwrap();

        remote_ams_protocol_data_unit_mut.envelope_header_mut().set_length_of_content(1);

        assert_eq!(remote_ams_protocol_data_unit_mut.content_mut().err(), Some(RemoteAmsProtocolDataUnitError::InvalidLength));
    }

    #[test]
    fn rejects_invalid_length() {
        let mut buffer = [0u8; 11];

        assert_eq!(RemoteAmsProtocolDataUnitMut::new(&mut buffer).err(), Some(RemoteAmsProtocolDataUnitError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let mut buffer = [0u8; ENVELOPE_HEADER_LENGTH];
        let expected = buffer;
        let mut remote_ams_protocol_data_unit_mut = RemoteAmsProtocolDataUnitMut::new(&mut buffer).unwrap();

        assert_eq!(remote_ams_protocol_data_unit_mut.buffer(), &expected[..]);

        remote_ams_protocol_data_unit_mut.buffer_mut()[0] = 0xFF;

        assert_eq!(remote_ams_protocol_data_unit_mut.buffer()[0], 0xFF);
    }
}
