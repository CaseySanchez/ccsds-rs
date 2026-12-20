pub mod acknowledgment_handling_procedure;
pub mod data_protocol_data_unit_handling_procedure;
pub mod data_protocol_data_unit_transmission_procedure;
pub mod delay_tolerant_payload_conditioning_state;
pub mod payload_aggregation_procedure;
pub mod payload_completion_procedure;
pub mod payload_delivery_procedure;
pub mod payload_time_limit_check_procedure;
pub mod placeholder_expiration_procedure;
pub mod retransmission_check_procedure;
pub mod topic_registration_procedure;

use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::ApplicationDataItemList;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::DelayTolerantPayloadConditioningProtocolDataUnitError;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use crate::service::bundle_protocol_service::ClassOfService;
use crate::service::bundle_protocol_service::DeliveryOptions;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DelayTolerantPayloadConditioningProcedureError {
    TopicRegisteredToAnotherUserApplication,
    TopicRegistrationPoolFull,
    UnknownTransmissionProfile,
    PayloadAggregatorPoolFull,
    EndpointIdentifierBufferTooSmall,
    PayloadBufferFull,
    OutboundDataProtocolDataUnitPoolFull,
    OutboundDataProtocolDataUnitBufferTooSmall,
    UnknownOutboundDataProtocolDataUnit,
    InappropriateAcknowledgment,
    DataProtocolDataUnitCollectorPoolFull,
    ReceivedDataProtocolDataUnitPoolFull,
    ReceivedDataProtocolDataUnitBufferTooSmall,
    DelayTolerantPayloadConditioningProtocolDataUnitError(DelayTolerantPayloadConditioningProtocolDataUnitError),
}

/// CCSDS 734.2-B-1 - E1.3.7 Transmission Profile
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransmissionProfile<'a> {
    pub profile_identifier: u64,
    pub lifetime: u64,
    pub report_to_endpoint_identifier: EndpointIdentifier<'a>,
    pub class_of_service: ClassOfService,
    pub is_singleton_endpoint_identifier: bool,
    pub delivery_options: DeliveryOptions,
    pub retransmission_limit: u64,
    pub aggregation_size_limit: u64,
    pub aggregation_time_limit: u64,
}

impl<'a> TransmissionProfile<'a> {
    /// CCSDS 734.2-B-1 - E3.4 Payload Completion
    pub fn nominal_round_trip_time(&self) -> u64 {
        self.lifetime / (self.retransmission_limit.saturating_add(1))
    }
}

