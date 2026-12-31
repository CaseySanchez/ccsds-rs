use crate::function::transaction::Extent;
use crate::function::transaction::extent_list::ExtentList;
use crate::function::transaction::receiving_transaction::NegativeAcknowledgmentSequence;
use crate::function::transaction::receiving_transaction::ReceivingTransactionState;

/// CCSDS 727.0-B-5 - 4.6.4.3.3 Acknowledged Mode Procedures at the Receiving Entity
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NegativeAcknowledgmentScope {
    pub scope: Extent,
    pub metadata_requested: bool,
    pub number_of_segment_requests: usize,
}

/// CCSDS 727.0-B-5 - 4.6.4.3 Acknowledged Mode Procedures at the Receiving Entity
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LostSegmentDetectionProcedure;

impl LostSegmentDetectionProcedure {
    /// CCSDS 727.0-B-5 - 4.6.4.3.1 Acknowledged Mode Procedures at the Receiving Entity
    pub fn is_missing(&self, state: &ReceivingTransactionState, received_extents: &ExtentList<'_>) -> bool {
        let end = match state.end_of_file {
            Some(end_of_file) => end_of_file.file_size,
            None => state.progress,
        };

        !state.metadata_received || received_extents.next_gap(Extent::new(0, end)).is_some()
    }

    /// CCSDS 727.0-B-5 - 4.6.4.6 Deferred Lost Segment Detection Procedures at the Receiving Entity
    pub fn is_unrequested(&self, state: &ReceivingTransactionState, received_extents: &ExtentList<'_>) -> bool {
        let end = match state.end_of_file {
            Some(end_of_file) => end_of_file.file_size,
            None => state.progress,
        };

        (!state.metadata_received && !state.metadata_requested) || received_extents.next_gap(Extent::new(state.end_of_scope, end)).is_some()
    }

    /// CCSDS 727.0-B-5 - 4.6.4.3.3 Acknowledged Mode Procedures at the Receiving Entity
    pub fn issue(&self, state: &mut ReceivingTransactionState, negative_acknowledgment_timer_expired: bool) {
        let end = match state.end_of_file {
            Some(end_of_file) => end_of_file.file_size,
            None => state.progress,
        };

        let start = match state.negative_acknowledgment_sequence {
            _ if negative_acknowledgment_timer_expired => 0,
            Some(negative_acknowledgment_sequence) => negative_acknowledgment_sequence.scope.start,
            None => state.end_of_scope.min(end),
        };

        state.negative_acknowledgment_sequence = Some(NegativeAcknowledgmentSequence {
            scope: Extent::new(start, end),
            metadata_requested: !state.metadata_received,
        });
        state.metadata_requested |= !state.metadata_received;
        state.end_of_scope = end;
    }

