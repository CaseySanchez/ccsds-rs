use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
use crate::service::cfdp_service::TransactionIdentifier;

/// CCSDS 727.0-B-5 - 3.4.10.2 File-Segment-Recv.indication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileSegmentReceivedIndication<'a> {
    pub transaction_identifier: TransactionIdentifier,
    pub offset: u64,
    pub length: u64,
    pub record_continuation_state: Option<RecordContinuationState>,
    pub segment_metadata: Option<&'a [u8]>,
}

impl<'a> FileSegmentReceivedIndication<'a> {
    /// CCSDS 727.0-B-5 - 3.4.10.2 File-Segment-Recv.indication
    pub fn new(transaction_identifier: TransactionIdentifier, offset: u64, length: u64, record_continuation_state: Option<RecordContinuationState>, segment_metadata: Option<&'a [u8]>) -> Self {
        Self {
            transaction_identifier,
            offset,
            length,
            record_continuation_state,
            segment_metadata,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_data::RecordContinuationState;
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::file_segment_received_indication::FileSegmentReceivedIndication;

    #[test]
    fn holds_parameters() {
        let file_segment_received_indication = FileSegmentReceivedIndication::new(TransactionIdentifier::new(1, 2), 4, 5, Some(RecordContinuationState::StartOfRecord), Some(&[1u8][..]));

        assert_eq!(file_segment_received_indication.transaction_identifier, TransactionIdentifier::new(1, 2));
        assert_eq!(file_segment_received_indication.offset, 4);
        assert_eq!(file_segment_received_indication.length, 5);
        assert_eq!(file_segment_received_indication.record_continuation_state, Some(RecordContinuationState::StartOfRecord));
        assert_eq!(file_segment_received_indication.segment_metadata, Some(&[1u8][..]));
    }
}
