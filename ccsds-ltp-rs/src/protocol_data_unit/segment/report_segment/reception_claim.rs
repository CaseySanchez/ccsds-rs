use crate::protocol_data_unit::segment::report_segment::ReportSegmentError;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// RFC 5326 - 3.2.2 Report Segment (RS)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReceptionClaim {
    pub offset: u64,
    pub length: u64,
}

impl ReceptionClaim {
    /// RFC 5326 - 3.2.2 Report Segment (RS)
    pub fn new(offset: u64, length: u64) -> Self {
        Self { offset, length }
    }

    /// RFC 5326 - 3.2.2 Report Segment (RS)
    pub fn decode(buffer: &[u8]) -> Result<(Self, usize), ReportSegmentError> {
        let offset_start = 0;

        let (offset, offset_length) = match SelfDelimitingNumericValue::decode(&buffer[offset_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(ReportSegmentError::SelfDelimitingNumericValueError(error)),
        };

        let offset_end = offset_start + offset_length;

        let length_start = offset_end;

        let (length, length_length) = match SelfDelimitingNumericValue::decode(&buffer[length_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(ReportSegmentError::SelfDelimitingNumericValueError(error)),
        };

        let length_end = length_start + length_length;

        Ok((Self::new(offset.value, length.value), length_end))
    }

    /// RFC 5326 - 3.2.2 Report Segment (RS)
    pub fn encoded_length(&self) -> usize {
        SelfDelimitingNumericValue::new(self.offset).encoded_length() + SelfDelimitingNumericValue::new(self.length).encoded_length()
    }

    /// RFC 5326 - 3.2.2 Report Segment (RS)
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, ReportSegmentError> {
        if buffer.len() < self.encoded_length() {
            return Err(ReportSegmentError::InvalidLength);
        }

        let offset_start = 0;

        let offset_length = match SelfDelimitingNumericValue::new(self.offset).encode(&mut buffer[offset_start..]) {
            Ok(offset_length) => offset_length,
            Err(error) => return Err(ReportSegmentError::SelfDelimitingNumericValueError(error)),
        };

        let offset_end = offset_start + offset_length;

        let length_start = offset_end;

        let length_length = match SelfDelimitingNumericValue::new(self.length).encode(&mut buffer[length_start..]) {
            Ok(length_length) => length_length,
            Err(error) => return Err(ReportSegmentError::SelfDelimitingNumericValueError(error)),
        };

        let length_end = length_start + length_length;

        Ok(length_end)
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::segment::report_segment::ReportSegmentError;
    use crate::protocol_data_unit::segment::report_segment::reception_claim::ReceptionClaim;

    #[test]
    fn encodes_and_decodes_a_reception_claim() {
        let reception_claim = ReceptionClaim::new(3000, 500);
        let mut buffer = [0u8; 8];

        assert_eq!(reception_claim.encode(&mut buffer), Ok(4));
        assert_eq!(&buffer[..4], &[0x97, 0x38, 0x83, 0x74]);
        assert_eq!(ReceptionClaim::decode(&buffer), Ok((reception_claim, 4)));
    }

    #[test]
    fn rejects_a_short_buffer() {
        assert_eq!(ReceptionClaim::new(3000, 500).encode(&mut [0u8; 3]), Err(ReportSegmentError::InvalidLength));
    }
}
