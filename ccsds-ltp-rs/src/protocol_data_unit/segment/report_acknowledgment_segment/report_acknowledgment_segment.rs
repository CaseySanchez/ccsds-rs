use crate::protocol_data_unit::segment::report_acknowledgment_segment::ReportAcknowledgmentSegmentError;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// RFC 5326 - 3.2.3 Report Acknowledgment Segment
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportAcknowledgmentSegment {
    pub report_serial_number: u64,
}

impl ReportAcknowledgmentSegment {
    /// RFC 5326 - 3.2.3 Report Acknowledgment Segment
    pub fn new(report_serial_number: u64) -> Self {
        Self { report_serial_number }
    }

    /// RFC 5326 - 3.2.3 Report Acknowledgment Segment
    pub fn decode(buffer: &[u8]) -> Result<(Self, usize), ReportAcknowledgmentSegmentError> {
        match SelfDelimitingNumericValue::decode(buffer) {
            Ok((report_serial_number, report_serial_number_length)) => Ok((Self::new(report_serial_number.value), report_serial_number_length)),
            Err(error) => Err(ReportAcknowledgmentSegmentError::SelfDelimitingNumericValueError(error)),
        }
    }

    /// RFC 5326 - 3.2.3 Report Acknowledgment Segment
    pub fn encoded_length(&self) -> usize {
        SelfDelimitingNumericValue::new(self.report_serial_number).encoded_length()
    }

    /// RFC 5326 - 3.2.3 Report Acknowledgment Segment
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, ReportAcknowledgmentSegmentError> {
        match SelfDelimitingNumericValue::new(self.report_serial_number).encode(buffer) {
            Ok(report_serial_number_length) => Ok(report_serial_number_length),
            Err(error) => Err(ReportAcknowledgmentSegmentError::SelfDelimitingNumericValueError(error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::segment::report_acknowledgment_segment::ReportAcknowledgmentSegmentError;
    use crate::protocol_data_unit::segment::report_acknowledgment_segment::report_acknowledgment_segment::ReportAcknowledgmentSegment;
    use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

    #[test]
    fn encodes_and_decodes_a_report_acknowledgment_segment() {
        let report_acknowledgment_segment = ReportAcknowledgmentSegment::new(0x3FFF);
        let mut buffer = [0u8; 4];

        assert_eq!(report_acknowledgment_segment.encoded_length(), 2);
        assert_eq!(report_acknowledgment_segment.encode(&mut buffer), Ok(2));
        assert_eq!(ReportAcknowledgmentSegment::decode(&buffer), Ok((report_acknowledgment_segment, 2)));
    }

    #[test]
    fn rejects_a_truncated_report_acknowledgment_segment() {
        assert_eq!(ReportAcknowledgmentSegment::decode(&[0x81]), Err(ReportAcknowledgmentSegmentError::SelfDelimitingNumericValueError(SelfDelimitingNumericValueError::InvalidLength)));
    }
}
