use crate::function::aggregate_custody_signal_state::pending_aggregate_custody_signal::PendingAggregateCustodySignal;
use crate::function::bundle_protocol_agent_state::BundleState;
use crate::function::bundle_protocol_agent_state::StoredBundle;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::management_information_base::ManagementInformationBase;
use crate::protocol_data_unit::administrative_record::AdministrativeRecordError;
use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
use crate::protocol_data_unit::administrative_record::administrative_record::AdministrativeRecord;
use crate::protocol_data_unit::administrative_record::aggregate_custody_signal::AggregateCustodySignal;
use crate::protocol_data_unit::administrative_record::bundle_status_report::BundleStatusReport;
use crate::protocol_data_unit::administrative_record::custody_signal::CustodySignal;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use crate::protocol_data_unit::administrative_record::fills::Fills;
use crate::protocol_data_unit::block_processing_control_flags::block_processing_control_flags::BlockProcessingControlFlags;
use crate::protocol_data_unit::bundle::BundleError;
use crate::protocol_data_unit::bundle::bundle::Bundle;
use crate::protocol_data_unit::bundle::canonical_bundle_blocks::CanonicalBundleBlocks;
use crate::protocol_data_unit::bundle_processing_control_flags::Priority;
use crate::protocol_data_unit::bundle_processing_control_flags::bundle_processing_control_flags::BundleProcessingControlFlags;
use crate::protocol_data_unit::canonical_bundle_block::CanonicalBundleBlockError;
use crate::protocol_data_unit::canonical_bundle_block::canonical_bundle_block::CanonicalBundleBlock;
use crate::protocol_data_unit::custody_transfer_enhancement_block::BLOCK_TYPE_CODE_CUSTODY_TRANSFER_ENHANCEMENT_BLOCK;
use crate::protocol_data_unit::custody_transfer_enhancement_block::custody_transfer_enhancement_block::CustodyTransferEnhancementBlock;
use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
use crate::protocol_data_unit::endpoint_identifier::SCHEME_NAME_IPN;
use crate::protocol_data_unit::endpoint_identifier::dictionary::Dictionary;
use crate::protocol_data_unit::endpoint_identifier::dictionary_mut::DictionaryMut;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_reference::EndpointIdentifierReference;
use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
use crate::protocol_data_unit::extended_class_of_service_block::ExtendedClassOfServiceBlockError;
use crate::protocol_data_unit::extended_class_of_service_block::extended_class_of_service_block::ExtendedClassOfServiceBlock;
use crate::protocol_data_unit::primary_bundle_block::PrimaryBundleBlockError;
use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;
use crate::protocol_data_unit::primary_bundle_block::primary_bundle_block::PrimaryBundleBlock;

pub mod aggregate_custody_signal_generation_procedure;
pub mod aggregate_custody_signal_state;
pub mod application_data_unit_reassembly_procedure;
pub mod bundle_deletion_procedure;
pub mod bundle_dispatching_procedure;
pub mod bundle_expiration_procedure;
pub mod bundle_forwarding_procedure;
pub mod bundle_fragmentation_procedure;
pub mod bundle_protocol_agent_state;
pub mod bundle_reception_procedure;
pub mod bundle_transmission_procedure;
pub mod canceling_a_transmission_procedure;
pub mod compressed_bundle_header_encoding;
pub mod custody_acceptance_procedure;
pub mod custody_release_procedure;
pub mod custody_transfer_enhancement_procedure;
pub mod custody_transfer_failure_procedure;
pub mod custody_transfer_procedure;
pub mod custody_transfer_success_procedure;
pub mod delay_tolerant_payload_conditioning;
pub mod forwarding_contraindicated_procedure;
pub mod forwarding_failed_procedure;
pub mod managed_information;
pub mod local_bundle_delivery_procedure;
pub mod management_information_base;
pub mod polling_procedure;
pub mod reception_of_aggregate_custody_signals_procedure;
pub mod reception_of_custody_signals_procedure;
pub mod registration_procedure;

/// RFC 5050 - 5.4 Bundle Forwarding
pub const NODE_SERVICE_NUMBER: u64 = 0;

/// RFC 6260 - 2.1 Constraints
pub const INTERPLANETARY_NETWORK_SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH: usize = 41;

/// RFC 5050 - 5.4 Bundle Forwarding
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteDecision<Neighbor> {
    Forward { neighbor: Neighbor, maximum_bundle_length: Option<usize>, unidirectional: bool },
    Contraindicated { reason_code: StatusReportReasonCode, declare_failure: bool },
}

/// RFC 5050 - 5.4 Bundle Forwarding
pub trait Routing {
    type Neighbor: Copy + PartialEq + core::fmt::Debug;

