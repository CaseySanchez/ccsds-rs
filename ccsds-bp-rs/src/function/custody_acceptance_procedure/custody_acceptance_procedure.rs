use crate::function::AdministrativeRecordRequest;
use crate::function::BundleWriter;
use crate::function::INTERPLANETARY_NETWORK_SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH;
use crate::function::ProcedureError;
use crate::function::StatusReportKind;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::decode_slot;
use crate::function::decode_stored_bundle;
use crate::function::encode_node_scheme_specific_part;
use crate::function::generate_administrative_record;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::node_endpoint_identifier;
use crate::function::replace_stored_bundle;
use crate::function::split_working_buffer;
use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
use crate::protocol_data_unit::endpoint_identifier::dictionary_mut::DictionaryMut;

/// RFC 5050 - 5.10.1 Custody Acceptance
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CustodyAcceptanceOutcome {
    pub index: usize,
    pub status_report: Option<usize>,
    pub custody_signal: Option<usize>,
}

/// RFC 5050 - 5.10.1 Custody Acceptance
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CustodyAcceptanceProcedure;

impl CustodyAcceptanceProcedure {
    /// RFC 5050 - 5.10.1 Custody Acceptance
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.10.1 Custody Acceptance
    pub fn accept<Mib: ManagementInformationBase, Neighbor: Copy>(
        &self,
        management_information_base: &Mib,
        state: &mut BundleProtocolAgentState<'_, Neighbor>,
        index: usize,
        now: DelayTolerantNetworkingTime,
    ) -> Result<CustodyAcceptanceOutcome, ProcedureError> {
        let (request_reporting_of_custody_acceptance, custody_transfer_countdown_interval) = match decode_stored_bundle(state, index) {
            Ok(bundle) => (
                bundle.primary_bundle_block.bundle_processing_control_flags.request_reporting_of_custody_acceptance(),
                management_information_base.custody_transfer_countdown_interval(&bundle),
            ),
            Err(error) => return Err(error),
        };

        match state.bundle_state_mut(index) {
            Ok(bundle_state) => bundle_state.retention_constraints.custody_accepted = true,
            Err(error) => return Err(error),
        }

        let mut status_report = None;

        if request_reporting_of_custody_acceptance {
            let administrative_record_request = AdministrativeRecordRequest::BundleStatusReport {
                status_report_kind: StatusReportKind::CustodyAcceptance,
                reason_code: StatusReportReasonCode::NoAdditionalInformation,
                mandatory: false,
            };

            status_report = match generate_administrative_record(management_information_base, state, index, administrative_record_request, now) {
                Ok(status_report) => status_report,
                Err(error) => return Err(error),
            };
        }

        let administrative_record_request = AdministrativeRecordRequest::CustodySignal {
            custody_transfer_succeeded: true,
            reason_code: CustodySignalReasonCode::NoAdditionalInformation,
        };

        let custody_signal = match generate_administrative_record(management_information_base, state, index, administrative_record_request, now) {
            Ok(custody_signal) => custody_signal,
            Err(error) => return Err(error),
        };

        let mut node_scheme_specific_part = [0u8; INTERPLANETARY_NETWORK_SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH];
        let node_scheme_specific_part_length = match encode_node_scheme_specific_part(management_information_base, &mut node_scheme_specific_part) {
            Ok(node_scheme_specific_part_length) => node_scheme_specific_part_length,
            Err(error) => return Err(error),
        };

        let bundle_length = {
            let bundle = match decode_slot(state.stored_bundles, index) {
                Ok(bundle) => bundle,
                Err(error) => return Err(error),
            };

            let (dictionary_buffer, _, bundle_buffer) = match split_working_buffer(state.working_buffer) {
                Ok(buffers) => buffers,
                Err(error) => return Err(error),
            };

            let dictionary_length = bundle.primary_bundle_block.dictionary.buffer.len();

            if dictionary_buffer.len() < dictionary_length {
                return Err(ProcedureError::WorkingBufferTooSmall);
            }

            dictionary_buffer[..dictionary_length].copy_from_slice(bundle.primary_bundle_block.dictionary.buffer);

            let mut dictionary = DictionaryMut::new(dictionary_buffer);

            dictionary.length = dictionary_length;

            let custodian = match dictionary.insert(&node_endpoint_identifier(&node_scheme_specific_part[..node_scheme_specific_part_length])) {
                Ok(custodian) => custodian,
                Err(EndpointIdentifierError::InvalidLength) => return Err(ProcedureError::WorkingBufferTooSmall),
                Err(error) => return Err(ProcedureError::EndpointIdentifierError(error)),
            };

            let mut primary_bundle_block = bundle.primary_bundle_block;

            primary_bundle_block.custodian = custodian;
            primary_bundle_block.dictionary = dictionary.dictionary();

            let mut bundle_writer = BundleWriter::new(bundle_buffer);

            if let Err(error) = bundle_writer.primary_bundle_block(&primary_bundle_block) {
                return Err(error);
            }

            for canonical_bundle_block in bundle.canonical_bundle_blocks.iter() {
                let last_block = canonical_bundle_block.block_processing_control_flags.last_block();

                if let Err(error) = bundle_writer.canonical_bundle_block(&canonical_bundle_block, last_block) {
                    return Err(error);
                }
            }

            bundle_writer.length
        };

        let index = match replace_stored_bundle(state, index, bundle_length) {
            Ok(index) => index,
            Err(error) => return Err(error),
        };

        match state.bundle_state_mut(index) {
            Ok(bundle_state) => bundle_state.custody_transfer_timer = custody_transfer_countdown_interval.map(|interval| now.seconds.saturating_add(interval)),
            Err(error) => return Err(error),
        }

        Ok(CustodyAcceptanceOutcome { index, status_report, custody_signal })
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::custody_acceptance_procedure::custody_acceptance_procedure::CustodyAcceptanceProcedure;
    use crate::function::decode_stored_bundle;
    use crate::function::test::CUSTODY_TRANSFER_REQUESTED;
    use crate::function::test::REPORT_CUSTODY_ACCEPTANCE;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::agent_state;
    use crate::function::test::endpoint_identifier;
    use crate::function::test::time;
    use crate::protocol_data_unit::administrative_record::administrative_record::AdministrativeRecord;

    #[test]
    fn accepts_custody_and_asserts_the_node_as_custodian() {
        agent_state!(state, 3);
        let index = TestBundle::new(SINGLETON | CUSTODY_TRANSFER_REQUESTED | REPORT_CUSTODY_ACCEPTANCE, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        let outcome = CustodyAcceptanceProcedure::new().accept(&TestManagementInformationBase::new(2), &mut state, index, time(5)).unwrap();
        let bundle_state = *state.bundle_state(outcome.index).unwrap();

        assert!(bundle_state.retention_constraints.custody_accepted);
        assert_eq!(bundle_state.custody_transfer_timer, Some(105));

        let bundle = decode_stored_bundle(&state, outcome.index).unwrap();

        assert_eq!(bundle.primary_bundle_block.custodian_endpoint_identifier(), Ok(endpoint_identifier(b"ipn:2.0")));
        assert_eq!(bundle.primary_bundle_block.source_endpoint_identifier(), Ok(endpoint_identifier(b"ipn:1.1")));
        assert_eq!(bundle.bundle_payload_block().unwrap().block_type_specific_data, b"data");

        let custody_signal = decode_stored_bundle(&state, outcome.custody_signal.unwrap()).unwrap();

        assert_eq!(custody_signal.primary_bundle_block.destination_endpoint_identifier(), Ok(endpoint_identifier(b"ipn:1.0")));

        match AdministrativeRecord::decode(custody_signal.bundle_payload_block().unwrap().block_type_specific_data).unwrap() {
            AdministrativeRecord::CustodySignal(custody_signal) => assert!(custody_signal.custody_transfer_succeeded),
            _ => panic!(),
        }

        let status_report = decode_stored_bundle(&state, outcome.status_report.unwrap()).unwrap();

        match AdministrativeRecord::decode(status_report.bundle_payload_block().unwrap().block_type_specific_data).unwrap() {
            AdministrativeRecord::BundleStatusReport(bundle_status_report) => assert_eq!(bundle_status_report.time_of_custody_acceptance, Some(time(5))),
            _ => panic!(),
        }
    }

    #[test]
    fn sets_no_timer_without_a_countdown_interval() {
        agent_state!(state, 2);
        let management_information_base = TestManagementInformationBase {
            custody_transfer_countdown_interval: None,
            ..TestManagementInformationBase::new(2)
        };
        let index = TestBundle::new(SINGLETON | CUSTODY_TRANSFER_REQUESTED, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        let outcome = CustodyAcceptanceProcedure::new().accept(&management_information_base, &mut state, index, time(5)).unwrap();

        assert_eq!(outcome.status_report, None);
        assert_eq!(state.bundle_state(outcome.index).unwrap().custody_transfer_timer, None);
    }

    #[test]
    fn rejects_an_unknown_bundle() {
        agent_state!(state, 1);

        assert_eq!(CustodyAcceptanceProcedure::new().accept(&TestManagementInformationBase::new(2), &mut state, 0, time(5)), Err(ProcedureError::UnknownBundle));
    }
}
