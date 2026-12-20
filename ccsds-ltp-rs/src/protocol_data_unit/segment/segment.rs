use crate::protocol_data_unit::segment::SegmentError;
use crate::protocol_data_unit::segment::cancel_segment::cancel_segment::CancelSegment;
use crate::protocol_data_unit::segment::data_segment::data_segment::DataSegment;
use crate::protocol_data_unit::segment::extension::extensions::Extensions;
use crate::protocol_data_unit::segment::report_acknowledgment_segment::report_acknowledgment_segment::ReportAcknowledgmentSegment;
use crate::protocol_data_unit::segment::report_segment::report_segment::ReportSegment;
use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
use crate::protocol_data_unit::segment::segment_header::segment_header::SegmentHeader;

/// RFC 5326 - 3.2 Segment Content
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentContent<'a> {
    DataSegment(DataSegment<'a>),
    ReportSegment(ReportSegment<'a>),
    ReportAcknowledgmentSegment(ReportAcknowledgmentSegment),
    CancelSegment(CancelSegment),
    CancelAcknowledgmentSegment,
}

/// RFC 5326 - 3 Segment Structure
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Segment<'a> {
    pub segment_header: SegmentHeader<'a>,
    pub segment_content: SegmentContent<'a>,
    pub trailer_extensions: Extensions<'a>,
}

impl<'a> Segment<'a> {
    /// RFC 5326 - 3 Segment Structure
    pub fn new(segment_header: SegmentHeader<'a>, segment_content: SegmentContent<'a>, trailer_extensions: Extensions<'a>) -> Self {
        Self {
            segment_header,
            segment_content,
            trailer_extensions,
        }
    }

