use crate::function::NewBundle;
use crate::function::ProcedureError;
use crate::function::bundle_protocol_agent_state::BundleState;
use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
use crate::function::encode_new_bundle;
use crate::function::is_member;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::split_working_buffer;
use crate::function::store_bundle;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use crate::protocol_data_unit::bundle_processing_control_flags::Priority;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use crate::protocol_data_unit::primary_bundle_block::PrimaryBundleBlockError;
use crate::service::bundle_protocol_service::LocalBundleIdentifier;
use crate::service::bundle_protocol_service::send_request::SendRequest;

/// RFC 5050 - 5.2 Bundle Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BundleTransmissionProcedure;

impl BundleTransmissionProcedure {
    /// RFC 5050 - 5.2 Bundle Transmission
    pub fn new() -> Self {
        Self
    }

    /// RFC 5050 - 5.2 Bundle Transmission
    pub fn transmit<Mib: ManagementInformationBase, Neighbor: Copy, ApplicationDataUnit: AsRef<[u8]>>(
        &self,
        management_information_base: &Mib,
        state: &mut BundleProtocolAgentState<'_, Neighbor>,
        send_request: &SendRequest<'_, ApplicationDataUnit>,
        now: DelayTolerantNetworkingTime,
    ) -> Result<(usize, LocalBundleIdentifier), ProcedureError> {
        let source = send_request.source_communications_endpoint_identifier;

        if !source.is_null() && !is_member(management_information_base, &source) {
            return Err(ProcedureError::InvalidSourceEndpointIdentifier);
        }

        let priority = Priority::from(send_request.class_of_service);
        let mut bundle_processing_control_flags = send_request.delivery_options.bundle_processing_control_flags;

        bundle_processing_control_flags.set_destination_endpoint_is_a_singleton(send_request.is_singleton_endpoint_identifier);

        if let Err(error) = bundle_processing_control_flags.set_priority(priority) {
            return Err(ProcedureError::PrimaryBundleBlockError(PrimaryBundleBlockError::BundleProcessingControlFlagsError(error)));
        }

        let creation_timestamp = state.next_creation_timestamp(now);
        let reception_number = state.next_reception_number();
        let extended_class_of_service = send_request
            .delivery_options
            .extended_class_of_service
            .map(|extended_class_of_service| (management_information_base.extended_class_of_service_block_type_code(), extended_class_of_service));

        let bundle_length = {
            let (dictionary_buffer, _, bundle_buffer) = match split_working_buffer(state.working_buffer) {
                Ok(buffers) => buffers,
                Err(error) => return Err(error),
            };

            let new_bundle = NewBundle {
                bundle_processing_control_flags,
                destination: send_request.destination_communications_endpoint_identifier,
                source,
                report_to: send_request.report_to_communications_endpoint_identifier,
                custodian: EndpointIdentifier::null(),
                creation_timestamp,
                lifetime: send_request.lifetime,
                extended_class_of_service,
                fragment: None,
                payload: send_request.application_data_unit.as_ref(),
            };

            match encode_new_bundle(&new_bundle, dictionary_buffer, bundle_buffer) {
                Ok(bundle_length) => bundle_length,
                Err(error) => return Err(error),
            }
        };

        let local_bundle_identifier = state.next_local_bundle_identifier();
        let mut bundle_state = BundleState::new(Some(local_bundle_identifier), reception_number);

        bundle_state.retention_constraints.dispatch_pending = true;

        let index = match store_bundle(state, bundle_length, bundle_state) {
            Ok(index) => index,
            Err(error) => return Err(error),
        };

        state.managed_information.record_sourced(priority, bundle_length);

        Ok((index, local_bundle_identifier))
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::bundle_transmission_procedure::bundle_transmission_procedure::BundleTransmissionProcedure;
    use crate::function::decode_stored_bundle;
    use crate::function::test::EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE;
    use crate::function::test::TestBundle;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::agent_state;
    use crate::function::test::endpoint_identifier;
    use crate::function::test::time;
    use crate::protocol_data_unit::bundle::BundleError;
    use crate::protocol_data_unit::bundle_processing_control_flags::Priority;
    use crate::protocol_data_unit::bundle_processing_control_flags::bundle_processing_control_flags::BundleProcessingControlFlags;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
    use crate::protocol_data_unit::extended_class_of_service_block::extended_class_of_service_block::ExtendedClassOfServiceBlock;
    use crate::protocol_data_unit::primary_bundle_block::PrimaryBundleBlockError;
    use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;
    use crate::service::bundle_protocol_service::ClassOfService;
    use crate::service::bundle_protocol_service::DeliveryOptions;
    use crate::service::bundle_protocol_service::send_request::SendRequest;

    fn send_request(source: &'static [u8], flags: u64, extended_class_of_service: Option<ExtendedClassOfServiceBlock>) -> SendRequest<'static, &'static [u8]> {
        let delivery_options = DeliveryOptions {
            bundle_processing_control_flags: BundleProcessingControlFlags::new(flags),
            extended_class_of_service,
        };

        SendRequest::new(endpoint_identifier(source), endpoint_identifier(b"ipn:3.1"), endpoint_identifier(b"ipn:2.1"), ClassOfService::Expedited, true, delivery_options, 60, &b"data"[..]).unwrap()
    }

    #[test]
    fn creates_an_outbound_bundle() {
        agent_state!(state, 2);
        let management_information_base = TestManagementInformationBase::new(2);
        let extended_class_of_service = ExtendedClassOfServiceBlock::new(false, false, true, 7, None);

        let (index, local_bundle_identifier) = BundleTransmissionProcedure::new().transmit(&management_information_base, &mut state, &send_request(b"ipn:2.1", 0, Some(extended_class_of_service)), time(50)).unwrap();

        assert_eq!(local_bundle_identifier, 0);

        let bundle_state = *state.bundle_state(index).unwrap();

        assert!(bundle_state.retention_constraints.dispatch_pending);
        assert_eq!(state.managed_information.expedited_bundles_sourced.bundles, 1);

        let bundle = decode_stored_bundle(&state, index).unwrap();
        let primary_bundle_block = bundle.primary_bundle_block;

        assert_eq!(primary_bundle_block.custodian_endpoint_identifier(), Ok(EndpointIdentifier::null()));
        assert_eq!(primary_bundle_block.creation_timestamp, CreationTimestamp::new(50, 0));
        assert_eq!(primary_bundle_block.bundle_processing_control_flags.priority(), Priority::Expedited);
        assert!(primary_bundle_block.bundle_processing_control_flags.destination_endpoint_is_a_singleton());
        assert_eq!(bundle.extended_class_of_service_block(EXTENDED_CLASS_OF_SERVICE_BLOCK_TYPE_CODE), Ok(Some(extended_class_of_service)));
        assert_eq!(bundle.bundle_payload_block().unwrap().block_type_specific_data, b"data");
    }

    #[test]
    fn accepts_the_null_source() {
        agent_state!(state, 1);

        assert!(BundleTransmissionProcedure::new().transmit(&TestManagementInformationBase::new(2), &mut state, &send_request(b"dtn:none", 1 << 2, None), time(50)).is_ok());
    }

    #[test]
    fn rejects_a_source_of_another_node() {
        agent_state!(state, 1);

        assert_eq!(
            BundleTransmissionProcedure::new().transmit(&TestManagementInformationBase::new(2), &mut state, &send_request(b"ipn:9.1", 0, None), time(50)),
            Err(ProcedureError::InvalidSourceEndpointIdentifier)
        );
    }

    #[test]
    fn rejects_a_null_source_permitting_fragmentation() {
        agent_state!(state, 1);

        assert_eq!(
            BundleTransmissionProcedure::new().transmit(&TestManagementInformationBase::new(2), &mut state, &send_request(b"dtn:none", 0, None), time(50)),
            Err(ProcedureError::BundleError(BundleError::PrimaryBundleBlockError(PrimaryBundleBlockError::NullSourcePermitsFragmentation)))
        );
    }

    #[test]
    fn rejects_a_full_pool() {
        agent_state!(state, 1);
        TestBundle::new(0, b"full").store(&mut state, BundleState::new(None, 0)).unwrap();

        assert_eq!(
            BundleTransmissionProcedure::new().transmit(&TestManagementInformationBase::new(2), &mut state, &send_request(b"ipn:2.1", 0, None), time(50)),
            Err(ProcedureError::BundlePoolFull)
        );
    }
}