/// CCSDS 734.2-B-1 - E1.3.12 Elision Function
pub trait ElisionFunction {
    /// CCSDS 734.2-B-1 - E3.3.5 Elision
    fn elide(&mut self, elision_function: u64, application_data_items: &mut ApplicationDataItemList<'_>);
}

/// CCSDS 734.2-B-1 - E1.3.7 Transmission Profile
pub(crate) fn transmission_profile_index(transmission_profiles: &[TransmissionProfile<'_>], profile_identifier: u64) -> Result<usize, DelayTolerantPayloadConditioningProcedureError> {
    match transmission_profiles.iter().position(|transmission_profile| transmission_profile.profile_identifier == profile_identifier) {
        Some(index) => Ok(index),
        None => Err(DelayTolerantPayloadConditioningProcedureError::UnknownTransmissionProfile),
    }
}

#[cfg(test)]
pub(crate) mod test {
    use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
    use crate::function::delay_tolerant_payload_conditioning::ElisionFunction;
    use crate::function::delay_tolerant_payload_conditioning::TransmissionProfile;
    use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::ApplicationDataItemList;
    use crate::function::delay_tolerant_payload_conditioning::transmission_profile_index;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
    use crate::service::bundle_protocol_service::ClassOfService;
    use crate::service::bundle_protocol_service::DeliveryOptions;

    pub(crate) const TRANSPORT: u64 = 1;
    pub(crate) const OPTIMIZATION: u64 = 2;
    pub(crate) const UNCONDITIONED: u64 = 3;

    pub(crate) fn transmission_profile(profile_identifier: u64, retransmission_limit: u64, aggregation_size_limit: u64, aggregation_time_limit: u64) -> TransmissionProfile<'static> {
        TransmissionProfile {
            profile_identifier,
            lifetime: 100,
            report_to_endpoint_identifier: EndpointIdentifier::null(),
            class_of_service: ClassOfService::Normal,
            is_singleton_endpoint_identifier: true,
            delivery_options: DeliveryOptions::default(),
            retransmission_limit,
            aggregation_size_limit,
            aggregation_time_limit,
        }
    }

    pub(crate) fn transmission_profiles() -> [TransmissionProfile<'static>; 3] {
        [transmission_profile(TRANSPORT, 3, 0, 0), transmission_profile(OPTIMIZATION, 0, 8, 10), transmission_profile(UNCONDITIONED, 0, 0, 0)]
    }

    pub(crate) fn endpoint_identifier(scheme_specific_part: &'static [u8]) -> EndpointIdentifier<'static> {
        EndpointIdentifier::new(b"ipn", scheme_specific_part).unwrap()
    }

    // Removes every application data item except the most recent.
    pub(crate) struct TestElisionFunction {
        pub(crate) invocations: usize,
    }

    impl ElisionFunction for TestElisionFunction {
        fn elide(&mut self, _: u64, application_data_items: &mut ApplicationDataItemList<'_>) {
            self.invocations += 1;

            while application_data_items.len() > 1 {
                application_data_items.remove(0);
            }
        }
    }

    macro_rules! delay_tolerant_payload_conditioning_state {
        ($state:ident) => {
            let mut topic_registrations = [None; 4];
            let mut destination_buffers = [[0u8; 16]; 2];
            let mut payload_buffers = [[0u8; 128]; 2];
            let [destination_buffer_1, destination_buffer_2] = &mut destination_buffers;
            let [payload_buffer_1, payload_buffer_2] = &mut payload_buffers;
            let mut payload_aggregators = [
                crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::PayloadAggregator::new(destination_buffer_1, payload_buffer_1),
                crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::PayloadAggregator::new(destination_buffer_2, payload_buffer_2),
            ];
            let mut outbound_buffers = [[0u8; 128]; 3];
            let [outbound_buffer_1, outbound_buffer_2, outbound_buffer_3] = &mut outbound_buffers;
            let mut outbound_data_protocol_data_units = [
                crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::OutboundDataProtocolDataUnit::new(outbound_buffer_1),
                crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::OutboundDataProtocolDataUnit::new(outbound_buffer_2),
                crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::OutboundDataProtocolDataUnit::new(outbound_buffer_3),
            ];
            let mut source_buffers = [[0u8; 16]; 2];
            let [source_buffer_1, source_buffer_2] = &mut source_buffers;
            let mut data_protocol_data_unit_collectors = [
                crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::DataProtocolDataUnitCollector::new(source_buffer_1),
                crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::DataProtocolDataUnitCollector::new(source_buffer_2),
            ];
            let mut received_buffers = [[0u8; 128]; 3];
            let [received_buffer_1, received_buffer_2, received_buffer_3] = &mut received_buffers;
            let mut received_data_protocol_data_units = [
                crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::ReceivedDataProtocolDataUnit::new(received_buffer_1),
                crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::ReceivedDataProtocolDataUnit::new(received_buffer_2),
                crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::ReceivedDataProtocolDataUnit::new(received_buffer_3),
            ];
            #[allow(unused_mut)]
            let mut $state = crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::delay_tolerant_payload_conditioning_state::DelayTolerantPayloadConditioningState::new(
                &mut topic_registrations,
                &mut payload_aggregators,
                &mut outbound_data_protocol_data_units,
                &mut data_protocol_data_unit_collectors,
                &mut received_data_protocol_data_units,
            );
        };
    }

    pub(crate) use delay_tolerant_payload_conditioning_state;

    #[test]
    fn computes_the_nominal_round_trip_time() {
        assert_eq!(transmission_profile(TRANSPORT, 3, 0, 0).nominal_round_trip_time(), 25);
        assert_eq!(transmission_profile(OPTIMIZATION, 0, 8, 10).nominal_round_trip_time(), 100);
    }

    #[test]
    fn finds_a_transmission_profile() {
        let transmission_profiles = transmission_profiles();

        assert_eq!(transmission_profile_index(&transmission_profiles, OPTIMIZATION), Ok(1));
        assert_eq!(transmission_profile_index(&transmission_profiles, 9), Err(DelayTolerantPayloadConditioningProcedureError::UnknownTransmissionProfile));
    }
}