    /// CCSDS 727.0-B-5 - 4.6.4.3.3 Acknowledged Mode Procedures at the Receiving Entity
    pub fn next_scope(&self, state: &mut ReceivingTransactionState, received_extents: &ExtentList<'_>, segment_requests_maximum: usize) -> Option<NegativeAcknowledgmentScope> {
        let negative_acknowledgment_sequence = match state.negative_acknowledgment_sequence.take() {
            Some(negative_acknowledgment_sequence) if segment_requests_maximum > 0 => negative_acknowledgment_sequence,
            _ => return None,
        };

        let metadata_requested = negative_acknowledgment_sequence.metadata_requested && !state.metadata_received;
        let mut number_of_segment_requests = usize::from(metadata_requested);
        let mut position = negative_acknowledgment_sequence.scope.start;

        while let Some(gap) = received_extents.next_gap(Extent::new(position, negative_acknowledgment_sequence.scope.end)) {
            if number_of_segment_requests == segment_requests_maximum {
                state.negative_acknowledgment_sequence = Some(NegativeAcknowledgmentSequence {
                    scope: Extent::new(position, negative_acknowledgment_sequence.scope.end),
                    metadata_requested: false,
                });

                return Some(NegativeAcknowledgmentScope {
                    scope: Extent::new(negative_acknowledgment_sequence.scope.start, position),
                    metadata_requested,
                    number_of_segment_requests,
                });
            }

            number_of_segment_requests += 1;
            position = gap.end;
        }

        Some(NegativeAcknowledgmentScope {
            scope: negative_acknowledgment_sequence.scope,
            metadata_requested,
            number_of_segment_requests,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::function::lost_segment_detection_procedure::lost_segment_detection_procedure::LostSegmentDetectionProcedure;
    use crate::function::lost_segment_detection_procedure::lost_segment_detection_procedure::NegativeAcknowledgmentScope;
    use crate::function::test_support::receiving_transaction_state;
    use crate::function::transaction::Extent;
    use crate::function::transaction::extent_list::ExtentList;
    use crate::function::transaction::receiving_transaction::ReceivedEndOfFile;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;

    #[test]
    fn divides_sequence_into_consecutive_scopes() {
        let mut extents = [Extent::default(); 4];
        let mut received_extents = ExtentList::new(&mut extents);
        let mut receiving = receiving_transaction_state(TransmissionMode::Acknowledged);

        for start in [10, 30, 50] {
            assert_eq!(received_extents.add(Extent::new(start, start + 10)), Ok(()));
        }

        receiving.end_of_file = Some(ReceivedEndOfFile { file_size: 70, file_checksum: 0 });

        assert!(LostSegmentDetectionProcedure.is_missing(&receiving, &received_extents));
        assert!(LostSegmentDetectionProcedure.is_unrequested(&receiving, &received_extents));

        LostSegmentDetectionProcedure.issue(&mut receiving, false);

        assert!(!LostSegmentDetectionProcedure.is_unrequested(&receiving, &received_extents));

        let scopes: [(u64, u64, bool, usize); 3] = [(0, 10, true, 2), (10, 50, false, 2), (50, 70, false, 1)];

        for (start, end, metadata_requested, number_of_segment_requests) in scopes {
            assert_eq!(
                LostSegmentDetectionProcedure.next_scope(&mut receiving, &received_extents, 2),
                Some(NegativeAcknowledgmentScope {
                    scope: Extent::new(start, end),
                    metadata_requested,
                    number_of_segment_requests,
                })
            );
        }

        assert_eq!(LostSegmentDetectionProcedure.next_scope(&mut receiving, &received_extents, 2), None);
    }

    #[test]
    fn starts_at_previous_end_of_scope_unless_timer_expired() {
        let mut extents = [Extent::default(); 4];
        let received_extents = ExtentList::new(&mut extents);
        let mut receiving = receiving_transaction_state(TransmissionMode::Acknowledged);

        receiving.metadata_received = true;
        receiving.progress = 20;
        LostSegmentDetectionProcedure.issue(&mut receiving, false);

        assert_eq!(LostSegmentDetectionProcedure.next_scope(&mut receiving, &received_extents, 8).unwrap().scope, Extent::new(0, 20));

        receiving.progress = 30;
        LostSegmentDetectionProcedure.issue(&mut receiving, false);

        assert_eq!(LostSegmentDetectionProcedure.next_scope(&mut receiving, &received_extents, 8).unwrap().scope, Extent::new(20, 30));

        LostSegmentDetectionProcedure.issue(&mut receiving, true);

        assert_eq!(LostSegmentDetectionProcedure.next_scope(&mut receiving, &received_extents, 8).unwrap().scope, Extent::new(0, 30));
    }

    #[test]
    fn requests_nothing_when_nothing_is_missing() {
        let mut extents = [Extent::default(); 1];
        let received_extents = ExtentList::new(&mut extents);
        let mut receiving = receiving_transaction_state(TransmissionMode::Acknowledged);

        receiving.metadata_received = true;

        assert!(!LostSegmentDetectionProcedure.is_missing(&receiving, &received_extents));

        LostSegmentDetectionProcedure.issue(&mut receiving, false);

        assert_eq!(LostSegmentDetectionProcedure.next_scope(&mut receiving, &received_extents, 8).unwrap().number_of_segment_requests, 0);
    }
}
