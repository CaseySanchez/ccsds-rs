use crate::protocol_data_unit::segment::extension::extensions::Extensions;
use crate::protocol_data_unit::segment::segment_header::CONTROL_BYTE_LENGTH;
use crate::protocol_data_unit::segment::segment_header::EXTENSION_COUNT_LENGTH;
use crate::protocol_data_unit::segment::segment_header::EXTENSION_COUNT_MAXIMUM;
use crate::protocol_data_unit::segment::segment_header::SegmentHeaderError;
use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
use crate::protocol_data_unit::segment::segment_header::VERSION_NUMBER;
use crate::protocol_data_unit::segment::segment_header::VERSION_NUMBER_MAXIMUM;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// RFC 5326 - 3.1 Segment Header
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentHeader<'a> {
    pub version_number: u8,
    pub segment_type_code: SegmentTypeCode,
    pub session_identifier: SessionIdentifier,
    pub header_extensions: Extensions<'a>,
}

impl<'a> SegmentHeader<'a> {
    /// RFC 5326 - 3.1 Segment Header
    pub fn new(segment_type_code: SegmentTypeCode, session_identifier: SessionIdentifier, header_extensions: Extensions<'a>) -> Self {
        Self {
            version_number: VERSION_NUMBER,
            segment_type_code,
            session_identifier,
            header_extensions,
        }
    }

