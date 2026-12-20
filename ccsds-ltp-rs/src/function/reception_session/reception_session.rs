use crate::function::reception_session::ReceptionSessionState;
use crate::function::reception_session::ReportSegmentRecord;
use crate::function::scope_list::Scope;
use crate::function::scope_list::scope_list::ScopeList;
use crate::protocol_data_unit::segment::report_segment::reception_claim::ReceptionClaim;

/// RFC 5326 - 6.20 Close Session
#[derive(Debug)]
pub struct ReceptionSession<'s, Address> {
    pub block: &'s mut [u8],
    pub received_scopes: ScopeList<'s>,
    pub report_segments: &'s mut [Option<ReportSegmentRecord>],
    pub reception_claims: &'s mut [ReceptionClaim],
    pub reception_claims_length: usize,
    pub state: Option<ReceptionSessionState<Address>>,
}

impl<'s, Address> ReceptionSession<'s, Address> {
    /// RFC 5326 - 6.20 Close Session
    pub fn new(block: &'s mut [u8], received_scopes: &'s mut [Scope], report_segments: &'s mut [Option<ReportSegmentRecord>], reception_claims: &'s mut [ReceptionClaim]) -> Self {
        Self {
            block,
            received_scopes: ScopeList::new(received_scopes),
            report_segments,
            reception_claims,
            reception_claims_length: 0,
            state: None,
        }
    }

    /// RFC 5326 - 6.20 Close Session
    pub fn close(&mut self) {
        self.received_scopes.clear();
        self.report_segments.iter_mut().for_each(|report_segment| *report_segment = None);
        self.reception_claims_length = 0;
        self.state = None;
    }

    /// RFC 5326 - 6.9 Signify Red-Part Reception
    pub fn is_red_part_received(&self) -> bool {
        match self.state.as_ref().and_then(|state| state.red_part_length) {
            Some(red_part_length) => self.received_scopes.contains(Scope::new(0, red_part_length)),
            None => false,
        }
    }

    /// RFC 5326 - 6.14 Stop RS Timer
    pub fn has_unacknowledged_report_segment(&self) -> bool {
        self.report_segments.iter().flatten().any(|report_segment| !report_segment.acknowledged)
    }

    /// RFC 5326 - 6.8 Retransmit RS
    pub fn report_segment_index(&self, report_serial_number: u64) -> Option<usize> {
        self.report_segments.iter().position(|report_segment| matches!(report_segment, Some(report_segment) if report_segment.report_serial_number == report_serial_number))
    }

    /// RFC 5326 - 3.2.2 Report Segment (RS)
    pub fn reception_claims_of(&self, report_segment: &ReportSegmentRecord) -> &[ReceptionClaim] {
        match self.reception_claims.get(report_segment.reception_claims_start..report_segment.reception_claims_end) {
            Some(reception_claims) => reception_claims,
            None => &[],
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::reception_session::ReceptionSessionState;
    use crate::function::reception_session::ReportSegmentRecord;
    use crate::function::reception_session::reception_session::ReceptionSession;
    use crate::function::scope_list::Scope;
    use crate::protocol_data_unit::segment::report_segment::reception_claim::ReceptionClaim;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

    #[test]
    fn tracks_red_part_reception_and_report_segments() {
        let mut block = [0u8; 8];
        let mut received_scopes = [Scope::default(); 2];
        let mut report_segments = [None; 2];
        let mut reception_claims = [ReceptionClaim::new(0, 0); 2];
        let mut reception_session: ReceptionSession<'_, u16> = ReceptionSession::new(&mut block, &mut received_scopes, &mut report_segments, &mut reception_claims);

        assert!(!reception_session.is_red_part_received());

        reception_session.state = Some(ReceptionSessionState {
            session_identifier: SessionIdentifier::new(1, 1),
            client_service_identifier: 1,
            underlying_communication_protocols_address: None,
            red_part_length: Some(4),
            block_length: Some(4),
            highest_red_part_offset: None,
            lowest_green_part_offset: None,
            last_primary_reception_report_upper_bound: None,
            next_report_serial_number: 1,
            reception_reports_issued: 0,
            red_part_delivered: false,
            cancellation: None,
        });
        reception_session.received_scopes.insert(Scope::new(0, 4)).unwrap();
        reception_session.reception_claims[0] = ReceptionClaim::new(0, 4);
        reception_session.reception_claims_length = 1;
        reception_session.report_segments[1] = Some(ReportSegmentRecord {
            report_serial_number: 9,
            checkpoint_serial_number: 3,
            upper_bound: 4,
            lower_bound: 0,
            reception_claims_start: 0,
            reception_claims_end: 1,
            transmission_count: 1,
            timer: None,
            acknowledged: false,
        });

        assert!(reception_session.is_red_part_received());
        assert_eq!(reception_session.report_segment_index(9), Some(1));
        assert!(reception_session.has_unacknowledged_report_segment());
        assert_eq!(reception_session.reception_claims_of(&reception_session.report_segments[1].unwrap()), &[ReceptionClaim::new(0, 4)]);

        reception_session.close();

        assert!(reception_session.state.is_none());
        assert_eq!(reception_session.report_segment_index(9), None);
    }
}