    /// RFC 5050 - 5.4 Bundle Forwarding
    fn route(&mut self, bundle: &Bundle<'_>, extended_class_of_service: Option<&ExtendedClassOfServiceBlock>, now: DelayTolerantNetworkingTime) -> RouteDecision<Self::Neighbor>;

    /// CCSDS 734.2-B-1 - C3.3 Bundle Forwarding
    fn additional_neighbor(&mut self, _index: usize) -> Option<Self::Neighbor> {
        None
    }

    /// RFC 5050 - 5.4 Bundle Forwarding
    fn transmitted(&mut self, _neighbor: Self::Neighbor, _bundle: &Bundle<'_>, _extended_class_of_service: Option<&ExtendedClassOfServiceBlock>, _bundle_length: usize) {}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcedureError {
    BundlePoolFull,
    WorkingBufferTooSmall,
    InvalidSourceEndpointIdentifier,
    UnknownBundle,
    UnknownAggregateCustodySignal,
    BundleCannotBeFragmented,
    RegistrationPoolFull,
    AlreadyRegistered,
    NotRegistered,
    RegistrationNotPassive,
    BundleError(BundleError),
    PrimaryBundleBlockError(PrimaryBundleBlockError),
    CanonicalBundleBlockError(CanonicalBundleBlockError),
    EndpointIdentifierError(EndpointIdentifierError),
    AdministrativeRecordError(AdministrativeRecordError),
    ExtendedClassOfServiceBlockError(ExtendedClassOfServiceBlockError),
}

/// RFC 5050 - 6.1 Administrative Records
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusReportKind {
    Reception,
    CustodyAcceptance,
    Forwarding,
    Delivery,
    Deletion,
}

/// RFC 5050 - 6.2 Generation of Administrative Records
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdministrativeRecordRequest {
    BundleStatusReport { status_report_kind: StatusReportKind, reason_code: StatusReportReasonCode, mandatory: bool },
    CustodySignal { custody_transfer_succeeded: bool, reason_code: CustodySignalReasonCode },
}

pub(crate) struct NewBundle<'a> {
    pub bundle_processing_control_flags: BundleProcessingControlFlags,
    pub destination: EndpointIdentifier<'a>,
    pub source: EndpointIdentifier<'a>,
    pub report_to: EndpointIdentifier<'a>,
    pub custodian: EndpointIdentifier<'a>,
    pub creation_timestamp: CreationTimestamp,
    pub lifetime: u64,
    pub extended_class_of_service: Option<(u8, ExtendedClassOfServiceBlock)>,
    pub fragment: Option<(u64, u64)>,
    pub payload: &'a [u8],
}

pub(crate) fn decode_stored_bundle<'a, Neighbor>(state: &'a BundleProtocolAgentState<'_, Neighbor>, index: usize) -> Result<Bundle<'a>, ProcedureError> {
    decode_slot(state.stored_bundles, index)
}

pub(crate) fn decode_slot<'a, Neighbor>(stored_bundles: &'a [StoredBundle<'_, Neighbor>], index: usize) -> Result<Bundle<'a>, ProcedureError> {
    match stored_bundles.get(index) {
        Some(stored_bundle) if stored_bundle.state.is_some() => match Bundle::decode(stored_bundle.bytes()) {
            Ok((bundle, _)) => Ok(bundle),
            Err(error) => Err(ProcedureError::BundleError(error)),
        },
        _ => Err(ProcedureError::UnknownBundle),
    }
}

pub(crate) fn destination_is_member<Mib: ManagementInformationBase>(management_information_base: &Mib, bundle: &Bundle<'_>) -> bool {
    match bundle.primary_bundle_block.destination_endpoint_identifier() {
        Ok(destination) => is_member(management_information_base, &destination),
        Err(_) => false,
    }
}

pub(crate) fn custody_transfer_requested(bundle: &Bundle<'_>) -> bool {
    bundle.primary_bundle_block.bundle_processing_control_flags.custody_transfer_is_requested()
}

pub(crate) fn is_expired(bundle: &Bundle<'_>, now: DelayTolerantNetworkingTime) -> bool {
    let expiration_time = bundle.primary_bundle_block.creation_timestamp.time.saturating_add(bundle.primary_bundle_block.lifetime);

    now.seconds > expiration_time
}

pub(crate) struct BundleWriter<'b> {
    pub buffer: &'b mut [u8],
    pub length: usize,
}

impl<'b> BundleWriter<'b> {
    pub(crate) fn new(buffer: &'b mut [u8]) -> Self {
        Self { buffer, length: 0 }
    }

    pub(crate) fn primary_bundle_block(&mut self, primary_bundle_block: &PrimaryBundleBlock<'_>) -> Result<(), ProcedureError> {
        let primary_bundle_block_start = self.length;

        match primary_bundle_block.encode(&mut self.buffer[primary_bundle_block_start..]) {
            Ok(primary_bundle_block_length) => {
                self.length = primary_bundle_block_start + primary_bundle_block_length;

                Ok(())
            },
            Err(PrimaryBundleBlockError::InvalidLength) => Err(ProcedureError::WorkingBufferTooSmall),
            Err(error) => Err(ProcedureError::PrimaryBundleBlockError(error)),
        }
    }

    pub(crate) fn canonical_bundle_block(&mut self, canonical_bundle_block: &CanonicalBundleBlock<'_>, last_block: bool) -> Result<(), ProcedureError> {
        let mut canonical_bundle_block = *canonical_bundle_block;

        canonical_bundle_block.block_processing_control_flags.set_last_block(last_block);

        let canonical_bundle_block_start = self.length;

        match canonical_bundle_block.encode(&mut self.buffer[canonical_bundle_block_start..]) {
            Ok(canonical_bundle_block_length) => {
                self.length = canonical_bundle_block_start + canonical_bundle_block_length;

                Ok(())
            },
            Err(CanonicalBundleBlockError::InvalidLength) => Err(ProcedureError::WorkingBufferTooSmall),
            Err(error) => Err(ProcedureError::CanonicalBundleBlockError(error)),
        }
    }
}

pub(crate) fn is_member<Mib: ManagementInformationBase>(management_information_base: &Mib, endpoint_identifier: &EndpointIdentifier<'_>) -> bool {
    match InterplanetaryNetworkEndpointIdentifier::from_endpoint_identifier(endpoint_identifier) {
        Ok(interplanetary_network_endpoint_identifier) => interplanetary_network_endpoint_identifier.node_number == management_information_base.node_number(),
        Err(_) => false,
    }
}

pub(crate) fn destination_is_singleton(bundle: &Bundle<'_>) -> bool {
    bundle.primary_bundle_block.bundle_processing_control_flags.destination_endpoint_is_a_singleton()
}

pub(crate) fn encode_node_scheme_specific_part<Mib: ManagementInformationBase>(
    management_information_base: &Mib,
    buffer: &mut [u8; INTERPLANETARY_NETWORK_SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH],
) -> Result<usize, ProcedureError> {
    let node_endpoint_identifier = match InterplanetaryNetworkEndpointIdentifier::new(management_information_base.node_number(), NODE_SERVICE_NUMBER) {
        Ok(node_endpoint_identifier) => node_endpoint_identifier,
        Err(error) => return Err(ProcedureError::EndpointIdentifierError(error)),
    };

    match node_endpoint_identifier.encode_scheme_specific_part(buffer) {
        Ok(scheme_specific_part_length) => Ok(scheme_specific_part_length),
        Err(error) => Err(ProcedureError::EndpointIdentifierError(error)),
    }
}

pub(crate) fn node_endpoint_identifier(scheme_specific_part: &[u8]) -> EndpointIdentifier<'_> {
    EndpointIdentifier {
        scheme_name: SCHEME_NAME_IPN,
        scheme_specific_part,
    }
}

