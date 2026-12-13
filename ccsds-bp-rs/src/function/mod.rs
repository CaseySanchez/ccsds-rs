use crate::function::bundle_protocol_agent_state::BundleState;
use crate::function::bundle_protocol_agent_state::StoredBundle;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::management_information_base::ManagementInformationBase;
use crate::protocol_data_unit::administrative_record::AdministrativeRecordError;
use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
use crate::protocol_data_unit::administrative_record::StatusReportReasonCode;
use crate::protocol_data_unit::administrative_record::administrative_record::AdministrativeRecord;
use crate::protocol_data_unit::administrative_record::bundle_status_report::BundleStatusReport;
use crate::protocol_data_unit::administrative_record::custody_signal::CustodySignal;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use crate::protocol_data_unit::block_processing_control_flags::block_processing_control_flags::BlockProcessingControlFlags;
use crate::protocol_data_unit::bundle::BundleError;
use crate::protocol_data_unit::bundle::bundle::Bundle;
use crate::protocol_data_unit::bundle::canonical_bundle_blocks::CanonicalBundleBlocks;
use crate::protocol_data_unit::bundle_processing_control_flags::Priority;
use crate::protocol_data_unit::bundle_processing_control_flags::bundle_processing_control_flags::BundleProcessingControlFlags;
use crate::protocol_data_unit::canonical_bundle_block::CanonicalBundleBlockError;
use crate::protocol_data_unit::canonical_bundle_block::canonical_bundle_block::CanonicalBundleBlock;
use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
use crate::protocol_data_unit::endpoint_identifier::SCHEME_NAME_IPN;
use crate::protocol_data_unit::endpoint_identifier::dictionary_mut::DictionaryMut;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_reference::EndpointIdentifierReference;
use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
use crate::protocol_data_unit::extended_class_of_service_block::ExtendedClassOfServiceBlockError;
use crate::protocol_data_unit::extended_class_of_service_block::extended_class_of_service_block::ExtendedClassOfServiceBlock;
use crate::protocol_data_unit::primary_bundle_block::PrimaryBundleBlockError;
use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;
use crate::protocol_data_unit::primary_bundle_block::primary_bundle_block::PrimaryBundleBlock;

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
pub mod custody_transfer_failure_procedure;
pub mod custody_transfer_procedure;
pub mod custody_transfer_success_procedure;
pub mod forwarding_contraindicated_procedure;
pub mod forwarding_failed_procedure;
pub mod managed_information;
pub mod local_bundle_delivery_procedure;
pub mod management_information_base;
pub mod polling_procedure;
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcedureError {
    BundlePoolFull,
    WorkingBufferTooSmall,
    InvalidSourceEndpointIdentifier,
    UnknownBundle,
    BundleCannotBeFragmented,
    UnknownLocalBundleIdentifier,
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
        dictionary.dictionary(),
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
    use crate::function::NewBundle;
    use crate::function::ProcedureError;
    use crate::function::RouteDecision;
    use crate::function::Routing;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
    use crate::function::encode_new_bundle;
    use crate::function::management_information_base::ManagementInformationBase;
    use crate::function::split_working_buffer;
    use crate::function::store_bundle;
    use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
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
    }

    impl TestManagementInformationBase {
        pub(crate) fn new(node_number: u64) -> Self {
            Self {
                node_number,
                generates_status_reports: true,
                accepts_custody: true,
                custody_transfer_countdown_interval: Some(100),
                fragments_bundles: true,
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
            #[allow(unused_mut)]
            let mut $state = crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState::new(
                &mut stored_bundles,
                &mut registrations,
                &mut working_buffer,
                crate::function::test::time(0),
            );
        };
    }

    pub(crate) use agent_state;
}
