use crate::function::AdministrativeRecordRequest;
use crate::function::BundleWriter;
use crate::function::ProcedureError;
use crate::function::StatusReportKind;
use crate::function::bundle_protocol_agent_state::BundleState;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::custody_transfer_requested;
use crate::function::decode_slot;
use crate::function::destination_is_singleton;
use crate::function::generate_administrative_record;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::same_bundle;
use crate::function::split_working_buffer;
use crate::function::store_bundle;
use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use crate::protocol_data_unit::bundle::bundle::Bundle;
use crate::protocol_data_unit::canonical_bundle_block::canonical_bundle_block::CanonicalBundleBlock;
use crate::protocol_data_unit::custody_transfer_enhancement_block::BLOCK_TYPE_CODE_CUSTODY_TRANSFER_ENHANCEMENT_BLOCK;

/// RFC 5050 - 5.6 Bundle Reception
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceptionOutcome {
    Dispatch(usize),
    Delete { index: usize, reason_code: StatusReportReasonCode },
    Discarded,
}

/// RFC 5050 - 5.6 Bundle Reception
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BundleReceptionProcedure;

impl BundleReceptionProcedure {
    /// RFC 5050 - 5.6 Bundle Reception
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.6 Bundle Reception
    pub fn receive<Mib: ManagementInformationBase, Neighbor: Copy>(
        &self,
        management_information_base: &Mib,
        state: &mut BundleProtocolAgentState<'_, Neighbor>,
        received: &[u8],
        now: DelayTolerantNetworkingTime,
    ) -> Result<ReceptionOutcome, ProcedureError> {
        let bundle = match Bundle::decode(received) {
            Ok((bundle, _)) => bundle,
            Err(_) => return Ok(ReceptionOutcome::Discarded),
        };

        if bundle.validate().is_err() {
            return Ok(ReceptionOutcome::Discarded);
        }

        let extended_class_of_service_block_type_code = management_information_base.extended_class_of_service_block_type_code();
        let aggregate_custody_signals_enabled = management_information_base.aggregate_custody_signals_enabled();
        let is_processable = |canonical_bundle_block: &CanonicalBundleBlock<'_>| {
            canonical_bundle_block.is_bundle_payload_block()
                || canonical_bundle_block.block_type_code == extended_class_of_service_block_type_code
                || (aggregate_custody_signals_enabled && canonical_bundle_block.block_type_code == BLOCK_TYPE_CODE_CUSTODY_TRANSFER_ENHANCEMENT_BLOCK)
        };