pub(crate) fn same_bundle(bundle: &Bundle<'_>, other: &Bundle<'_>) -> bool {
    let payload_length = bundle.bundle_payload_block().map(|bundle_payload_block| bundle_payload_block.block_type_specific_data.len());
    let other_payload_length = other.bundle_payload_block().map(|bundle_payload_block| bundle_payload_block.block_type_specific_data.len());

    bundle.primary_bundle_block.source_endpoint_identifier().ok() == other.primary_bundle_block.source_endpoint_identifier().ok()
        && bundle.primary_bundle_block.creation_timestamp == other.primary_bundle_block.creation_timestamp
        && bundle.primary_bundle_block.fragment_offset == other.primary_bundle_block.fragment_offset
        && (!bundle.primary_bundle_block.bundle_processing_control_flags.bundle_is_a_fragment() || payload_length == other_payload_length)
}

pub(crate) fn custody_signal_reason_code(reason_code: StatusReportReasonCode) -> CustodySignalReasonCode {
    match CustodySignalReasonCode::try_from(u8::from(reason_code)) {
        Ok(custody_signal_reason_code) => custody_signal_reason_code,
        Err(_) => CustodySignalReasonCode::NoAdditionalInformation,
    }
}

pub(crate) fn release_custody<Neighbor>(bundle_state: &mut BundleState<Neighbor>) {
    bundle_state.retention_constraints.custody_accepted = false;
    bundle_state.custody_transfer_timer = None;
}

pub(crate) type WorkingBuffers<'a> = (&'a mut [u8], &'a mut [u8], &'a mut [u8]);

pub(crate) fn split_working_buffer(working_buffer: &mut [u8]) -> Result<WorkingBuffers<'_>, ProcedureError> {
    let dictionary_length = working_buffer.len() / 4;
    let record_length = working_buffer.len() / 4;

    match working_buffer.split_at_mut_checked(dictionary_length) {
        Some((dictionary_buffer, remainder)) => match remainder.split_at_mut_checked(record_length) {
            Some((record_buffer, bundle_buffer)) => Ok((dictionary_buffer, record_buffer, bundle_buffer)),
            None => Err(ProcedureError::WorkingBufferTooSmall),
        },
        None => Err(ProcedureError::WorkingBufferTooSmall),
    }
}

pub(crate) fn encode_new_bundle(new_bundle: &NewBundle<'_>, dictionary_buffer: &mut [u8], buffer: &mut [u8]) -> Result<usize, ProcedureError> {
    let mut dictionary = DictionaryMut::new(dictionary_buffer);
    let mut references = [EndpointIdentifierReference::new(0, 0); 4];

    for (reference, endpoint_identifier) in references.iter_mut().zip([&new_bundle.destination, &new_bundle.source, &new_bundle.report_to, &new_bundle.custodian]) {
        *reference = match dictionary.insert(endpoint_identifier) {
            Ok(inserted) => inserted,
            Err(EndpointIdentifierError::InvalidLength) => return Err(ProcedureError::WorkingBufferTooSmall),
            Err(error) => return Err(ProcedureError::EndpointIdentifierError(error)),
        };
    }

    let primary_bundle_block = PrimaryBundleBlock::new(
        new_bundle.bundle_processing_control_flags,
        references[0],
        references[1],
        references[2],
        references[3],
        new_bundle.creation_timestamp,
        new_bundle.lifetime,
        Dictionary::new(dictionary.buffer()),
        new_bundle.fragment.map(|(fragment_offset, _)| fragment_offset),
        new_bundle.fragment.map(|(_, total_application_data_unit_length)| total_application_data_unit_length),
    );

    let mut extended_class_of_service_buffer = [0u8; 12];
    let mut blocks = [CanonicalBundleBlock::bundle_payload_block(BlockProcessingControlFlags::default(), &[]); 2];
    let mut blocks_start = 1;

    if let Some((block_type_code, extended_class_of_service)) = &new_bundle.extended_class_of_service {
        let extended_class_of_service_length = match extended_class_of_service.encode(&mut extended_class_of_service_buffer) {
            Ok(extended_class_of_service_length) => extended_class_of_service_length,
            Err(error) => return Err(ProcedureError::ExtendedClassOfServiceBlockError(error)),
        };

        let mut block_processing_control_flags = BlockProcessingControlFlags::default();

        block_processing_control_flags.set_block_must_be_replicated_in_every_fragment(true);
        blocks[0] = CanonicalBundleBlock::new(*block_type_code, block_processing_control_flags, None, &extended_class_of_service_buffer[..extended_class_of_service_length]);
        blocks_start = 0;
    }

    let mut payload_flags = BlockProcessingControlFlags::default();

    payload_flags.set_last_block(true);
    blocks[1] = CanonicalBundleBlock::bundle_payload_block(payload_flags, new_bundle.payload);

    let bundle = Bundle::new(primary_bundle_block, CanonicalBundleBlocks::Decoded(&blocks[blocks_start..]));

    if let Err(error) = bundle.validate() {
        return Err(ProcedureError::BundleError(error));
    }

    match bundle.encode(buffer) {
        Ok(bundle_length) => Ok(bundle_length),
        Err(BundleError::InvalidLength) => Err(ProcedureError::WorkingBufferTooSmall),
        Err(error) => Err(ProcedureError::BundleError(error)),
    }
}

pub(crate) fn store_bundle<Neighbor: Copy>(state: &mut BundleProtocolAgentState<'_, Neighbor>, bundle_length: usize, bundle_state: BundleState<Neighbor>) -> Result<usize, ProcedureError> {
    let index = match state.free_stored_bundle_index(bundle_length) {
        Ok(index) => index,
        Err(error) => return Err(error),
    };

    let (_, _, bundle_buffer) = match split_working_buffer(state.working_buffer) {
        Ok(buffers) => buffers,
        Err(error) => return Err(error),
    };

    let stored_bundle = &mut state.stored_bundles[index];

    stored_bundle.buffer[..bundle_length].copy_from_slice(&bundle_buffer[..bundle_length]);
    stored_bundle.length = bundle_length;
    stored_bundle.state = Some(bundle_state);

    Ok(index)
}

