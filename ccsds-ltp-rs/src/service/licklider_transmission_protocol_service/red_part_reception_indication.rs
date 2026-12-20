use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

/// CCSDS 734.1-B-1 - 4.4.7 RedPartReception.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RedPartReceptionIndication<RedPartBytes> {
    pub session_identifier: SessionIdentifier,
    pub red_part_bytes: RedPartBytes,
    pub end_of_block: bool,
    pub source_ltp_engine_identifier: u64,
}

impl<RedPartBytes: AsRef<[u8]>> RedPartReceptionIndication<RedPartBytes> {
    /// CCSDS 734.1-B-1 - 4.4.7 RedPartReception.indication
    pub fn new(session_identifier: SessionIdentifier, red_part_bytes: RedPartBytes, end_of_block: bool, source_ltp_engine_identifier: u64) -> Self {
        Self {
            session_identifier,
            red_part_bytes,
            end_of_block,
            source_ltp_engine_identifier,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
    use crate::service::licklider_transmission_protocol_service::red_part_reception_indication::RedPartReceptionIndication;

    #[test]
    fn holds_each_parameter() {
        let indication = RedPartReceptionIndication::new(SessionIdentifier::new(0x4000, 1), &[1, 2], false, 0x4000);

        assert_eq!(indication.session_identifier, SessionIdentifier::new(0x4000, 1));
        assert_eq!(indication.red_part_bytes, &[1, 2]);
        assert!(!indication.end_of_block);
        assert_eq!(indication.source_ltp_engine_identifier, 0x4000);
    }
}