        let is_kept = |canonical_bundle_block: &CanonicalBundleBlock<'_>| {
            is_processable(canonical_bundle_block)
                || canonical_bundle_block.block_processing_control_flags.delete_bundle_if_block_cannot_be_processed()
                || !canonical_bundle_block.block_processing_control_flags.discard_block_if_it_cannot_be_processed()
        };

        let kept_block_count = bundle.canonical_bundle_blocks.iter().filter(|canonical_bundle_block| is_kept(canonical_bundle_block)).count();
        let mut unintelligible_block_reports = 0;
        let mut delete = false;

        let bundle_length = {
            let (_, _, bundle_buffer) = match split_working_buffer(state.working_buffer) {
                Ok(buffers) => buffers,
                Err(error) => return Err(error),
            };

            let mut bundle_writer = BundleWriter::new(bundle_buffer);

            if let Err(error) = bundle_writer.primary_bundle_block(&bundle.primary_bundle_block) {
                return Err(error);
            }

            let mut written_block_count = 0;

            for canonical_bundle_block in bundle.canonical_bundle_blocks.iter() {
                if !is_processable(&canonical_bundle_block) {
                    let block_processing_control_flags = canonical_bundle_block.block_processing_control_flags;

                    if block_processing_control_flags.transmit_status_report_if_block_cannot_be_processed() {
                        unintelligible_block_reports += 1;
                    }

                    if block_processing_control_flags.delete_bundle_if_block_cannot_be_processed() {
                        delete = true;
                    }
                }

                if !is_kept(&canonical_bundle_block) {
                    continue;
                }

                let mut written_block = canonical_bundle_block;

                if !is_processable(&canonical_bundle_block) && !canonical_bundle_block.block_processing_control_flags.delete_bundle_if_block_cannot_be_processed() {
                    written_block.block_processing_control_flags.set_block_was_forwarded_without_being_processed(true);
                }

                written_block_count += 1;

                if let Err(error) = bundle_writer.canonical_bundle_block(&written_block, written_block_count == kept_block_count) {
                    return Err(error);
                }
            }

            bundle_writer.length
        };

        let reception_number = state.next_reception_number();
        let mut bundle_state = BundleState::new(None, reception_number);

        bundle_state.retention_constraints.dispatch_pending = true;

        let index = match store_bundle(state, bundle_length, bundle_state) {
            Ok(index) => index,
            Err(error) => return Err(error),
        };

        if bundle.primary_bundle_block.bundle_processing_control_flags.request_reporting_of_bundle_reception() {
            let administrative_record_request = AdministrativeRecordRequest::BundleStatusReport {
                status_report_kind: StatusReportKind::Reception,
                reason_code: StatusReportReasonCode::NoAdditionalInformation,
                mandatory: false,
            };

            if let Err(error) = generate_administrative_record(management_information_base, state, index, administrative_record_request, now) {
                return Err(error);
            }
        }

        for _ in 0..unintelligible_block_reports {
            let administrative_record_request = AdministrativeRecordRequest::BundleStatusReport {
                status_report_kind: StatusReportKind::Reception,
                reason_code: StatusReportReasonCode::BlockUnintelligible,
                mandatory: false,
            };

            if let Err(error) = generate_administrative_record(management_information_base, state, index, administrative_record_request, now) {
                return Err(error);
            }
        }

        if delete {
            return Ok(ReceptionOutcome::Delete {
                index,
                reason_code: StatusReportReasonCode::BlockUnintelligible,
            });
        }

        let redundant = {
            let received_bundle = match decode_slot(state.stored_bundles, index) {
                Ok(received_bundle) => received_bundle,
                Err(error) => return Err(error),
            };

            custody_transfer_requested(&received_bundle)
                && destination_is_singleton(&received_bundle)
                && (0..state.stored_bundles.len()).any(|other_index| {
                    let custody_accepted = match &state.stored_bundles[other_index].state {
                        Some(other_state) => other_state.retention_constraints.custody_accepted,
                        None => false,
                    };

                    match decode_slot(state.stored_bundles, other_index) {
                        Ok(other) => other_index != index && custody_accepted && same_bundle(&received_bundle, &other),
                        Err(_) => false,
                    }
                })
        };

        if redundant {
            let administrative_record_request = AdministrativeRecordRequest::CustodySignal {
                custody_transfer_succeeded: false,
                reason_code: CustodySignalReasonCode::RedundantReception,
            };

            if let Err(error) = generate_administrative_record(management_information_base, state, index, administrative_record_request, now) {
                return Err(error);
            }

            match state.bundle_state_mut(index) {
                Ok(bundle_state) => bundle_state.retention_constraints.dispatch_pending = false,
                Err(error) => return Err(error),
            }

            state.discard_if_unconstrained(index);

            return Ok(ReceptionOutcome::Discarded);
        }

        Ok(ReceptionOutcome::Dispatch(index))
    }
}

#[cfg(test)]
mod test {
    use crate::function::NewBundle;
    use crate::function::ProcedureError;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::bundle_reception_procedure::bundle_reception_procedure::BundleReceptionProcedure;
    use crate::function::bundle_reception_procedure::bundle_reception_procedure::ReceptionOutcome;
    use crate::function::decode_stored_bundle;
    use crate::function::encode_new_bundle;
    use crate::function::test::CUSTODY_TRANSFER_REQUESTED;
    use crate::function::test::REPORT_RECEPTION;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::agent_state;
    use crate::function::test::endpoint_identifier;
    use crate::function::test::stored_bundle_count;
    use crate::function::test::time;
    use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
    use crate::protocol_data_unit::administrative_record::administrative_record::AdministrativeRecord;
    use crate::protocol_data_unit::block_processing_control_flags::block_processing_control_flags::BlockProcessingControlFlags;
    use crate::protocol_data_unit::bundle::bundle::Bundle;
    use crate::protocol_data_unit::bundle::canonical_bundle_blocks::CanonicalBundleBlocks;
    use crate::protocol_data_unit::bundle_processing_control_flags::bundle_processing_control_flags::BundleProcessingControlFlags;
    use crate::protocol_data_unit::canonical_bundle_block::canonical_bundle_block::CanonicalBundleBlock;
    use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;