/// RFC 5050 - 6.2 Generation of Administrative Records
pub(crate) fn generate_administrative_record<Mib: ManagementInformationBase, Neighbor: Copy>(
    management_information_base: &Mib,
    state: &mut BundleProtocolAgentState<'_, Neighbor>,
    subject_index: usize,
    administrative_record_request: AdministrativeRecordRequest,
    now: DelayTolerantNetworkingTime,
) -> Result<Option<usize>, ProcedureError> {
    if let AdministrativeRecordRequest::BundleStatusReport { mandatory: false, .. } = administrative_record_request
        && !management_information_base.generates_status_reports()
    {
        return Ok(None);
    }

    if let AdministrativeRecordRequest::CustodySignal { custody_transfer_succeeded, reason_code } = administrative_record_request
        && management_information_base.aggregate_custody_signals_enabled()
    {
        match aggregate_custody_signal(management_information_base, state, subject_index, custody_transfer_succeeded, reason_code, now) {
            Ok(Aggregation::Aggregated(emitted)) => return Ok(emitted),
            Ok(Aggregation::NotAggregated) => {},
            Err(error) => return Err(error),
        }
    }

    let creation_timestamp = state.next_creation_timestamp(now);
    let reception_number = state.next_reception_number();
    let mut node_scheme_specific_part = [0u8; INTERPLANETARY_NETWORK_SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH];

    let node_scheme_specific_part_length = match encode_node_scheme_specific_part(management_information_base, &mut node_scheme_specific_part) {
        Ok(node_scheme_specific_part_length) => node_scheme_specific_part_length,
        Err(error) => return Err(error),
    };

    let bundle_length = {
        let subject = match state.stored_bundles.get(subject_index) {
            Some(stored_bundle) if stored_bundle.state.is_some() => match Bundle::decode(stored_bundle.bytes()) {
                Ok((bundle, _)) => bundle,
                Err(error) => return Err(ProcedureError::BundleError(error)),
            },
            _ => return Err(ProcedureError::UnknownBundle),
        };

        let primary_bundle_block = subject.primary_bundle_block;

        let destination = match administrative_record_request {
            AdministrativeRecordRequest::BundleStatusReport { .. } => primary_bundle_block.report_to_endpoint_identifier(),
            AdministrativeRecordRequest::CustodySignal { .. } => primary_bundle_block.custodian_endpoint_identifier(),
        };

        let destination = match destination {
            Ok(destination) => destination,
            Err(error) => return Err(ProcedureError::PrimaryBundleBlockError(error)),
        };

        if destination.is_null() {
            return Ok(None);
        }

        let source_endpoint_identifier = match primary_bundle_block.source_endpoint_identifier() {
            Ok(source_endpoint_identifier) => source_endpoint_identifier,
            Err(error) => return Err(ProcedureError::PrimaryBundleBlockError(error)),
        };

        let (fragment_offset, fragment_length) = match primary_bundle_block.fragment_offset {
            Some(fragment_offset) => (Some(fragment_offset), subject.bundle_payload_block().map(|bundle_payload_block| bundle_payload_block.block_type_specific_data.len() as u64)),
            None => (None, None),
        };

        let administrative_record = match administrative_record_request {
            AdministrativeRecordRequest::BundleStatusReport { status_report_kind, reason_code, .. } => {
                let mut bundle_status_report = BundleStatusReport::new(reason_code, primary_bundle_block.creation_timestamp, source_endpoint_identifier);

                bundle_status_report.fragment_offset = fragment_offset;
                bundle_status_report.fragment_length = fragment_length;

                match status_report_kind {
                    StatusReportKind::Reception => bundle_status_report.time_of_receipt = Some(now),
                    StatusReportKind::CustodyAcceptance => bundle_status_report.time_of_custody_acceptance = Some(now),
                    StatusReportKind::Forwarding => bundle_status_report.time_of_forwarding = Some(now),
                    StatusReportKind::Delivery => bundle_status_report.time_of_delivery = Some(now),
                    StatusReportKind::Deletion => bundle_status_report.time_of_deletion = Some(now),
                }

                AdministrativeRecord::BundleStatusReport(bundle_status_report)
            },
            AdministrativeRecordRequest::CustodySignal { custody_transfer_succeeded, reason_code } => {
                let mut custody_signal = CustodySignal::new(custody_transfer_succeeded, reason_code, now, primary_bundle_block.creation_timestamp, source_endpoint_identifier);

                custody_signal.fragment_offset = fragment_offset;
                custody_signal.fragment_length = fragment_length;

                AdministrativeRecord::CustodySignal(custody_signal)
            },
        };

        let (dictionary_buffer, record_buffer, bundle_buffer) = match split_working_buffer(state.working_buffer) {
            Ok(buffers) => buffers,
            Err(error) => return Err(error),
        };

        let record_length = match administrative_record.encode(record_buffer) {
            Ok(record_length) => record_length,
            Err(AdministrativeRecordError::InvalidLength) => return Err(ProcedureError::WorkingBufferTooSmall),
            Err(error) => return Err(ProcedureError::AdministrativeRecordError(error)),
        };

        let mut bundle_processing_control_flags = BundleProcessingControlFlags::default();

        let priority = match primary_bundle_block.bundle_processing_control_flags.priority() {
            Priority::Reserved(_) => Priority::Normal,
            priority => priority,
        };

        bundle_processing_control_flags.set_application_data_unit_is_an_administrative_record(true);
        bundle_processing_control_flags.set_destination_endpoint_is_a_singleton(matches!(administrative_record_request, AdministrativeRecordRequest::CustodySignal { .. }));

        if let Err(error) = bundle_processing_control_flags.set_priority(priority) {
            return Err(ProcedureError::PrimaryBundleBlockError(PrimaryBundleBlockError::BundleProcessingControlFlagsError(error)));
        }

        let new_bundle = NewBundle {
            bundle_processing_control_flags,
            destination,
            source: node_endpoint_identifier(&node_scheme_specific_part[..node_scheme_specific_part_length]),
            report_to: EndpointIdentifier::null(),
            custodian: EndpointIdentifier::null(),
            creation_timestamp,
            lifetime: primary_bundle_block.lifetime,
            extended_class_of_service: None,
            fragment: None,
            payload: &record_buffer[..record_length],
        };

        match encode_new_bundle(&new_bundle, dictionary_buffer, bundle_buffer) {
            Ok(bundle_length) => bundle_length,
            Err(error) => return Err(error),
        }
    };

    let mut bundle_state = BundleState::new(None, reception_number);

    bundle_state.retention_constraints.dispatch_pending = true;

    match store_bundle(state, bundle_length, bundle_state) {
        Ok(index) => Ok(Some(index)),
        Err(error) => Err(error),
    }
}

