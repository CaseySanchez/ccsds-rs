pub use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
pub use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::EnvelopeHeaderError;

use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ENVELOPE_HEADER_LENGTH;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::FIRST_RESERVED;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::SECOND_RESERVED;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::VERSION_NUMBER_REMOTE_AMS;

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnvelopeHeader<'a> {
    buffer: &'a [u8],
}

impl<'a> EnvelopeHeader<'a> {
    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn new(buffer: &'a [u8]) -> Result<Self, EnvelopeHeaderError> {
        if buffer.len() != ENVELOPE_HEADER_LENGTH {
            return Err(EnvelopeHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn validate(&self) -> Result<(), EnvelopeHeaderError> {
        if self.version_number() != VERSION_NUMBER_REMOTE_AMS {
            return Err(EnvelopeHeaderError::InvalidVersionNumber);
        }

        if self.first_reserved() != FIRST_RESERVED {
            return Err(EnvelopeHeaderError::InvalidFirstReserved);
        }

        if self.second_reserved() != SECOND_RESERVED {
            return Err(EnvelopeHeaderError::InvalidSecondReserved);
        }

        match self.control_code() {
            ControlCode::PetitionAssertion | ControlCode::PetitionCancellation => {
                if self.destination_identifier_number() != 0 {
                    return Err(EnvelopeHeaderError::InvalidDestinationIdentifierNumber);
                }
            },
            ControlCode::PublishOnReception => {
                if self.continuum_number() != 0 {
                    return Err(EnvelopeHeaderError::InvalidContinuumNumber);
                }

                if self.unit_number() != 0 {
                    return Err(EnvelopeHeaderError::InvalidUnitNumber);
                }

                if self.destination_identifier_number() != 0 {
                    return Err(EnvelopeHeaderError::InvalidDestinationIdentifierNumber);
                }
            },
            ControlCode::SendOnReception | ControlCode::AnnounceOnReception => {},
            ControlCode::Reserved(_) => return Err(EnvelopeHeaderError::InvalidControlCode),
        }

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn version_number(&self) -> u8 {
        let mut version_number = 0u8;

        version_number |= (self.buffer[0] & 0b1100_0000) >> 6;

        version_number
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn first_reserved(&self) -> u8 {
        let mut first_reserved = 0u8;

        first_reserved |= (self.buffer[0] & 0b0011_0000) >> 4;

        first_reserved
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn control_code(&self) -> ControlCode {
        let mut control_code = 0u8;

        control_code |= self.buffer[0] & 0b0000_1111;

        ControlCode::from(control_code)
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn second_reserved(&self) -> u16 {
        let mut second_reserved = 0u16;

        second_reserved |= (self.buffer[1] as u16) << 1;
        second_reserved |= ((self.buffer[2] & 0b1000_0000) >> 7) as u16;

        second_reserved
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn continuum_number(&self) -> u16 {
        let mut continuum_number = 0u16;

        continuum_number |= ((self.buffer[2] & 0b0111_1111) as u16) << 8;
        continuum_number |= self.buffer[3] as u16;

        continuum_number
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn unit_number(&self) -> u16 {
        let mut unit_number = 0u16;

        unit_number |= (self.buffer[4] as u16) << 8;
        unit_number |= self.buffer[5] as u16;

        unit_number
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn source_identifier_number(&self) -> u8 {
        let mut source_identifier_number = 0u8;

        source_identifier_number |= self.buffer[6];

        source_identifier_number
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn destination_identifier_number(&self) -> u8 {
        let mut destination_identifier_number = 0u8;

        destination_identifier_number |= self.buffer[7];

        destination_identifier_number
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn subject_number(&self) -> i16 {
        let mut subject_number = 0u16;

        subject_number |= (self.buffer[8] as u16) << 8;
        subject_number |= self.buffer[9] as u16;

        subject_number as i16
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn length_of_content(&self) -> u16 {
        let mut length_of_content = 0u16;

        length_of_content |= (self.buffer[10] as u16) << 8;
        length_of_content |= self.buffer[11] as u16;

        length_of_content
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ENVELOPE_HEADER_LENGTH;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::EnvelopeHeaderError;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::envelope_header::EnvelopeHeader;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::envelope_header_mut::EnvelopeHeaderMut;

    #[test]
    fn reads_each_field() {
        let mut buffer = [0u8; ENVELOPE_HEADER_LENGTH];
        let mut envelope_header_mut = EnvelopeHeaderMut::new(&mut buffer).unwrap();

        assert_eq!(envelope_header_mut.set_version_number(0), Ok(()));
        assert_eq!(envelope_header_mut.set_first_reserved(0), Ok(()));
        assert_eq!(envelope_header_mut.set_control_code(ControlCode::AnnounceOnReception), Ok(()));
        assert_eq!(envelope_header_mut.set_second_reserved(0), Ok(()));
        assert_eq!(envelope_header_mut.set_continuum_number(0x7FFF), Ok(()));
        envelope_header_mut.set_unit_number(0x1234);
        envelope_header_mut.set_source_identifier_number(0x56);
        envelope_header_mut.set_destination_identifier_number(0x78);
        envelope_header_mut.set_subject_number(-7);
        envelope_header_mut.set_length_of_content(0xFFFF);

        let envelope_header = EnvelopeHeader::new(&buffer).unwrap();

        assert_eq!(envelope_header.version_number(), 0);
        assert_eq!(envelope_header.first_reserved(), 0);
        assert_eq!(envelope_header.control_code(), ControlCode::AnnounceOnReception);
        assert_eq!(envelope_header.second_reserved(), 0);
        assert_eq!(envelope_header.continuum_number(), 0x7FFF);
        assert_eq!(envelope_header.unit_number(), 0x1234);
        assert_eq!(envelope_header.source_identifier_number(), 0x56);
        assert_eq!(envelope_header.destination_identifier_number(), 0x78);
        assert_eq!(envelope_header.subject_number(), -7);
        assert_eq!(envelope_header.length_of_content(), 0xFFFF);
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(EnvelopeHeader::new(&[0u8; 13]).err(), Some(EnvelopeHeaderError::InvalidLength));
    }

    #[test]
    fn validates_table_5_6_constraints() {
        let petition_assertion = [0b0000_0010, 0, 0, 1, 0, 2, 1, 0, 0, 5, 0, 0];

        assert_eq!(EnvelopeHeader::new(&petition_assertion).unwrap().validate(), Ok(()));

        let mut petition_cancellation = petition_assertion;
        petition_cancellation[0] = 0b0000_0011;
        petition_cancellation[7] = 1;
        assert_eq!(EnvelopeHeader::new(&petition_cancellation).unwrap().validate(), Err(EnvelopeHeaderError::InvalidDestinationIdentifierNumber));

        let publish_on_reception = [0b0000_0100, 0, 0, 0, 0, 0, 1, 0, 0, 5, 0, 0];

        assert_eq!(EnvelopeHeader::new(&publish_on_reception).unwrap().validate(), Ok(()));

        let mut continuum_number = publish_on_reception;
        continuum_number[3] = 1;
        assert_eq!(EnvelopeHeader::new(&continuum_number).unwrap().validate(), Err(EnvelopeHeaderError::InvalidContinuumNumber));

        let mut unit_number = publish_on_reception;
        unit_number[5] = 1;
        assert_eq!(EnvelopeHeader::new(&unit_number).unwrap().validate(), Err(EnvelopeHeaderError::InvalidUnitNumber));

        let send_on_reception = [0b0000_0101, 0, 0, 1, 0, 2, 1, 9, 0, 5, 0, 3];

        assert_eq!(EnvelopeHeader::new(&send_on_reception).unwrap().validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let valid = [0b0000_0110, 0, 0, 1, 0, 2, 1, 9, 0, 5, 0, 3];

        let mut version_number = valid;
        version_number[0] |= 0b0100_0000;
        assert_eq!(EnvelopeHeader::new(&version_number).unwrap().validate(), Err(EnvelopeHeaderError::InvalidVersionNumber));

        let mut first_reserved = valid;
        first_reserved[0] |= 0b0001_0000;
        assert_eq!(EnvelopeHeader::new(&first_reserved).unwrap().validate(), Err(EnvelopeHeaderError::InvalidFirstReserved));

        let mut second_reserved = valid;
        second_reserved[2] |= 0b1000_0000;
        assert_eq!(EnvelopeHeader::new(&second_reserved).unwrap().validate(), Err(EnvelopeHeaderError::InvalidSecondReserved));

        let mut control_code = valid;
        control_code[0] = 0b0000_0111;
        assert_eq!(EnvelopeHeader::new(&control_code).unwrap().validate(), Err(EnvelopeHeaderError::InvalidControlCode));
    }

    #[test]
    fn returns_buffer() {
        let buffer = [0u8; ENVELOPE_HEADER_LENGTH];

        assert_eq!(EnvelopeHeader::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_buffer_outlives_envelope_header() {
        let buffer = [0b0000_0101, 0, 0, 1, 0, 2, 1, 9, 0, 5, 0, 2];
        let envelope_header_buffer = EnvelopeHeader::new(&buffer).unwrap().into_buffer();

        assert_eq!(envelope_header_buffer, &[0b0000_0101, 0, 0, 1, 0, 2, 1, 9, 0, 5, 0, 2][..]);
    }
}
