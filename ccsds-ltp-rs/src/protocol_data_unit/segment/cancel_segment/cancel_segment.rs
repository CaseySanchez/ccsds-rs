use crate::protocol_data_unit::segment::cancel_segment::CancelSegmentError;
use crate::protocol_data_unit::segment::cancel_segment::REASON_CODE_LENGTH;
use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;

/// RFC 5326 - 3.2.4 Session Management Segments
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CancelSegment {
    pub reason_code: ReasonCode,
}

impl CancelSegment {
    /// RFC 5326 - 3.2.4 Session Management Segments
    pub fn new(reason_code: ReasonCode) -> Self {
        Self { reason_code }
    }

    /// RFC 5326 - 3.2.4 Session Management Segments
    pub fn decode(buffer: &[u8]) -> Result<(Self, usize), CancelSegmentError> {
        let reason_code_start = 0;
        let reason_code_end = reason_code_start + REASON_CODE_LENGTH;

        if buffer.len() < reason_code_end {
            return Err(CancelSegmentError::InvalidLength);
        }

        let mut reason_code = 0u8;

        reason_code |= buffer[reason_code_start];

        Ok((Self::new(ReasonCode::from(reason_code)), reason_code_end))
    }

    /// RFC 5326 - 3.2.4 Session Management Segments
    pub fn encoded_length(&self) -> usize {
        REASON_CODE_LENGTH
    }

    /// RFC 5326 - 3.2.4 Session Management Segments
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, CancelSegmentError> {
        let reason_code_start = 0;
        let reason_code_end = reason_code_start + REASON_CODE_LENGTH;

        if buffer.len() < reason_code_end {
            return Err(CancelSegmentError::InvalidLength);
        }

        buffer[reason_code_start] = u8::from(self.reason_code);

        Ok(reason_code_end)
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::segment::cancel_segment::CancelSegmentError;
    use crate::protocol_data_unit::segment::cancel_segment::ReasonCode;
    use crate::protocol_data_unit::segment::cancel_segment::cancel_segment::CancelSegment;

    #[test]
    fn encodes_and_decodes_a_cancel_segment() {
        let mut buffer = [0u8; 1];

        assert_eq!(CancelSegment::new(ReasonCode::Miscolored).encode(&mut buffer), Ok(1));
        assert_eq!(buffer, [0x03]);
        assert_eq!(CancelSegment::decode(&buffer), Ok((CancelSegment::new(ReasonCode::Miscolored), 1)));
    }

    #[test]
    fn maps_every_reason_code() {
        assert_eq!(ReasonCode::from(0x00), ReasonCode::ClientServiceCanceledSession);
        assert_eq!(ReasonCode::from(0x01), ReasonCode::UnreachableClientService);
        assert_eq!(ReasonCode::from(0x02), ReasonCode::RetransmissionLimitExceeded);
        assert_eq!(ReasonCode::from(0x03), ReasonCode::Miscolored);
        assert_eq!(ReasonCode::from(0x04), ReasonCode::SystemErrorCondition);
        assert_eq!(ReasonCode::from(0x05), ReasonCode::RetransmissionCyclesLimitExceeded);
        assert_eq!(ReasonCode::from(0x06), ReasonCode::Reserved(0x06));
        assert_eq!(ReasonCode::from(0xFF), ReasonCode::Reserved(0xFF));

        for value in 0..=u8::MAX {
            assert_eq!(u8::from(ReasonCode::from(value)), value);
        }
    }

    #[test]
    fn rejects_a_short_buffer() {
        assert_eq!(CancelSegment::decode(&[]), Err(CancelSegmentError::InvalidLength));
        assert_eq!(CancelSegment::new(ReasonCode::Miscolored).encode(&mut []), Err(CancelSegmentError::InvalidLength));
    }
}