    const REPORT_IF_UNPROCESSABLE: u64 = 1 << 1;
    const DELETE_IF_UNPROCESSABLE: u64 = 1 << 2;
    const DISCARD_IF_UNPROCESSABLE: u64 = 1 << 4;
    const FORWARDED_WITHOUT_BEING_PROCESSED: u64 = 1 << 5;

    fn with_extension_block(flags: u64, block_flags: u64, buffer: &mut [u8]) -> usize {
        let mut dictionary_buffer = [0u8; 128];
        let mut plain = [0u8; 512];
        let new_bundle = NewBundle {
            bundle_processing_control_flags: BundleProcessingControlFlags::new(flags),
            destination: endpoint_identifier(b"ipn:3.1"),
            source: endpoint_identifier(b"ipn:1.1"),
            report_to: endpoint_identifier(b"ipn:1.2"),
            custodian: endpoint_identifier(b"ipn:1.0"),
            creation_timestamp: CreationTimestamp::new(100, 0),
            lifetime: 1000,
            extended_class_of_service: None,
            fragment: None,
            payload: b"data",
        };

        let plain_length = encode_new_bundle(&new_bundle, &mut dictionary_buffer, &mut plain).unwrap();
        let bundle = Bundle::decode(&plain[..plain_length]).unwrap().0;
        let mut last_block = BlockProcessingControlFlags::default();

        last_block.set_last_block(true);

        let blocks = [
            CanonicalBundleBlock::new(200, BlockProcessingControlFlags::new(block_flags), None, &[1, 2]),
            CanonicalBundleBlock::bundle_payload_block(last_block, b"data"),
        ];

        Bundle::new(bundle.primary_bundle_block, CanonicalBundleBlocks::Decoded(&blocks)).encode(buffer).unwrap()
    }

    fn reception_reports(state: &crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState<'_, u8>, index: usize) -> usize {
        (0..state.stored_bundles.len())
            .filter(|report_index| *report_index != index)
            .filter(|report_index| decode_stored_bundle(state, *report_index).is_ok_and(|bundle| bundle.primary_bundle_block.bundle_processing_control_flags.application_data_unit_is_an_administrative_record()))
            .count()
    }

    #[test]
    fn stores_a_received_bundle_for_dispatch() {
        agent_state!(state, 2);
        let mut received = [0u8; 256];
        let received_length = TestBundle::new(SINGLETON | REPORT_RECEPTION, b"data").encode(&mut received);

        let index = match BundleReceptionProcedure::new().receive(&TestManagementInformationBase::new(2), &mut state, &received[..received_length], time(5)).unwrap() {
            ReceptionOutcome::Dispatch(index) => index,
            _ => panic!(),
        };

        assert!(state.bundle_state(index).unwrap().retention_constraints.dispatch_pending);
        assert_eq!(state.stored_bundles[index].bytes(), &received[..received_length]);
        assert_eq!(reception_reports(&state, index), 1);
    }

    #[test]
    fn discards_a_malformed_bundle() {
        agent_state!(state, 1);

        assert_eq!(BundleReceptionProcedure::new().receive(&TestManagementInformationBase::new(2), &mut state, &[0x06, 0x00], time(5)), Ok(ReceptionOutcome::Discarded));
        assert_eq!(stored_bundle_count(&state), 0);
    }