pub(crate) fn valid_custody_transfer_enhancement_block(bundle: &Bundle<'_>) -> Option<u64> {
    let custodian = match bundle.primary_bundle_block.custodian_endpoint_identifier() {
        Ok(custodian) => custodian,
        Err(_) => return None,
    };

    let canonical_bundle_block = match bundle.canonical_bundle_blocks.iter().find(|canonical_bundle_block| canonical_bundle_block.block_type_code == BLOCK_TYPE_CODE_CUSTODY_TRANSFER_ENHANCEMENT_BLOCK) {
        Some(canonical_bundle_block) => canonical_bundle_block,
        None => return None,
    };

    match CustodyTransferEnhancementBlock::decode(canonical_bundle_block.block_type_specific_data) {
        Ok(custody_transfer_enhancement_block) if custody_transfer_enhancement_block.creator_custodian_endpoint_identifier == custodian => Some(custody_transfer_enhancement_block.custody_identifier),
        _ => None,
    }
}

pub(crate) fn encode_aggregate_custody_signal_bundle<Mib: ManagementInformationBase>(
    management_information_base: &Mib,
    pending_aggregate_custody_signal: &PendingAggregateCustodySignal<'_>,
    working_buffer: &mut [u8],
    creation_timestamp: CreationTimestamp,
) -> Result<usize, ProcedureError> {
    let status = match pending_aggregate_custody_signal.status {
        Some(status) => status,
        None => return Err(ProcedureError::UnknownAggregateCustodySignal),
    };

    let custodian = match pending_aggregate_custody_signal.custodian() {
        Ok(custodian) => custodian,
        Err(error) => return Err(ProcedureError::EndpointIdentifierError(error)),
    };

    let mut node_scheme_specific_part = [0u8; INTERPLANETARY_NETWORK_SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH];

    let node_scheme_specific_part_length = match encode_node_scheme_specific_part(management_information_base, &mut node_scheme_specific_part) {
        Ok(node_scheme_specific_part_length) => node_scheme_specific_part_length,
        Err(error) => return Err(error),
    };

    let (dictionary_buffer, record_buffer, bundle_buffer) = match split_working_buffer(working_buffer) {
        Ok(buffers) => buffers,
        Err(error) => return Err(error),
    };

    let aggregate_custody_signal = AggregateCustodySignal::new(status.custody_transfer_succeeded, status.reason_code, Fills::CustodyIdentifiers(pending_aggregate_custody_signal.custody_identifiers()));

    let record_length = match AdministrativeRecord::AggregateCustodySignal(aggregate_custody_signal).encode(record_buffer) {
        Ok(record_length) => record_length,
        Err(AdministrativeRecordError::InvalidLength) => return Err(ProcedureError::WorkingBufferTooSmall),
        Err(error) => return Err(ProcedureError::AdministrativeRecordError(error)),
    };

    let mut bundle_processing_control_flags = BundleProcessingControlFlags::default();

    bundle_processing_control_flags.set_application_data_unit_is_an_administrative_record(true);
    bundle_processing_control_flags.set_destination_endpoint_is_a_singleton(true);

    if let Err(error) = bundle_processing_control_flags.set_priority(Priority::Normal) {
        return Err(ProcedureError::PrimaryBundleBlockError(PrimaryBundleBlockError::BundleProcessingControlFlagsError(error)));
    }

    let new_bundle = NewBundle {
        bundle_processing_control_flags,
        destination: custodian,
        source: node_endpoint_identifier(&node_scheme_specific_part[..node_scheme_specific_part_length]),
        report_to: EndpointIdentifier::null(),
        custodian: EndpointIdentifier::null(),
        creation_timestamp,
        lifetime: management_information_base.aggregate_custody_signal_lifetime(),
        extended_class_of_service: None,
        fragment: None,
        payload: &record_buffer[..record_length],
    };

    encode_new_bundle(&new_bundle, dictionary_buffer, bundle_buffer)
}

pub(crate) fn emit_aggregate_custody_signal<Mib: ManagementInformationBase, Neighbor: Copy>(
    management_information_base: &Mib,
    state: &mut BundleProtocolAgentState<'_, Neighbor>,
    pending_index: usize,
    now: DelayTolerantNetworkingTime,
) -> Result<usize, ProcedureError> {
    let creation_timestamp = state.next_creation_timestamp(now);
    let reception_number = state.next_reception_number();

    let pending_aggregate_custody_signal = match state.pending_aggregate_custody_signals.get(pending_index) {
        Some(pending_aggregate_custody_signal) => pending_aggregate_custody_signal,
        None => return Err(ProcedureError::UnknownAggregateCustodySignal),
    };

    let bundle_length = match encode_aggregate_custody_signal_bundle(management_information_base, pending_aggregate_custody_signal, state.working_buffer, creation_timestamp) {
        Ok(bundle_length) => bundle_length,
        Err(error) => return Err(error),
    };

    let mut bundle_state = BundleState::new(None, reception_number);

    bundle_state.retention_constraints.dispatch_pending = true;

    let index = match store_bundle(state, bundle_length, bundle_state) {
        Ok(index) => index,
        Err(error) => return Err(error),
    };

    state.pending_aggregate_custody_signals[pending_index].custody_identifier_count = 0;

    Ok(index)
}

pub(crate) enum Aggregation {
    Aggregated(Option<usize>),
    NotAggregated,
}

