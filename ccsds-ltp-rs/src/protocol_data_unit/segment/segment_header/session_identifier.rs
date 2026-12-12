/// RFC 5326 - 3.1 Segment Header
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionIdentifier {
    pub session_originator: u64,
    pub session_number: u64,
}

impl SessionIdentifier {
    /// RFC 5326 - 3.1 Segment Header
    pub fn new(session_originator: u64, session_number: u64) -> Self {
        Self {
            session_originator,
            session_number,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

    #[test]
    fn holds_the_session_originator_and_session_number() {
        let session_identifier = SessionIdentifier::new(0x4000, 7);

        assert_eq!(session_identifier.session_originator, 0x4000);
        assert_eq!(session_identifier.session_number, 7);
    }
}
