use crate::function::scope_list::Scope;
use crate::function::scope_list::scope_list::ScopeList;
use crate::function::transmission_session::Checkpoint;
use crate::function::transmission_session::TransmissionSessionState;

/// RFC 5326 - 6.20 Close Session
#[derive(Debug)]
pub struct TransmissionSession<'s> {
    pub block: &'s mut [u8],
    pub claimed_scopes: ScopeList<'s>,
    pub checkpoints: &'s mut [Option<Checkpoint>],
    pub report_serial_numbers: &'s mut [Option<u64>],
    pub state: Option<TransmissionSessionState>,
}

impl<'s> TransmissionSession<'s> {
    /// RFC 5326 - 6.20 Close Session
    pub fn new(block: &'s mut [u8], claimed_scopes: &'s mut [Scope], checkpoints: &'s mut [Option<Checkpoint>], report_serial_numbers: &'s mut [Option<u64>]) -> Self {
        Self {
            block,
            claimed_scopes: ScopeList::new(claimed_scopes),
            checkpoints,
            report_serial_numbers,
            state: None,
        }
    }

    /// RFC 5326 - 6.20 Close Session
    pub fn close(&mut self) {
        self.claimed_scopes.clear();
        self.checkpoints.iter_mut().for_each(|checkpoint| *checkpoint = None);
        self.report_serial_numbers.iter_mut().for_each(|report_serial_number| *report_serial_number = None);
        self.state = None;
    }

    /// RFC 5326 - 6.12 Signify Transmission Completion
    pub fn is_red_part_received(&self) -> bool {
        match self.state {
            Some(state) => self.claimed_scopes.contains(Scope::new(0, state.red_part_length)),
            None => false,
        }
    }

    /// RFC 5326 - 6.2 Start Checkpoint Timer
    pub fn checkpoint_index(&self, checkpoint_serial_number: u64) -> Option<usize> {
        self.checkpoints.iter().position(|checkpoint| matches!(checkpoint, Some(checkpoint) if checkpoint.checkpoint_serial_number == checkpoint_serial_number))
    }
}

#[cfg(test)]
mod test {
    use crate::function::scope_list::Scope;
    use crate::function::transmission_session::Checkpoint;
    use crate::function::transmission_session::TransmissionSessionState;
    use crate::function::transmission_session::transmission_session::TransmissionSession;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

    #[test]
    fn tracks_red_part_reception_and_closes() {
        let mut block = [0u8; 8];
        let mut claimed_scopes = [Scope::default(); 2];
        let mut checkpoints = [None; 1];
        let mut report_serial_numbers = [None; 1];
        let mut transmission_session = TransmissionSession::new(&mut block, &mut claimed_scopes, &mut checkpoints, &mut report_serial_numbers);

        assert!(!transmission_session.is_red_part_received());

        transmission_session.state = Some(TransmissionSessionState {
            session_identifier: SessionIdentifier::new(1, 1),
            destination_client_service_identifier: 1,
            destination_ltp_engine_identifier: 2,
            block_length: 8,
            red_part_length: 4,
            next_checkpoint_serial_number: 1,
            data_segment_dequeued: false,
            end_of_block_dequeued: false,
            retransmission_cycles: 0,
            cancellation: None,
        });
        transmission_session.checkpoints[0] = Some(Checkpoint {
            checkpoint_serial_number: 7,
            report_serial_number: 0,
            lower_bound: 0,
            upper_bound: 4,
            segment_type_code: SegmentTypeCode::RedDataCheckpointEndOfRedPart,
            transmission_count: 1,
            timer: None,
        });

        assert_eq!(transmission_session.checkpoint_index(7), Some(0));
        assert_eq!(transmission_session.checkpoint_index(8), None);

        transmission_session.claimed_scopes.insert(Scope::new(0, 4)).unwrap();

        assert!(transmission_session.is_red_part_received());

        transmission_session.close();

        assert!(transmission_session.state.is_none());
        assert_eq!(transmission_session.checkpoints[0], None);
        assert_eq!(transmission_session.claimed_scopes.length, 0);
    }
}
