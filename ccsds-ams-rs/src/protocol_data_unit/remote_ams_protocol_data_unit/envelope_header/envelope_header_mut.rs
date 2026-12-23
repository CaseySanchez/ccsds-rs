pub use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
pub use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::EnvelopeHeaderError;

use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::CONTINUUM_NUMBER_MAXIMUM;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::CONTROL_CODE_MAXIMUM;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ENVELOPE_HEADER_LENGTH;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::FIRST_RESERVED;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::FIRST_RESERVED_MAXIMUM;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::SECOND_RESERVED;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::SECOND_RESERVED_MAXIMUM;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::VERSION_NUMBER_MAXIMUM;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::VERSION_NUMBER_REMOTE_AMS;

/// CCSDS 735.1-B-1 - 5.3.3 Envelopes
pub struct EnvelopeHeaderMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> EnvelopeHeaderMut<'a> {
    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, EnvelopeHeaderError> {
        if buffer.len() != ENVELOPE_HEADER_LENGTH {
            return Err(EnvelopeHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_version_number(&mut self, version_number: u8) -> Result<(), EnvelopeHeaderError> {
        if version_number > VERSION_NUMBER_MAXIMUM {
            return Err(EnvelopeHeaderError::InvalidVersionNumber);
        }

        self.buffer[0] &= !0b1100_0000;
        self.buffer[0] |= (version_number << 6) & 0b1100_0000;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn set_first_reserved(&mut self, first_reserved: u8) -> Result<(), EnvelopeHeaderError> {
        if first_reserved > FIRST_RESERVED_MAXIMUM {
            return Err(EnvelopeHeaderError::InvalidFirstReserved);
        }

        self.buffer[0] &= !0b0011_0000;
        self.buffer[0] |= (first_reserved << 4) & 0b0011_0000;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn set_control_code(&mut self, control_code: ControlCode) -> Result<(), EnvelopeHeaderError> {
        let control_code = u8::from(control_code);

        if control_code > CONTROL_CODE_MAXIMUM {
            return Err(EnvelopeHeaderError::InvalidControlCode);
        }

        self.buffer[0] &= !0b0000_1111;
        self.buffer[0] |= control_code & 0b0000_1111;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn set_second_reserved(&mut self, second_reserved: u16) -> Result<(), EnvelopeHeaderError> {
        if second_reserved > SECOND_RESERVED_MAXIMUM {
            return Err(EnvelopeHeaderError::InvalidSecondReserved);
        }

        self.buffer[1] = (second_reserved >> 1) as u8;
        self.buffer[2] &= !0b1000_0000;
        self.buffer[2] |= ((second_reserved << 7) as u8) & 0b1000_0000;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn set_continuum_number(&mut self, continuum_number: u16) -> Result<(), EnvelopeHeaderError> {
        if continuum_number > CONTINUUM_NUMBER_MAXIMUM {
            return Err(EnvelopeHeaderError::InvalidContinuumNumber);
        }

        self.buffer[2] &= !0b0111_1111;
        self.buffer[2] |= ((continuum_number >> 8) as u8) & 0b0111_1111;
        self.buffer[3] = continuum_number as u8;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn set_unit_number(&mut self, unit_number: u16) {
        self.buffer[4] = (unit_number >> 8) as u8;
        self.buffer[5] = unit_number as u8;
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn set_source_identifier_number(&mut self, source_identifier_number: u8) {
        self.buffer[6] = source_identifier_number;
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn set_destination_identifier_number(&mut self, destination_identifier_number: u8) {
        self.buffer[7] = destination_identifier_number;
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn set_subject_number(&mut self, subject_number: i16) {
        let subject_number = subject_number as u16;

        self.buffer[8] = (subject_number >> 8) as u8;
        self.buffer[9] = subject_number as u8;
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn set_length_of_content(&mut self, length_of_content: u16) {
        self.buffer[10] = (length_of_content >> 8) as u8;
        self.buffer[11] = length_of_content as u8;
    }

    /// CCSDS 735.1-B-1 - 5.3.3 Envelopes
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ENVELOPE_HEADER_LENGTH;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::EnvelopeHeaderError;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::envelope_header_mut::EnvelopeHeaderMut;

    #[test]
    fn writes_each_field() {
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

        assert_eq!(envelope_header_mut.version_number(), 0);
        assert_eq!(envelope_header_mut.first_reserved(), 0);
        assert_eq!(envelope_header_mut.control_code(), ControlCode::AnnounceOnReception);
        assert_eq!(envelope_header_mut.second_reserved(), 0);
        assert_eq!(envelope_header_mut.continuum_number(), 0x7FFF);
        assert_eq!(envelope_header_mut.unit_number(), 0x1234);
        assert_eq!(envelope_header_mut.source_identifier_number(), 0x56);
        assert_eq!(envelope_header_mut.destination_identifier_number(), 0x78);
        assert_eq!(envelope_header_mut.subject_number(), -7);
        assert_eq!(envelope_header_mut.length_of_content(), 0xFFFF);
    }

    #[test]
    fn rejects_invalid_length() {
        let mut buffer = [0u8; 13];

        assert_eq!(EnvelopeHeaderMut::new(&mut buffer).err(), Some(EnvelopeHeaderError::InvalidLength));
    }

    #[test]
    fn rejects_out_of_range_values() {
        let mut buffer = [0u8; ENVELOPE_HEADER_LENGTH];
        let mut envelope_header_mut = EnvelopeHeaderMut::new(&mut buffer).unwrap();

        assert_eq!(envelope_header_mut.set_version_number(4), Err(EnvelopeHeaderError::InvalidVersionNumber));
        assert_eq!(envelope_header_mut.set_first_reserved(4), Err(EnvelopeHeaderError::InvalidFirstReserved));
        assert_eq!(envelope_header_mut.set_control_code(ControlCode::Reserved(16)), Err(EnvelopeHeaderError::InvalidControlCode));
        assert_eq!(envelope_header_mut.set_second_reserved(0x200), Err(EnvelopeHeaderError::InvalidSecondReserved));
        assert_eq!(envelope_header_mut.set_continuum_number(0x8000), Err(EnvelopeHeaderError::InvalidContinuumNumber));
    }

    #[test]
    fn returns_buffer() {
        let mut buffer = [0u8; ENVELOPE_HEADER_LENGTH];
        let expected = buffer;
        let mut envelope_header_mut = EnvelopeHeaderMut::new(&mut buffer).unwrap();

        assert_eq!(envelope_header_mut.buffer(), &expected[..]);

        envelope_header_mut.buffer_mut()[0] = 0xFF;

        assert_eq!(envelope_header_mut.buffer()[0], 0xFF);
    }

    #[test]
    fn into_buffer_mut_outlives_envelope_header_mut() {
        let mut buffer = [0u8; ENVELOPE_HEADER_LENGTH];
        let envelope_header_buffer = EnvelopeHeaderMut::new(&mut buffer).unwrap().into_buffer_mut();

        envelope_header_buffer.copy_from_slice(&[0b0000_0101, 0, 0, 1, 0, 2, 1, 9, 0, 5, 0, 2]);

        assert_eq!(buffer, [0b0000_0101, 0, 0, 1, 0, 2, 1, 9, 0, 5, 0, 2]);
    }
}