pub(crate) fn aggregate_custody_signal<Mib: ManagementInformationBase, Neighbor: Copy>(
    management_information_base: &Mib,
    state: &mut BundleProtocolAgentState<'_, Neighbor>,
    subject_index: usize,
    custody_transfer_succeeded: bool,
    reason_code: CustodySignalReasonCode,
    now: DelayTolerantNetworkingTime,
) -> Result<Aggregation, ProcedureError> {
    let (pending_index, custody_identifier) = {
        let subject = match decode_slot(state.stored_bundles, subject_index) {
            Ok(subject) => subject,
            Err(error) => return Err(error),
        };

        let custody_identifier = match valid_custody_transfer_enhancement_block(&subject) {
            Some(custody_identifier) => custody_identifier,
            None => return Ok(Aggregation::NotAggregated),
        };

        let custodian = match subject.primary_bundle_block.custodian_endpoint_identifier() {
            Ok(custodian) => custodian,
            Err(error) => return Err(ProcedureError::PrimaryBundleBlockError(error)),
        };

        let pending_aggregate_custody_signals = &mut *state.pending_aggregate_custody_signals;

        let pending_index = match pending_aggregate_custody_signals.iter().position(|pending| pending.matches(&custodian, custody_transfer_succeeded, reason_code)) {
            Some(pending_index) => pending_index,
            None => match pending_aggregate_custody_signals.iter().position(|pending| pending.status.is_none()) {
                Some(pending_index) => {
                    if pending_aggregate_custody_signals[pending_index].open(&custodian, custody_transfer_succeeded, reason_code).is_err() {
                        return Ok(Aggregation::NotAggregated);
                    }

                    pending_index
                },
                None => return Ok(Aggregation::NotAggregated),
            },
        };

        (pending_index, custody_identifier)
    };

    let mut emitted = None;

    if state.pending_aggregate_custody_signals[pending_index].is_full() {
        emitted = match emit_aggregate_custody_signal(management_information_base, state, pending_index, now) {
            Ok(index) => Some(index),
            Err(error) => return Err(error),
        };
    }

    let pending_aggregate_custody_signal = &mut state.pending_aggregate_custody_signals[pending_index];

    if pending_aggregate_custody_signal.custody_identifier_count == 0
        && let Some(status) = &mut pending_aggregate_custody_signal.status
    {
        status.aggregate_custody_signal_generation_deadline = now.seconds.saturating_add(management_information_base.aggregate_custody_signal_maximum_aggregation_time());
    }

    pending_aggregate_custody_signal.insert(custody_identifier);

    let creation_timestamp = state.peek_creation_timestamp(now);

    let bundle_length = match encode_aggregate_custody_signal_bundle(management_information_base, &state.pending_aggregate_custody_signals[pending_index], state.working_buffer, creation_timestamp) {
        Ok(bundle_length) => bundle_length,
        Err(ProcedureError::WorkingBufferTooSmall) => usize::MAX,
        Err(error) => return Err(error),
    };

    if bundle_length > management_information_base.aggregate_custody_signal_maximum_bundle_length() && state.pending_aggregate_custody_signals[pending_index].custody_identifier_count > 1 {
        state.pending_aggregate_custody_signals[pending_index].remove(custody_identifier);

        emitted = match emit_aggregate_custody_signal(management_information_base, state, pending_index, now) {
            Ok(index) => Some(index),
            Err(error) => return Err(error),
        };

        let pending_aggregate_custody_signal = &mut state.pending_aggregate_custody_signals[pending_index];

        if let Some(status) = &mut pending_aggregate_custody_signal.status {
            status.aggregate_custody_signal_generation_deadline = now.seconds.saturating_add(management_information_base.aggregate_custody_signal_maximum_aggregation_time());
        }

        pending_aggregate_custody_signal.insert(custody_identifier);
    }

    Ok(Aggregation::Aggregated(emitted))
}

pub(crate) fn copy_stored_bundle<Neighbor: Copy>(state: &mut BundleProtocolAgentState<'_, Neighbor>, index: usize, bundle_state: BundleState<Neighbor>) -> Result<usize, ProcedureError> {
    let bundle_length = state.stored_bundles[index].length;

    let (_, _, bundle_buffer) = match split_working_buffer(state.working_buffer) {
        Ok(buffers) => buffers,
        Err(error) => return Err(error),
    };

    match bundle_buffer.get_mut(..bundle_length) {
        Some(bundle_buffer) => bundle_buffer.copy_from_slice(&state.stored_bundles[index].buffer[..bundle_length]),
        None => return Err(ProcedureError::WorkingBufferTooSmall),
    }

    store_bundle(state, bundle_length, bundle_state)
}

pub(crate) fn replace_stored_bundle<Neighbor: Copy>(state: &mut BundleProtocolAgentState<'_, Neighbor>, index: usize, bundle_length: usize) -> Result<usize, ProcedureError> {
    let bundle_state = match state.bundle_state(index) {
        Ok(bundle_state) => *bundle_state,
        Err(error) => return Err(error),
    };

    state.stored_bundles[index].state = None;

    match store_bundle(state, bundle_length, bundle_state) {
        Ok(index) => Ok(index),
        Err(error) => {
            state.stored_bundles[index].state = Some(bundle_state);

            Err(error)
        },
    }
}

#[cfg(test)]
pub(crate) mod test {
    use crate::function::AdministrativeRecordRequest;
    use crate::function::NewBundle;
    use crate::function::ProcedureError;
    use crate::function::RouteDecision;
    use crate::function::Routing;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
    use crate::function::custody_transfer_enhancement_procedure::custody_transfer_enhancement_procedure::CustodyTransferEnhancementProcedure;
    use crate::function::decode_stored_bundle;
    use crate::function::encode_aggregate_custody_signal_bundle;
    use crate::function::encode_new_bundle;
    use crate::function::generate_administrative_record;
    use crate::function::management_information_base::ManagementInformationBase;
    use crate::function::split_working_buffer;
    use crate::function::store_bundle;
    use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
    use crate::protocol_data_unit::administrative_record::administrative_record::AdministrativeRecord;
    use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
    use crate::protocol_data_unit::administrative_record::fills::Fills;
    use crate::protocol_data_unit::bundle::bundle::Bundle;
    use crate::protocol_data_unit::bundle_processing_control_flags::bundle_processing_control_flags::BundleProcessingControlFlags;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
    use crate::protocol_data_unit::extended_class_of_service_block::extended_class_of_service_block::ExtendedClassOfServiceBlock;
    use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;