    /// RFC 5326 - 3 Segment Structure
    pub fn decode(buffer: &'a [u8]) -> Result<(Self, usize), SegmentError> {
        let segment_header_start = 0;

        let (segment_header, trailer_extension_count, segment_header_length) = match SegmentHeader::decode(&buffer[segment_header_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(SegmentError::SegmentHeaderError(error)),
        };

        let segment_header_end = segment_header_start + segment_header_length;

        let segment_content_start = segment_header_end;
        let segment_content_buffer = &buffer[segment_content_start..];
        let segment_type_code = segment_header.segment_type_code;

        let (segment_content, segment_content_length) = if segment_type_code.is_data_segment() {
            match DataSegment::decode(segment_type_code.is_checkpoint(), segment_content_buffer) {
                Ok((data_segment, data_segment_length)) => (SegmentContent::DataSegment(data_segment), data_segment_length),
                Err(error) => return Err(SegmentError::DataSegmentError(error)),
            }
        } else if segment_type_code.is_cancel_segment() {
            match CancelSegment::decode(segment_content_buffer) {
                Ok((cancel_segment, cancel_segment_length)) => (SegmentContent::CancelSegment(cancel_segment), cancel_segment_length),
                Err(error) => return Err(SegmentError::CancelSegmentError(error)),
            }
        } else if segment_type_code.is_cancel_acknowledgment_segment() {
            (SegmentContent::CancelAcknowledgmentSegment, 0)
        } else if segment_type_code == SegmentTypeCode::ReportSegment {
            match ReportSegment::decode(segment_content_buffer) {
                Ok((report_segment, report_segment_length)) => (SegmentContent::ReportSegment(report_segment), report_segment_length),
                Err(error) => return Err(SegmentError::ReportSegmentError(error)),
            }
        } else {
            match ReportAcknowledgmentSegment::decode(segment_content_buffer) {
                Ok((report_acknowledgment_segment, report_acknowledgment_segment_length)) => (SegmentContent::ReportAcknowledgmentSegment(report_acknowledgment_segment), report_acknowledgment_segment_length),
                Err(error) => return Err(SegmentError::ReportAcknowledgmentSegmentError(error)),
            }
        };

        let segment_content_end = segment_content_start + segment_content_length;

        let trailer_extensions_start = segment_content_end;

        let (trailer_extensions, trailer_extensions_length) = match Extensions::decode(trailer_extension_count, &buffer[trailer_extensions_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(SegmentError::ExtensionError(error)),
        };

        let trailer_extensions_end = trailer_extensions_start + trailer_extensions_length;

        Ok((Self::new(segment_header, segment_content, trailer_extensions), trailer_extensions_end))
    }

    /// RFC 5326 - 3 Segment Structure
    pub fn validate(&self) -> Result<(), SegmentError> {
        if let Err(error) = self.segment_header.validate() {
            return Err(SegmentError::SegmentHeaderError(error));
        }

        if !self.is_segment_content_consistent() {
            return Err(SegmentError::SegmentContentMismatch);
        }

        match self.segment_content {
            SegmentContent::DataSegment(data_segment) => match data_segment.validate() {
                Ok(()) => Ok(()),
                Err(error) => Err(SegmentError::DataSegmentError(error)),
            },
            SegmentContent::ReportSegment(report_segment) => match report_segment.validate() {
                Ok(()) => Ok(()),
                Err(error) => Err(SegmentError::ReportSegmentError(error)),
            },
            SegmentContent::ReportAcknowledgmentSegment(_) | SegmentContent::CancelSegment(_) | SegmentContent::CancelAcknowledgmentSegment => Ok(()),
        }
    }

    /// RFC 5326 - 3 Segment Structure
    pub fn encoded_length(&self) -> usize {
        let segment_content_length = match self.segment_content {
            SegmentContent::DataSegment(data_segment) => data_segment.encoded_length(),
            SegmentContent::ReportSegment(report_segment) => report_segment.encoded_length(),
            SegmentContent::ReportAcknowledgmentSegment(report_acknowledgment_segment) => report_acknowledgment_segment.encoded_length(),
            SegmentContent::CancelSegment(cancel_segment) => cancel_segment.encoded_length(),
            SegmentContent::CancelAcknowledgmentSegment => 0,
        };

        self.segment_header.encoded_length() + segment_content_length + self.trailer_extensions.encoded_length()
    }

    /// RFC 5326 - 3 Segment Structure
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, SegmentError> {
        if !self.is_segment_content_consistent() {
            return Err(SegmentError::SegmentContentMismatch);
        }

        if buffer.len() < self.encoded_length() {
            return Err(SegmentError::InvalidLength);
        }

        let segment_header_start = 0;

        let segment_header_length = match self.segment_header.encode(self.trailer_extensions.extension_count(), &mut buffer[segment_header_start..]) {
            Ok(segment_header_length) => segment_header_length,
            Err(error) => return Err(SegmentError::SegmentHeaderError(error)),
        };

        let segment_header_end = segment_header_start + segment_header_length;

        let segment_content_start = segment_header_end;
        let segment_content_buffer = &mut buffer[segment_content_start..];

        let segment_content_length = match self.segment_content {
            SegmentContent::DataSegment(data_segment) => match data_segment.encode(segment_content_buffer) {
                Ok(data_segment_length) => data_segment_length,
                Err(error) => return Err(SegmentError::DataSegmentError(error)),
            },
            SegmentContent::ReportSegment(report_segment) => match report_segment.encode(segment_content_buffer) {
                Ok(report_segment_length) => report_segment_length,
                Err(error) => return Err(SegmentError::ReportSegmentError(error)),
            },
            SegmentContent::ReportAcknowledgmentSegment(report_acknowledgment_segment) => match report_acknowledgment_segment.encode(segment_content_buffer) {
                Ok(report_acknowledgment_segment_length) => report_acknowledgment_segment_length,
                Err(error) => return Err(SegmentError::ReportAcknowledgmentSegmentError(error)),
            },
            SegmentContent::CancelSegment(cancel_segment) => match cancel_segment.encode(segment_content_buffer) {
                Ok(cancel_segment_length) => cancel_segment_length,
                Err(error) => return Err(SegmentError::CancelSegmentError(error)),
            },
            SegmentContent::CancelAcknowledgmentSegment => 0,
        };

        let segment_content_end = segment_content_start + segment_content_length;

        let trailer_extensions_start = segment_content_end;

        let trailer_extensions_length = match self.trailer_extensions.encode(&mut buffer[trailer_extensions_start..]) {
            Ok(trailer_extensions_length) => trailer_extensions_length,
            Err(error) => return Err(SegmentError::ExtensionError(error)),
        };

        let trailer_extensions_end = trailer_extensions_start + trailer_extensions_length;

        Ok(trailer_extensions_end)
    }

    fn is_segment_content_consistent(&self) -> bool {
        let segment_type_code = self.segment_header.segment_type_code;

        match self.segment_content {
            SegmentContent::DataSegment(data_segment) => segment_type_code.is_data_segment() && segment_type_code.is_checkpoint() == data_segment.checkpoint_serial_number.is_some(),
            SegmentContent::ReportSegment(_) => segment_type_code == SegmentTypeCode::ReportSegment,
            SegmentContent::ReportAcknowledgmentSegment(_) => segment_type_code == SegmentTypeCode::ReportAcknowledgmentSegment,
            SegmentContent::CancelSegment(_) => segment_type_code.is_cancel_segment(),
            SegmentContent::CancelAcknowledgmentSegment => segment_type_code.is_cancel_acknowledgment_segment(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::segment::SegmentError;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::cancel_segment::cancel_segment::CancelSegment;
    use crate::protocol_data_unit::segment::data_segment::DataSegmentError;
    use crate::protocol_data_unit::segment::data_segment::data_segment::DataSegment;
    use crate::protocol_data_unit::segment::extension::extension::Extension;
    use crate::protocol_data_unit::segment::extension::extensions::Extensions;
    use crate::protocol_data_unit::segment::report_acknowledgment_segment::report_acknowledgment_segment::ReportAcknowledgmentSegment;
    use crate::protocol_data_unit::segment::report_segment::ReportSegmentError;
    use crate::protocol_data_unit::segment::report_segment::reception_claim::ReceptionClaim;
    use crate::protocol_data_unit::segment::report_segment::reception_claims::ReceptionClaims;
    use crate::protocol_data_unit::segment::report_segment::report_segment::ReportSegment;
    use crate::protocol_data_unit::segment::segment::Segment;
    use crate::protocol_data_unit::segment::segment::SegmentContent;
    use crate::protocol_data_unit::segment::segment_header::SegmentHeaderError;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
    use crate::protocol_data_unit::segment::segment_header::segment_header::SegmentHeader;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

    fn round_trip(segment: Segment) {
        let mut buffer = [0u8; 64];
        let encoded_length = segment.encoded_length();

        assert_eq!(segment.encode(&mut buffer), Ok(encoded_length));
        assert_eq!(Segment::decode(&buffer[..encoded_length]), Ok((segment, encoded_length)));
        assert_eq!(segment.validate(), Ok(()));
    }

    fn segment_header(segment_type_code: SegmentTypeCode) -> SegmentHeader<'static> {
        SegmentHeader::new(segment_type_code, SessionIdentifier::new(0x4000, 1), Extensions::Decoded(&[]))
    }

    #[test]
    fn encodes_and_decodes_every_segment_type() {
        let reception_claims = [ReceptionClaim::new(0, 6000)];

        round_trip(Segment::new(segment_header(SegmentTypeCode::RedData), SegmentContent::DataSegment(DataSegment::new(1, 0, None, None, &[1, 2])), Extensions::Decoded(&[])));
        round_trip(Segment::new(
            segment_header(SegmentTypeCode::RedDataCheckpointEndOfRedPartEndOfBlock),
            SegmentContent::DataSegment(DataSegment::new(1, 2, Some(9), Some(0), &[3])),
            Extensions::Decoded(&[]),
        ));
        round_trip(Segment::new(segment_header(SegmentTypeCode::GreenDataEndOfBlock), SegmentContent::DataSegment(DataSegment::new(1, 3, None, None, &[4])), Extensions::Decoded(&[])));
        round_trip(Segment::new(
            segment_header(SegmentTypeCode::ReportSegment),
            SegmentContent::ReportSegment(ReportSegment::new(1, 9, 6000, 0, ReceptionClaims::Decoded(&reception_claims))),
            Extensions::Decoded(&[]),
        ));
        round_trip(Segment::new(segment_header(SegmentTypeCode::ReportAcknowledgmentSegment), SegmentContent::ReportAcknowledgmentSegment(ReportAcknowledgmentSegment::new(1)), Extensions::Decoded(&[])));
        round_trip(Segment::new(segment_header(SegmentTypeCode::CancelSegmentFromBlockSender), SegmentContent::CancelSegment(CancelSegment::new(ReasonCode::ClientServiceCanceledSession)), Extensions::Decoded(&[])));
        round_trip(Segment::new(segment_header(SegmentTypeCode::CancelSegmentFromBlockReceiver), SegmentContent::CancelSegment(CancelSegment::new(ReasonCode::UnreachableClientService)), Extensions::Decoded(&[])));
        round_trip(Segment::new(segment_header(SegmentTypeCode::CancelAcknowledgmentSegmentToBlockSender), SegmentContent::CancelAcknowledgmentSegment, Extensions::Decoded(&[])));
        round_trip(Segment::new(segment_header(SegmentTypeCode::CancelAcknowledgmentSegmentToBlockReceiver), SegmentContent::CancelAcknowledgmentSegment, Extensions::Decoded(&[])));
    }

    #[test]
    fn encodes_and_decodes_header_and_trailer_extensions() {
        let header_extensions = [Extension::new(0x00, &[0x00, 0x24])];
        let trailer_extensions = [Extension::new(0x00, &[0xAA; 10])];

        round_trip(Segment::new(
            SegmentHeader::new(SegmentTypeCode::CancelAcknowledgmentSegmentToBlockSender, SessionIdentifier::new(1, 1), Extensions::Decoded(&header_extensions)),
            SegmentContent::CancelAcknowledgmentSegment,
            Extensions::Decoded(&trailer_extensions),
        ));
    }

    #[test]
    fn decodes_only_the_first_segment() {
        let buffer = [0x09, 0x01, 0x01, 0x00, 0x05, 0x09, 0x01, 0x01, 0x00, 0x06];

        assert_eq!(
            Segment::decode(&buffer),
            Ok((Segment::new(segment_header_with(1), SegmentContent::ReportAcknowledgmentSegment(ReportAcknowledgmentSegment::new(5)), Extensions::Decoded(&[])), 5))
        );
    }

    fn segment_header_with(session_originator: u64) -> SegmentHeader<'static> {
        SegmentHeader::new(SegmentTypeCode::ReportAcknowledgmentSegment, SessionIdentifier::new(session_originator, 1), Extensions::Decoded(&[]))
    }

    #[test]
    fn rejects_a_segment_content_mismatch() {
        let mut buffer = [0u8; 16];
        let segment = Segment::new(segment_header(SegmentTypeCode::RedDataCheckpoint), SegmentContent::DataSegment(DataSegment::new(1, 0, None, None, &[])), Extensions::Decoded(&[]));

        assert_eq!(segment.encode(&mut buffer), Err(SegmentError::SegmentContentMismatch));
        assert_eq!(segment.validate(), Err(SegmentError::SegmentContentMismatch));
    }

    #[test]
    fn rejects_an_invalid_version_number() {
        let (segment, _) = Segment::decode(&[0x19, 0x01, 0x01, 0x00, 0x05]).unwrap();

        assert_eq!(segment.validate(), Err(SegmentError::SegmentHeaderError(SegmentHeaderError::InvalidVersionNumber)));
    }

    #[test]
    fn rejects_invalid_segment_content() {
        let reception_claims = [ReceptionClaim::new(0, 0)];
        let report_segment = Segment::new(segment_header(SegmentTypeCode::ReportSegment), SegmentContent::ReportSegment(ReportSegment::new(1, 0, 10, 0, ReceptionClaims::Decoded(&reception_claims))), Extensions::Decoded(&[]));
        let data_segment = Segment::new(segment_header(SegmentTypeCode::RedDataCheckpoint), SegmentContent::DataSegment(DataSegment::new(1, 0, Some(0), Some(0), &[])), Extensions::Decoded(&[]));

        assert_eq!(report_segment.validate(), Err(SegmentError::ReportSegmentError(ReportSegmentError::InvalidReceptionClaimLength)));
        assert_eq!(data_segment.validate(), Err(SegmentError::DataSegmentError(DataSegmentError::InvalidCheckpointSerialNumber)));
    }

    #[test]
    fn rejects_a_truncated_segment() {
        assert!(matches!(Segment::decode(&[0x00, 0x01, 0x01, 0x00, 0x01, 0x00, 0x02, 0xAA]), Err(SegmentError::DataSegmentError(DataSegmentError::InvalidLength))));
        assert!(matches!(Segment::decode(&[0x0D, 0x01, 0x01, 0x01]), Err(SegmentError::ExtensionError(_))));
        assert!(matches!(Segment::decode(&[0x0C, 0x01, 0x01, 0x00]), Err(SegmentError::CancelSegmentError(_))));
    }

    #[test]
    fn rejects_a_short_buffer() {
        let segment = Segment::new(segment_header(SegmentTypeCode::CancelAcknowledgmentSegmentToBlockSender), SegmentContent::CancelAcknowledgmentSegment, Extensions::Decoded(&[]));

        assert_eq!(segment.encode(&mut [0u8; 2]), Err(SegmentError::InvalidLength));
    }
}