    /// RFC 5326 - 3.1 Segment Header
    pub fn decode(buffer: &'a [u8]) -> Result<(Self, u8, usize), SegmentHeaderError> {
        let control_byte_start = 0;
        let control_byte_end = control_byte_start + CONTROL_BYTE_LENGTH;

        if buffer.len() < control_byte_end {
            return Err(SegmentHeaderError::InvalidLength);
        }

        let mut version_number = 0u8;
        let mut segment_type_flags = 0u8;

        version_number |= (buffer[control_byte_start] & 0b1111_0000) >> 4;
        segment_type_flags |= buffer[control_byte_start] & 0b0000_1111;

        let segment_type_code = match SegmentTypeCode::try_from(segment_type_flags) {
            Ok(segment_type_code) => segment_type_code,
            Err(error) => return Err(error),
        };

        let session_originator_start = control_byte_end;

        let (session_originator, session_originator_length) = match SelfDelimitingNumericValue::decode(&buffer[session_originator_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(SegmentHeaderError::SelfDelimitingNumericValueError(error)),
        };

        let session_originator_end = session_originator_start + session_originator_length;

        let session_number_start = session_originator_end;

        let (session_number, session_number_length) = match SelfDelimitingNumericValue::decode(&buffer[session_number_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(SegmentHeaderError::SelfDelimitingNumericValueError(error)),
        };

        let session_number_end = session_number_start + session_number_length;

        let extension_count_start = session_number_end;
        let extension_count_end = extension_count_start + EXTENSION_COUNT_LENGTH;

        if buffer.len() < extension_count_end {
            return Err(SegmentHeaderError::InvalidLength);
        }

        let mut header_extension_count = 0u8;
        let mut trailer_extension_count = 0u8;

        header_extension_count |= (buffer[extension_count_start] & 0b1111_0000) >> 4;
        trailer_extension_count |= buffer[extension_count_start] & 0b0000_1111;

        let header_extensions_start = extension_count_end;

        let (header_extensions, header_extensions_length) = match Extensions::decode(header_extension_count, &buffer[header_extensions_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(SegmentHeaderError::ExtensionError(error)),
        };

        let header_extensions_end = header_extensions_start + header_extensions_length;

        Ok((
            Self {
                version_number,
                segment_type_code,
                session_identifier: SessionIdentifier::new(session_originator.value, session_number.value),
                header_extensions,
            },
            trailer_extension_count,
            header_extensions_end,
        ))
    }

    /// RFC 5326 - 3.1 Segment Header
    pub fn validate(&self) -> Result<(), SegmentHeaderError> {
        if self.version_number != VERSION_NUMBER {
            return Err(SegmentHeaderError::InvalidVersionNumber);
        }

        Ok(())
    }

    /// RFC 5326 - 3.1 Segment Header
    pub fn encoded_length(&self) -> usize {
        let session_originator = SelfDelimitingNumericValue::new(self.session_identifier.session_originator);
        let session_number = SelfDelimitingNumericValue::new(self.session_identifier.session_number);

        CONTROL_BYTE_LENGTH + session_originator.encoded_length() + session_number.encoded_length() + EXTENSION_COUNT_LENGTH + self.header_extensions.encoded_length()
    }

    /// RFC 5326 - 3.1 Segment Header
    pub fn encode(&self, trailer_extension_count: usize, buffer: &mut [u8]) -> Result<usize, SegmentHeaderError> {
        if self.version_number > VERSION_NUMBER_MAXIMUM {
            return Err(SegmentHeaderError::InvalidVersionNumber);
        }

        let header_extension_count = self.header_extensions.extension_count();

        if header_extension_count > EXTENSION_COUNT_MAXIMUM as usize || trailer_extension_count > EXTENSION_COUNT_MAXIMUM as usize {
            return Err(SegmentHeaderError::InvalidExtensionCount);
        }

        if buffer.len() < self.encoded_length() {
            return Err(SegmentHeaderError::InvalidLength);
        }

        let control_byte_start = 0;
        let control_byte_end = control_byte_start + CONTROL_BYTE_LENGTH;
        let segment_type_flags = u8::from(self.segment_type_code);

        buffer[control_byte_start] = (self.version_number << 4) | segment_type_flags;

        let session_originator_start = control_byte_end;

        let session_originator_length = match SelfDelimitingNumericValue::new(self.session_identifier.session_originator).encode(&mut buffer[session_originator_start..]) {
            Ok(session_originator_length) => session_originator_length,
            Err(error) => return Err(SegmentHeaderError::SelfDelimitingNumericValueError(error)),
        };

        let session_originator_end = session_originator_start + session_originator_length;

        let session_number_start = session_originator_end;

        let session_number_length = match SelfDelimitingNumericValue::new(self.session_identifier.session_number).encode(&mut buffer[session_number_start..]) {
            Ok(session_number_length) => session_number_length,
            Err(error) => return Err(SegmentHeaderError::SelfDelimitingNumericValueError(error)),
        };

        let session_number_end = session_number_start + session_number_length;

        let extension_count_start = session_number_end;
        let extension_count_end = extension_count_start + EXTENSION_COUNT_LENGTH;
        let header_extension_count = header_extension_count as u8;
        let trailer_extension_count = trailer_extension_count as u8;

        buffer[extension_count_start] = (header_extension_count << 4) | trailer_extension_count;

        let header_extensions_start = extension_count_end;

        let header_extensions_length = match self.header_extensions.encode(&mut buffer[header_extensions_start..]) {
            Ok(header_extensions_length) => header_extensions_length,
            Err(error) => return Err(SegmentHeaderError::ExtensionError(error)),
        };

        let header_extensions_end = header_extensions_start + header_extensions_length;

        Ok(header_extensions_end)
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::segment::extension::extension::Extension;
    use crate::protocol_data_unit::segment::extension::extensions::Extensions;
    use crate::protocol_data_unit::segment::segment_header::SegmentHeaderError;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
    use crate::protocol_data_unit::segment::segment_header::segment_header::SegmentHeader;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
    use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

    #[test]
    fn encodes_and_decodes_a_segment_header() {
        let header_extensions = [Extension::new(0x00, &[0x00, 0x24])];
        let segment_header = SegmentHeader::new(SegmentTypeCode::RedDataCheckpoint, SessionIdentifier::new(0x4000, 1), Extensions::Decoded(&header_extensions));
        let mut buffer = [0u8; 16];

        assert_eq!(segment_header.encoded_length(), 10);
        assert_eq!(segment_header.encode(1, &mut buffer), Ok(10));
        assert_eq!(&buffer[..10], &[0x01, 0x81, 0x80, 0x00, 0x01, 0x11, 0x00, 0x02, 0x00, 0x24]);
        assert_eq!(SegmentHeader::decode(&buffer), Ok((segment_header, 1, 10)));
        assert_eq!(segment_header.validate(), Ok(()));
    }

    #[test]
    fn rejects_an_invalid_version_number() {
        let (segment_header, _, _) = SegmentHeader::decode(&[0x10, 0x01, 0x01, 0x00]).unwrap();

        assert_eq!(segment_header.version_number, 1);
        assert_eq!(segment_header.validate(), Err(SegmentHeaderError::InvalidVersionNumber));
    }

    #[test]
    fn rejects_undefined_segment_type_codes() {
        for segment_type_flags in [5u8, 6, 10, 11] {
            assert_eq!(SegmentHeader::decode(&[segment_type_flags, 0x01, 0x01, 0x00]), Err(SegmentHeaderError::UndefinedSegmentTypeCode(segment_type_flags)));
        }
    }

    #[test]
    fn rejects_a_truncated_segment_header() {
        assert_eq!(SegmentHeader::decode(&[]), Err(SegmentHeaderError::InvalidLength));
        assert_eq!(SegmentHeader::decode(&[0x00, 0x01]), Err(SegmentHeaderError::SelfDelimitingNumericValueError(SelfDelimitingNumericValueError::InvalidLength)));
        assert_eq!(SegmentHeader::decode(&[0x00, 0x01, 0x01]), Err(SegmentHeaderError::InvalidLength));
    }

    #[test]
    fn rejects_too_many_extensions() {
        let segment_header = SegmentHeader::new(SegmentTypeCode::RedData, SessionIdentifier::new(1, 1), Extensions::Decoded(&[]));
        let mut buffer = [0u8; 8];

        assert_eq!(segment_header.encode(16, &mut buffer), Err(SegmentHeaderError::InvalidExtensionCount));
        assert_eq!(segment_header.encode(0, &mut buffer[..3]), Err(SegmentHeaderError::InvalidLength));
    }
}