    pub(crate) const EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE: u8 = 19;
    pub(crate) const BUNDLE_IS_A_FRAGMENT: u64 = 1 << 0;
    pub(crate) const MUST_NOT_BE_FRAGMENTED: u64 = 1 << 2;
    pub(crate) const CUSTODY_TRANSFER_REQUESTED: u64 = 1 << 3;
    pub(crate) const SINGLETON: u64 = 1 << 4;
    pub(crate) const REPORT_RECEPTION: u64 = 1 << 14;
    pub(crate) const REPORT_CUSTODY_ACCEPTANCE: u64 = 1 << 15;
    pub(crate) const REPORT_FORWARDING: u64 = 1 << 16;
    pub(crate) const REPORT_DELIVERY: u64 = 1 << 17;
    pub(crate) const REPORT_DELETION: u64 = 1 << 18;

    #[derive(Debug, Clone, Copy)]
    pub(crate) struct TestManagementInformationBase {
        pub node_number: u64,
        pub generates_status_reports: bool,
        pub accepts_custody: bool,
        pub custody_transfer_countdown_interval: Option<u64>,
        pub fragments_bundles: bool,
        pub aggregate_custody_signals_enabled: bool,
        pub aggregate_custody_signal_maximum_bundle_length: usize,
    }

    impl TestManagementInformationBase {
        pub(crate) fn new(node_number: u64) -> Self {
            Self {
                node_number,
                generates_status_reports: true,
                accepts_custody: true,
                custody_transfer_countdown_interval: Some(100),
                fragments_bundles: true,
                aggregate_custody_signals_enabled: false,
                aggregate_custody_signal_maximum_bundle_length: 256,
            }
        }
    }

    impl ManagementInformationBase for TestManagementInformationBase {
        fn node_number(&self) -> u64 {
            self.node_number
        }

        fn extended_class_of_service_block_type_code(&self) -> u8 {
            EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE
        }

        fn generates_status_reports(&self) -> bool {
            self.generates_status_reports
        }

        fn accepts_custody(&self, _bundle: &Bundle<'_>) -> bool {
            self.accepts_custody
        }

        fn custody_transfer_countdown_interval(&self, _bundle: &Bundle<'_>) -> Option<u64> {
            self.custody_transfer_countdown_interval
        }

        fn fragments_bundles(&self) -> bool {
            self.fragments_bundles
        }

        fn aggregate_custody_signals_enabled(&self) -> bool {
            self.aggregate_custody_signals_enabled
        }

        fn aggregate_custody_signal_maximum_bundle_length(&self) -> usize {
            self.aggregate_custody_signal_maximum_bundle_length
        }

        fn aggregate_custody_signal_maximum_aggregation_time(&self) -> u64 {
            50
        }

        fn aggregate_custody_signal_lifetime(&self) -> u64 {
            1000
        }
    }

    pub(crate) fn time(seconds: u64) -> DelayTolerantNetworkingTime {
        DelayTolerantNetworkingTime::new(seconds, 0).unwrap()
    }

