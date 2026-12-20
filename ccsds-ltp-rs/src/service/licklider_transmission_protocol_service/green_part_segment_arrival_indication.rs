use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

/// CCSDS 734.1-B-1 - 4.4.6 GreenPartSegmentArrival.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GreenPartSegmentArrivalIndication<GreenPartBytes> {
    pub session_identifier: SessionIdentifier,
    pub green_part_bytes: GreenPartBytes,
    pub offset: u64,
    pub end_of_block: bool,
    pub source_ltp_engine_identifier: u64,
}

impl<GreenPartBytes: AsRef<[u8]>> GreenPartSegmentArrivalIndication<GreenPartBytes> {
    /// CCSDS 734.1-B-1 - 4.4.6 GreenPartSegmentArrival.indication
    pub fn new(session_identifier: SessionIdentifier, green_part_bytes: GreenPartBytes, offset: u64, end_of_block: bool, source_ltp_engine_identifier: u64) -> Self {
        Self {
            session_identifier,
            green_part_bytes,
            offset,
            end_of_block,
            source_ltp_engine_identifier,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
    use crate::service::licklider_transmission_protocol_service::green_part_segment_arrival_indication::GreenPartSegmentArrivalIndication;

    #[test]
    fn holds_each_parameter() {
        let indication = GreenPartSegmentArrivalIndication::new(SessionIdentifier::new(0x4000, 1), &[1, 2], 10, true, 0x4000);

        assert_eq!(indication.session_identifier, SessionIdentifier::new(0x4000, 1));
        assert_eq!(indication.green_part_bytes, &[1, 2]);
        assert_eq!(indication.offset, 10);
        assert!(indication.end_of_block);
        assert_eq!(indication.source_ltp_engine_identifier, 0x4000);
    }
}