    #[test]
    fn deletes_a_bundle_with_an_unprocessable_block_requiring_deletion() {
        agent_state!(state, 2);
        let mut received = [0u8; 256];
        let received_length = with_extension_block(SINGLETON, DELETE_IF_UNPROCESSABLE | REPORT_IF_UNPROCESSABLE, &mut received);

        let outcome = BundleReceptionProcedure::new().receive(&TestManagementInformationBase::new(2), &mut state, &received[..received_length], time(5)).unwrap();

        match outcome {
            ReceptionOutcome::Delete { index, reason_code } => {
                assert_eq!(reason_code, StatusReportReasonCode::BlockUnintelligible);
                assert_eq!(reception_reports(&state, index), 1);
            },
            _ => panic!(),
        }
    }

    #[test]
    fn removes_an_unprocessable_block_requiring_discard() {
        agent_state!(state, 1);
        let mut received = [0u8; 256];
        let received_length = with_extension_block(SINGLETON, DISCARD_IF_UNPROCESSABLE, &mut received);

        let index = match BundleReceptionProcedure::new().receive(&TestManagementInformationBase::new(2), &mut state, &received[..received_length], time(5)).unwrap() {
            ReceptionOutcome::Dispatch(index) => index,
            _ => panic!(),
        };

        let bundle = decode_stored_bundle(&state, index).unwrap();
        let mut blocks = bundle.canonical_bundle_blocks.iter();

        assert!(blocks.next().unwrap().is_bundle_payload_block());
        assert!(blocks.next().is_none());
    }

    #[test]
    fn flags_an_unprocessable_block_forwarded_without_processing() {
        agent_state!(state, 1);
        let mut received = [0u8; 256];
        let received_length = with_extension_block(SINGLETON, 0, &mut received);

        let index = match BundleReceptionProcedure::new().receive(&TestManagementInformationBase::new(2), &mut state, &received[..received_length], time(5)).unwrap() {
            ReceptionOutcome::Dispatch(index) => index,
            _ => panic!(),
        };

        let bundle = decode_stored_bundle(&state, index).unwrap();
        let block = bundle.canonical_bundle_blocks.iter().next().unwrap();

        assert_eq!(block.block_type_code, 200);
        assert_eq!(block.block_processing_control_flags.value & FORWARDED_WITHOUT_BEING_PROCESSED, FORWARDED_WITHOUT_BEING_PROCESSED);
    }

    #[test]
    fn signals_redundant_custody_transfer() {
        agent_state!(state, 3);
        let mut custodial = BundleState::new(None, 0);

        custodial.retention_constraints.custody_accepted = true;

        TestBundle::new(SINGLETON | CUSTODY_TRANSFER_REQUESTED, b"data").store(&mut state, custodial).unwrap();

        let mut received = [0u8; 256];
        let received_length = TestBundle::new(SINGLETON | CUSTODY_TRANSFER_REQUESTED, b"data").encode(&mut received);

        assert_eq!(BundleReceptionProcedure::new().receive(&TestManagementInformationBase::new(2), &mut state, &received[..received_length], time(5)), Ok(ReceptionOutcome::Discarded));
        assert_eq!(stored_bundle_count(&state), 2);

        let custody_signal = (0..3).find(|index| decode_stored_bundle(&state, *index).is_ok_and(|bundle| bundle.primary_bundle_block.bundle_processing_control_flags.application_data_unit_is_an_administrative_record())).unwrap();
        let bundle = decode_stored_bundle(&state, custody_signal).unwrap();

        match AdministrativeRecord::decode(bundle.bundle_payload_block().unwrap().block_type_specific_data).unwrap() {
            AdministrativeRecord::CustodySignal(custody_signal) => assert!(!custody_signal.custody_transfer_succeeded),
            _ => panic!(),
        }
    }

    #[test]
    fn rejects_a_bundle_when_storage_is_full() {
        agent_state!(state, 1);
        TestBundle::new(0, b"full").store(&mut state, BundleState::new(None, 0)).unwrap();

        let mut received = [0u8; 256];
        let received_length = TestBundle::new(SINGLETON, b"data").encode(&mut received);

        assert_eq!(BundleReceptionProcedure::new().receive(&TestManagementInformationBase::new(2), &mut state, &received[..received_length], time(5)), Err(ProcedureError::BundlePoolFull));
    }
}