    pub(crate) fn endpoint_identifier(text: &'static [u8]) -> EndpointIdentifier<'static> {
        EndpointIdentifier::decode(text).unwrap()
    }

    pub(crate) struct TestBundle {
        pub flags: u64,
        pub destination: &'static [u8],
        pub source: &'static [u8],
        pub report_to: &'static [u8],
        pub custodian: &'static [u8],
        pub creation_timestamp: CreationTimestamp,
        pub lifetime: u64,
        pub fragment: Option<(u64, u64)>,
        pub payload: &'static [u8],
    }

    impl TestBundle {
        pub(crate) fn new(flags: u64, payload: &'static [u8]) -> Self {
            Self {
                flags,
                destination: b"ipn:3.1",
                source: b"ipn:1.1",
                report_to: b"ipn:1.2",
                custodian: b"ipn:1.0",
                creation_timestamp: CreationTimestamp::new(100, 0),
                lifetime: 1000,
                fragment: None,
                payload,
            }
        }

        pub(crate) fn encode(&self, buffer: &mut [u8]) -> usize {
            let mut dictionary_buffer = [0u8; 128];
            let new_bundle = NewBundle {
                bundle_processing_control_flags: BundleProcessingControlFlags::new(self.flags),
                destination: endpoint_identifier(self.destination),
                source: endpoint_identifier(self.source),
                report_to: endpoint_identifier(self.report_to),
                custodian: endpoint_identifier(self.custodian),
                creation_timestamp: self.creation_timestamp,
                lifetime: self.lifetime,
                extended_class_of_service: None,
                fragment: self.fragment,
                payload: self.payload,
            };

            encode_new_bundle(&new_bundle, &mut dictionary_buffer, buffer).unwrap()
        }

        pub(crate) fn store<Neighbor: Copy>(&self, state: &mut BundleProtocolAgentState<'_, Neighbor>, bundle_state: BundleState<Neighbor>) -> Result<usize, ProcedureError> {
            let length = {
                let (_, _, bundle_buffer) = split_working_buffer(state.working_buffer).unwrap();

                self.encode(bundle_buffer)
            };

            store_bundle(state, length, bundle_state)
        }
    }

    #[derive(Debug, Clone, Copy)]
    pub(crate) struct TestRouting {
        pub decision: RouteDecision<u8>,
    }

    impl Routing for TestRouting {
        type Neighbor = u8;

        fn route(&mut self, _bundle: &Bundle<'_>, _extended_class_of_service: Option<&ExtendedClassOfServiceBlock>, _now: DelayTolerantNetworkingTime) -> RouteDecision<u8> {
            self.decision
        }
    }

    pub(crate) fn forward_to(neighbor: u8) -> TestRouting {
        TestRouting {
            decision: RouteDecision::Forward {
                neighbor,
                maximum_bundle_length: None,
                unidirectional: false,
            },
        }
    }

    pub(crate) fn stored_bundle_count<Neighbor: Copy>(state: &BundleProtocolAgentState<'_, Neighbor>) -> usize {
        state.stored_bundles.iter().filter(|stored_bundle| stored_bundle.state.is_some()).count()
    }

    macro_rules! agent_state {
        ($state:ident, $slots:expr) => {
            let mut slot_buffers = [[0u8; 512]; $slots];
            let mut stored_bundles: [crate::function::bundle_protocol_agent_state::StoredBundle<u8>; $slots] =
                core::array::from_fn(|_| crate::function::bundle_protocol_agent_state::StoredBundle::new(&mut []));

            for (stored_bundle, slot_buffer) in stored_bundles.iter_mut().zip(slot_buffers.iter_mut()) {
                stored_bundle.buffer = slot_buffer;
            }

            let mut registrations = [None; 4];
            let mut working_buffer = [0u8; 4096];
            let mut custodian_buffers = [[0u8; 64]; 2];
            let mut custody_identifier_buffers = [[0u64; 16]; 2];
            let [custodian_buffer_1, custodian_buffer_2] = &mut custodian_buffers;
            let [custody_identifier_buffer_1, custody_identifier_buffer_2] = &mut custody_identifier_buffers;
            let mut pending_aggregate_custody_signals = [
                crate::function::aggregate_custody_signal_state::pending_aggregate_custody_signal::PendingAggregateCustodySignal::new(custodian_buffer_1, custody_identifier_buffer_1),
                crate::function::aggregate_custody_signal_state::pending_aggregate_custody_signal::PendingAggregateCustodySignal::new(custodian_buffer_2, custody_identifier_buffer_2),
            ];
            #[allow(unused_mut)]
            let mut $state = crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState::new(
                &mut stored_bundles,
                &mut registrations,
                &mut working_buffer,
                &mut pending_aggregate_custody_signals,
                crate::function::test::time(0),
            );
        };
    }

    pub(crate) use agent_state;

    fn enabled() -> TestManagementInformationBase {
        TestManagementInformationBase {
            aggregate_custody_signals_enabled: true,
            ..TestManagementInformationBase::new(2)
        }
    }

    fn enhanced_subject<Neighbor: Copy>(state: &mut BundleProtocolAgentState<'_, Neighbor>, custody_identifier: u64, payload: &'static [u8]) -> usize {
        let mut test_bundle = TestBundle::new(SINGLETON | CUSTODY_TRANSFER_REQUESTED, payload);

        test_bundle.custodian = b"ipn:1.0";

        let index = test_bundle.store(state, BundleState::new(None, 0)).unwrap();

        state.next_custody_identifier = custody_identifier;

        let management_information_base = TestManagementInformationBase::new(1);

        CustodyTransferEnhancementProcedure::new().enhance(&management_information_base, state, index).unwrap()
    }

    fn custody_signal_request(custody_transfer_succeeded: bool) -> AdministrativeRecordRequest {
        AdministrativeRecordRequest::CustodySignal {
            custody_transfer_succeeded,
            reason_code: CustodySignalReasonCode::NoAdditionalInformation,
        }
    }

    #[test]
    fn aggregates_a_custody_signal_for_a_bundle_with_a_valid_custody_transfer_enhancement_block() {
        agent_state!(state, 4);
        let subject = enhanced_subject(&mut state, 5, b"data");

        assert_eq!(generate_administrative_record(&enabled(), &mut state, subject, custody_signal_request(true), time(10)), Ok(None));
        assert_eq!(stored_bundle_count(&state), 1);

        let pending = &state.pending_aggregate_custody_signals[0];

        assert_eq!(pending.custody_identifiers(), &[5]);
        assert_eq!(pending.custodian(), Ok(endpoint_identifier(b"ipn:1.0")));
        assert_eq!(pending.status.unwrap().aggregate_custody_signal_generation_deadline, 60);
    }

    #[test]
    fn signals_custody_individually_without_a_valid_custody_transfer_enhancement_block() {
        agent_state!(state, 4);
        let subject = TestBundle::new(SINGLETON | CUSTODY_TRANSFER_REQUESTED, b"data").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert!(generate_administrative_record(&enabled(), &mut state, subject, custody_signal_request(true), time(10)).unwrap().is_some());
        assert!(state.pending_aggregate_custody_signals[0].status.is_none());
    }

    #[test]
    fn signals_custody_individually_when_no_pending_aggregate_custody_signal_is_free() {
        agent_state!(state, 4);
        let subject = enhanced_subject(&mut state, 5, b"data");

        state.pending_aggregate_custody_signals[0].open(&endpoint_identifier(b"ipn:7.0"), true, CustodySignalReasonCode::NoAdditionalInformation).unwrap();
        state.pending_aggregate_custody_signals[1].open(&endpoint_identifier(b"ipn:8.0"), true, CustodySignalReasonCode::NoAdditionalInformation).unwrap();

        assert!(generate_administrative_record(&enabled(), &mut state, subject, custody_signal_request(true), time(10)).unwrap().is_some());
    }

    #[test]
    fn emits_an_aggregate_custody_signal_that_would_exceed_the_maximum_bundle_length() {
        agent_state!(state, 4);
        let first = enhanced_subject(&mut state, 5, b"one");
        let second = enhanced_subject(&mut state, 9, b"two");
        let mut management_information_base = enabled();

        assert_eq!(generate_administrative_record(&management_information_base, &mut state, first, custody_signal_request(false), time(10)), Ok(None));

        management_information_base.aggregate_custody_signal_maximum_bundle_length = {
            let creation_timestamp = state.peek_creation_timestamp(time(10));

            encode_aggregate_custody_signal_bundle(&management_information_base, &state.pending_aggregate_custody_signals[0], state.working_buffer, creation_timestamp).unwrap()
        };

        let emitted = generate_administrative_record(&management_information_base, &mut state, second, custody_signal_request(false), time(20)).unwrap().unwrap();
        let bundle = decode_stored_bundle(&state, emitted).unwrap();

        match AdministrativeRecord::decode(bundle.bundle_payload_block().unwrap().block_type_specific_data).unwrap() {
            AdministrativeRecord::AggregateCustodySignal(aggregate_custody_signal) => {
                assert!(!aggregate_custody_signal.custody_transfer_succeeded);
                assert_eq!(aggregate_custody_signal.fills, Fills::CustodyIdentifiers(&[5]));
            },
            _ => panic!(),
        }

        assert_eq!(state.pending_aggregate_custody_signals[0].custody_identifiers(), &[9]);
        assert_eq!(state.pending_aggregate_custody_signals[0].status.unwrap().aggregate_custody_signal_generation_deadline, 70);
    }
}
