use ccsds_io_rs::sender::Sender;

use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
use crate::function::delay_tolerant_payload_conditioning::ElisionFunction;
use crate::function::delay_tolerant_payload_conditioning::TransmissionProfile;
use crate::function::delay_tolerant_payload_conditioning::acknowledgment_handling_procedure::acknowledgment_handling_procedure::AcknowledgmentHandlingProcedure;
use crate::function::delay_tolerant_payload_conditioning::data_protocol_data_unit_handling_procedure::data_protocol_data_unit_handling_procedure::DataProtocolDataUnitHandlingProcedure;
use crate::function::delay_tolerant_payload_conditioning::data_protocol_data_unit_handling_procedure::data_protocol_data_unit_handling_procedure::DataProtocolDataUnitOutcome;
use crate::function::delay_tolerant_payload_conditioning::data_protocol_data_unit_handling_procedure::data_protocol_data_unit_handling_procedure::DataProtocolDataUnitReception;
use crate::function::delay_tolerant_payload_conditioning::data_protocol_data_unit_transmission_procedure::data_protocol_data_unit_transmission_procedure::DataProtocolDataUnitTransmissionProcedure;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::delay_tolerant_payload_conditioning_state::DelayTolerantPayloadConditioningState;
use crate::function::delay_tolerant_payload_conditioning::payload_aggregation_procedure::payload_aggregation_procedure::PayloadAggregationProcedure;
use crate::function::delay_tolerant_payload_conditioning::payload_completion_procedure::payload_completion_procedure::PayloadCompletionProcedure;
use crate::function::delay_tolerant_payload_conditioning::payload_delivery_procedure::payload_delivery_procedure::PayloadDeliveryProcedure;
use crate::function::delay_tolerant_payload_conditioning::payload_time_limit_check_procedure::payload_time_limit_check_procedure::PayloadTimeLimitCheckProcedure;
use crate::function::delay_tolerant_payload_conditioning::placeholder_expiration_procedure::placeholder_expiration_procedure::PlaceholderExpirationProcedure;
use crate::function::delay_tolerant_payload_conditioning::retransmission_check_procedure::retransmission_check_procedure::RetransmissionCheckProcedure;
use crate::function::delay_tolerant_payload_conditioning::topic_registration_procedure::topic_registration_procedure::TopicRegistrationProcedure;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::ProtocolDataUnitType;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::DelayTolerantPayloadConditioningProtocolDataUnit;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit_header::DelayTolerantPayloadConditioningProtocolDataUnitHeader;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use crate::protocol_data_unit::self_delimiting_numeric_value::SELF_DELIMITING_NUMERIC_VALUE_MAXIMUM_LENGTH;
use crate::service::bundle_protocol_agent::Clock;
use crate::service::bundle_protocol_service::DeliveryOptions;
use crate::service::bundle_protocol_service::bundle_delivery_indication::BundleDeliveryIndication;
use crate::service::bundle_protocol_service::local_bundle_identifier_indication::LocalBundleIdentifierIndication;
use crate::service::bundle_protocol_service::send_request;
use crate::service::delay_tolerant_payload_conditioning_entity::AcknowledgmentTransmissionParameters;
use crate::service::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntityError;
use crate::service::delay_tolerant_payload_conditioning_service::FaultExpression;
use crate::service::delay_tolerant_payload_conditioning_service::UserApplicationIndication;
use crate::service::delay_tolerant_payload_conditioning_service::fault_indication::FaultIndication;
use crate::service::delay_tolerant_payload_conditioning_service::item_indication::ItemIndication;
use crate::service::delay_tolerant_payload_conditioning_service::register_request::RegisterRequest;
use crate::service::delay_tolerant_payload_conditioning_service::send_request::SendRequest;
use crate::service::delay_tolerant_payload_conditioning_service::unregister_request::UnregisterRequest;

/// CCSDS 734.2-B-1 - E4.2 DTPC PDU Header
const ACKNOWLEDGMENT_PROTOCOL_DATA_UNIT_MAXIMUM_LENGTH: usize = 1 + 2 * SELF_DELIMITING_NUMERIC_VALUE_MAXIMUM_LENGTH;

/// CCSDS 734.2-B-1 - E1.3.1 DTPC Endpoint
pub struct DelayTolerantPayloadConditioningEntity<'s, EntityClock, Elision, BundleProtocol, User> {
    pub delay_tolerant_payload_conditioning_endpoint_identifier: EndpointIdentifier<'s>,
    pub transmission_profiles: &'s [TransmissionProfile<'s>],
    pub acknowledgment_transmission_parameters: AcknowledgmentTransmissionParameters,
    pub state: DelayTolerantPayloadConditioningState<'s>,
    pub clock: EntityClock,
    pub elision: Elision,
    pub bundle_protocol: BundleProtocol,
    pub user: User,
    topic_registration_procedure: TopicRegistrationProcedure,
    payload_aggregation_procedure: PayloadAggregationProcedure,
    payload_completion_procedure: PayloadCompletionProcedure,
    data_protocol_data_unit_transmission_procedure: DataProtocolDataUnitTransmissionProcedure,
    payload_time_limit_check_procedure: PayloadTimeLimitCheckProcedure,
    retransmission_check_procedure: RetransmissionCheckProcedure,
    acknowledgment_handling_procedure: AcknowledgmentHandlingProcedure,
    data_protocol_data_unit_handling_procedure: DataProtocolDataUnitHandlingProcedure,
    payload_delivery_procedure: PayloadDeliveryProcedure,
    placeholder_expiration_procedure: PlaceholderExpirationProcedure,
}

impl<'s, EntityClock, Elision, BundleProtocol, User> DelayTolerantPayloadConditioningEntity<'s, EntityClock, Elision, BundleProtocol, User> {
    /// CCSDS 734.2-B-1 - E1.3.1 DTPC Endpoint
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        delay_tolerant_payload_conditioning_endpoint_identifier: EndpointIdentifier<'s>,
        transmission_profiles: &'s [TransmissionProfile<'s>],
        acknowledgment_transmission_parameters: AcknowledgmentTransmissionParameters,
        state: DelayTolerantPayloadConditioningState<'s>,
        clock: EntityClock,
        elision: Elision,
        bundle_protocol: BundleProtocol,
        user: User,
    ) -> Self {
        Self {
            delay_tolerant_payload_conditioning_endpoint_identifier,
            transmission_profiles,
            acknowledgment_transmission_parameters,
            state,
            clock,
            elision,
            bundle_protocol,
            user,
            topic_registration_procedure: TopicRegistrationProcedure::new(),
            payload_aggregation_procedure: PayloadAggregationProcedure::new(),
            payload_completion_procedure: PayloadCompletionProcedure::new(),
            data_protocol_data_unit_transmission_procedure: DataProtocolDataUnitTransmissionProcedure::new(),
            payload_time_limit_check_procedure: PayloadTimeLimitCheckProcedure::new(),
            retransmission_check_procedure: RetransmissionCheckProcedure::new(),
            acknowledgment_handling_procedure: AcknowledgmentHandlingProcedure::new(),
            data_protocol_data_unit_handling_procedure: DataProtocolDataUnitHandlingProcedure::new(),
            payload_delivery_procedure: PayloadDeliveryProcedure::new(),
            placeholder_expiration_procedure: PlaceholderExpirationProcedure::new(),
        }
    }
}

impl<'s, EntityClock, Elision, BundleProtocol, User, UserError, BundleProtocolError> DelayTolerantPayloadConditioningEntity<'s, EntityClock, Elision, BundleProtocol, User>
where
    EntityClock: Clock,
    Elision: ElisionFunction,
    BundleProtocol: for<'p> Sender<send_request::SendRequest<'p>, Error = BundleProtocolError>,
    User: for<'p> Sender<UserApplicationIndication<ItemIndication<'p>>, Error = UserError> + Sender<FaultIndication, Error = UserError>,
{
    /// CCSDS 734.2-B-1 - E3.2.1 Register
    pub async fn register_request(&mut self, register_request: &RegisterRequest) -> Result<(), DelayTolerantPayloadConditioningEntityError<UserError, BundleProtocolError>> {
        match self.topic_registration_procedure.register(&mut self.state, register_request) {
            Ok(()) => Ok(()),
            Err(error) => self.fault(error).await,
        }
    }

    /// CCSDS 734.2-B-1 - E3.2.2 Unregister
    pub async fn unregister_request(&mut self, unregister_request: &UnregisterRequest) -> Result<(), DelayTolerantPayloadConditioningEntityError<UserError, BundleProtocolError>> {
        self.topic_registration_procedure.unregister(&mut self.state, unregister_request);

        Ok(())
    }

    /// CCSDS 734.2-B-1 - E3.3 Transmission Procedures
    pub async fn send_request(&mut self, send_request: &SendRequest<'_>) -> Result<(), DelayTolerantPayloadConditioningEntityError<UserError, BundleProtocolError>> {
        let now = self.clock.now().seconds;

        match self.payload_aggregation_procedure.aggregate(&mut self.state, self.transmission_profiles, send_request, now, &mut self.elision) {
            Ok(Some(payload_aggregator_index)) => self.complete(payload_aggregator_index, now).await,
            Ok(None) => Ok(()),
            Err(error) => self.fault(error).await,
        }
    }

    /// CCSDS 734.2-B-1 - E3.8 Reception Procedures
    pub async fn bundle_delivery_indication(&mut self, bundle_delivery_indication: &BundleDeliveryIndication<'_>) -> Result<(), DelayTolerantPayloadConditioningEntityError<UserError, BundleProtocolError>> {
        let header_information = &bundle_delivery_indication.header_information;

        if header_information.application_data_unit_is_an_administrative_record {
            return Ok(());
        }

        let protocol_data_unit = match DelayTolerantPayloadConditioningProtocolDataUnit::decode(bundle_delivery_indication.application_data_unit) {
            Ok(protocol_data_unit) => protocol_data_unit,
            Err(_) => return Ok(()),
        };
        let source_endpoint_identifier = header_information.source_endpoint_identifier;

        if protocol_data_unit.header.protocol_data_unit_type == ProtocolDataUnitType::Acknowledgment {
            let _ = self.acknowledgment_handling_procedure.handle(&mut self.state, self.transmission_profiles, &source_endpoint_identifier, &protocol_data_unit.header);

            return Ok(());
        }

        let now = self.clock.now().seconds;
        let reception = DataProtocolDataUnitReception {
            time_of_delivery: header_information.time_of_delivery.seconds,
            remaining_time_to_live: header_information.remaining_time_to_live,
            now,
        };
        let outcome = match self.data_protocol_data_unit_handling_procedure.handle(&mut self.state, &source_endpoint_identifier, &protocol_data_unit.header, bundle_delivery_indication.application_data_unit, &reception) {
            Ok(outcome) => outcome,
            Err(error) => return self.fault(error).await,
        };

        if outcome.acknowledge()
            && let Err(error) = self.acknowledge(&source_endpoint_identifier, &protocol_data_unit.header).await
        {
            return Err(error);
        }

        match outcome {
            DataProtocolDataUnitOutcome::Unacknowledged { .. } => match Self::deliver_items(&self.state, &mut self.user, &protocol_data_unit, &source_endpoint_identifier).await {
                Ok(()) => Ok(()),
                Err(error) => Err(DelayTolerantPayloadConditioningEntityError::UserError(error)),
            },
            DataProtocolDataUnitOutcome::Collected { collector_index, deliver: true } => self.deliver(collector_index).await,
            _ => Ok(()),
        }
    }

    /// CCSDS 734.2-B-1 - E3.6 Payload Time Limit Check
    pub async fn poll(&mut self) -> Result<(), DelayTolerantPayloadConditioningEntityError<UserError, BundleProtocolError>> {
        let now = self.clock.now().seconds;
        let mut first_payload_aggregator_index = 0;

        while let Some(payload_aggregator_index) = self.payload_time_limit_check_procedure.check(&self.state, now, first_payload_aggregator_index) {
            first_payload_aggregator_index = payload_aggregator_index + 1;

            if let Err(error) = self.complete(payload_aggregator_index, now).await {
                return Err(error);
            }
        }

        let mut first_outbound_index = 0;

        while let Some(outbound_index) = self.retransmission_check_procedure.check(&mut self.state, self.transmission_profiles, now, first_outbound_index) {
            first_outbound_index = outbound_index + 1;

            if let Err(error) = self.transmit(outbound_index, now).await {
                return Err(error);
            }
        }

        while let Some(collector_index) = self.placeholder_expiration_procedure.expire(&mut self.state, now) {
            if let Err(error) = self.deliver(collector_index).await {
                return Err(error);
            }
        }

        Ok(())
    }

    /// CCSDS 734.2-B-1 - E3.4 Payload Completion
    async fn complete(&mut self, payload_aggregator_index: usize, now: u64) -> Result<(), DelayTolerantPayloadConditioningEntityError<UserError, BundleProtocolError>> {
        match self.payload_completion_procedure.complete(&mut self.state, self.transmission_profiles, payload_aggregator_index, now) {
            Ok(Some(outbound_index)) => self.transmit(outbound_index, now).await,
            Ok(None) => Ok(()),
            Err(error) => self.fault(error).await,
        }
    }

    /// CCSDS 734.2-B-1 - E3.5 Data PDU Transmission
    async fn transmit(&mut self, outbound_index: usize, now: u64) -> Result<(), DelayTolerantPayloadConditioningEntityError<UserError, BundleProtocolError>> {
        let transmission = match self.data_protocol_data_unit_transmission_procedure.transmit(&self.state, self.transmission_profiles, outbound_index) {
            Ok(transmission) => transmission,
            Err(error) => return self.fault(error).await,
        };
        let transmission_profile = transmission.transmission_profile;
        let bundle_protocol_request = match send_request::SendRequest::new(
            self.delay_tolerant_payload_conditioning_endpoint_identifier,
            transmission.destination_endpoint_identifier,
            transmission_profile.report_to_endpoint_identifier,
            transmission_profile.class_of_service,
            transmission_profile.is_singleton_endpoint_identifier,
            transmission_profile.delivery_options,
            transmission.lifetime,
            transmission.data_protocol_data_unit,
        ) {
            Ok(bundle_protocol_request) => bundle_protocol_request,
            Err(error) => return Err(DelayTolerantPayloadConditioningEntityError::BundleProtocolServiceError(error)),
        };

        if let Err(error) = self.bundle_protocol.send(&bundle_protocol_request).await {
            return Err(DelayTolerantPayloadConditioningEntityError::BundleProtocolError(error));
        }

        match self.data_protocol_data_unit_transmission_procedure.transmitted(&mut self.state, self.transmission_profiles, outbound_index, now) {
            Ok(()) => Ok(()),
            Err(error) => self.fault(error).await,
        }
    }

    /// CCSDS 734.2-B-1 - E3.10.2 Acknowledgment
    async fn acknowledge(&mut self, source_endpoint_identifier: &EndpointIdentifier<'_>, header: &DelayTolerantPayloadConditioningProtocolDataUnitHeader) -> Result<(), DelayTolerantPayloadConditioningEntityError<UserError, BundleProtocolError>> {
        let mut acknowledgment_protocol_data_unit = [0u8; ACKNOWLEDGMENT_PROTOCOL_DATA_UNIT_MAXIMUM_LENGTH];
        let acknowledgment_header = DelayTolerantPayloadConditioningProtocolDataUnitHeader::new(ProtocolDataUnitType::Acknowledgment, header.profile_identifier, header.payload_sequence_number);
        let acknowledgment_protocol_data_unit_length = match acknowledgment_header.encode(&mut acknowledgment_protocol_data_unit) {
            Ok(length) => length,
            Err(error) => return self.fault(DelayTolerantPayloadConditioningProcedureError::DelayTolerantPayloadConditioningProtocolDataUnitError(error)).await,
        };
        let bundle_protocol_request = match send_request::SendRequest::new(
            self.delay_tolerant_payload_conditioning_endpoint_identifier,
            *source_endpoint_identifier,
            EndpointIdentifier::null(),
            self.acknowledgment_transmission_parameters.class_of_service,
            true,
            DeliveryOptions::default(),
            self.acknowledgment_transmission_parameters.lifetime,
            &acknowledgment_protocol_data_unit[..acknowledgment_protocol_data_unit_length],
        ) {
            Ok(bundle_protocol_request) => bundle_protocol_request,
            Err(error) => return Err(DelayTolerantPayloadConditioningEntityError::BundleProtocolServiceError(error)),
        };

        match self.bundle_protocol.send(&bundle_protocol_request).await {
            Ok(()) => Ok(()),
            Err(error) => Err(DelayTolerantPayloadConditioningEntityError::BundleProtocolError(error)),
        }
    }

    /// CCSDS 734.2-B-1 - E3.11 Payload Delivery
    async fn deliver(&mut self, collector_index: usize) -> Result<(), DelayTolerantPayloadConditioningEntityError<UserError, BundleProtocolError>> {
        while let Some(received_index) = self.payload_delivery_procedure.next(&self.state, collector_index) {
            let received = &self.state.received_data_protocol_data_units[received_index];
            let collector = &self.state.data_protocol_data_unit_collectors[collector_index];

            if let Ok(protocol_data_unit) = DelayTolerantPayloadConditioningProtocolDataUnit::decode(&received.buffer[..received.length])
                && let Some(source_endpoint_identifier) = collector.source_endpoint_identifier()
                && let Err(error) = Self::deliver_items(&self.state, &mut self.user, &protocol_data_unit, &source_endpoint_identifier).await
            {
                return Err(DelayTolerantPayloadConditioningEntityError::UserError(error));
            }

            self.payload_delivery_procedure.delivered(&mut self.state, received_index);
        }

        Ok(())
    }

    /// CCSDS 734.2-B-1 - E3.11.2 Application Data Item Delivery
    async fn deliver_items(
        state: &DelayTolerantPayloadConditioningState<'_>,
        user: &mut User,
        protocol_data_unit: &DelayTolerantPayloadConditioningProtocolDataUnit<'_>,
        source_endpoint_identifier: &EndpointIdentifier<'_>,
    ) -> Result<(), UserError> {
        for topic_block in protocol_data_unit.topic_blocks() {
            if let Some(topic_registration) = state.topic_registration(topic_block.topic_identifier) {
                for data_item_block in topic_block.data_item_blocks() {
                    let item_indication = ItemIndication::new(data_item_block.application_data_item, topic_block.topic_identifier, *source_endpoint_identifier);

                    if let Err(error) = user.send(&UserApplicationIndication::new(topic_registration.user_application, item_indication)).await {
                        return Err(error);
                    }
                }
            }
        }

        Ok(())
    }

    /// CCSDS 734.2-B-1 - E2.1.5.5 Fault.indication
    async fn fault(&mut self, error: DelayTolerantPayloadConditioningProcedureError) -> Result<(), DelayTolerantPayloadConditioningEntityError<UserError, BundleProtocolError>> {
        match self.user.send(&FaultIndication::new(FaultExpression::ProcedureError(error))).await {
            Ok(()) => Ok(()),
            Err(error) => Err(DelayTolerantPayloadConditioningEntityError::UserError(error)),
        }
    }
}

impl<'s, 'p, EntityClock, Elision, BundleProtocol, User, UserError, BundleProtocolError> Sender<BundleDeliveryIndication<'p>> for DelayTolerantPayloadConditioningEntity<'s, EntityClock, Elision, BundleProtocol, User>
where
    EntityClock: Clock,
    Elision: ElisionFunction,
    BundleProtocol: for<'q> Sender<send_request::SendRequest<'q>, Error = BundleProtocolError>,
    User: for<'q> Sender<UserApplicationIndication<ItemIndication<'q>>, Error = UserError> + Sender<FaultIndication, Error = UserError>,
{
    type Error = DelayTolerantPayloadConditioningEntityError<UserError, BundleProtocolError>;

    /// CCSDS 734.2-B-1 - E2.2 Services Required of BP
    async fn send(&mut self, bundle_delivery_indication: &BundleDeliveryIndication<'p>) -> Result<(), Self::Error> {
        self.bundle_delivery_indication(bundle_delivery_indication).await
    }
}

impl<'s, EntityClock, Elision, BundleProtocol, User, UserError, BundleProtocolError> Sender<LocalBundleIdentifierIndication> for DelayTolerantPayloadConditioningEntity<'s, EntityClock, Elision, BundleProtocol, User>
where
    EntityClock: Clock,
    Elision: ElisionFunction,
    BundleProtocol: for<'q> Sender<send_request::SendRequest<'q>, Error = BundleProtocolError>,
    User: for<'q> Sender<UserApplicationIndication<ItemIndication<'q>>, Error = UserError> + Sender<FaultIndication, Error = UserError>,
{
    type Error = DelayTolerantPayloadConditioningEntityError<UserError, BundleProtocolError>;

    /// CCSDS 734.2-B-1 - E2.2 Services Required of BP
    async fn send(&mut self, _: &LocalBundleIdentifierIndication) -> Result<(), Self::Error> {
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod test {
    use core::convert::Infallible;

    use ccsds_io_rs::sender::Sender;

    use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
    use crate::function::delay_tolerant_payload_conditioning::test::OPTIMIZATION;
    use crate::function::delay_tolerant_payload_conditioning::test::TRANSPORT;
    use crate::function::delay_tolerant_payload_conditioning::test::TestElisionFunction;
    use crate::function::delay_tolerant_payload_conditioning::test::UNCONDITIONED;
    use crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state;
    use crate::function::delay_tolerant_payload_conditioning::test::endpoint_identifier;
    use crate::function::delay_tolerant_payload_conditioning::test::transmission_profiles;
    use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
    use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;
    use crate::service::bundle_protocol_agent::Clock;
    use crate::service::bundle_protocol_service::ClassOfService;
    use crate::service::bundle_protocol_service::HeaderInformation;
    use crate::service::bundle_protocol_service::bundle_delivery_indication::BundleDeliveryIndication;
    use crate::service::bundle_protocol_service::send_request;
    use crate::service::delay_tolerant_payload_conditioning_entity::AcknowledgmentTransmissionParameters;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntity;
    use crate::service::delay_tolerant_payload_conditioning_service::FaultExpression;
    use crate::service::delay_tolerant_payload_conditioning_service::UserApplicationIndication;
    use crate::service::delay_tolerant_payload_conditioning_service::fault_indication::FaultIndication;
    use crate::service::delay_tolerant_payload_conditioning_service::item_indication::ItemIndication;
    use crate::service::delay_tolerant_payload_conditioning_service::register_request::RegisterRequest;
    use crate::service::delay_tolerant_payload_conditioning_service::send_request::SendRequest;
    use crate::service::test::block_on;

    const CAPACITY: usize = 8;

    pub(crate) struct TestClock {
        pub(crate) seconds: u64,
    }

    impl Clock for TestClock {
        fn now(&self) -> DelayTolerantNetworkingTime {
            DelayTolerantNetworkingTime::new(self.seconds, 0).unwrap()
        }
    }

    pub(crate) struct TestBundleProtocol {
        pub(crate) destinations: [[u8; 16]; CAPACITY],
        pub(crate) destination_lengths: [usize; CAPACITY],
        pub(crate) application_data_units: [[u8; 128]; CAPACITY],
        pub(crate) application_data_unit_lengths: [usize; CAPACITY],
        pub(crate) lifetimes: [u64; CAPACITY],
        pub(crate) count: usize,
    }

    impl TestBundleProtocol {
        pub(crate) fn new() -> Self {
            Self {
                destinations: [[0; 16]; CAPACITY],
                destination_lengths: [0; CAPACITY],
                application_data_units: [[0; 128]; CAPACITY],
                application_data_unit_lengths: [0; CAPACITY],
                lifetimes: [0; CAPACITY],
                count: 0,
            }
        }

        pub(crate) fn application_data_unit(&self, index: usize) -> &[u8] {
            &self.application_data_units[index][..self.application_data_unit_lengths[index]]
        }

        pub(crate) fn destination(&self, index: usize) -> &[u8] {
            &self.destinations[index][..self.destination_lengths[index]]
        }
    }

    impl<'p> Sender<send_request::SendRequest<'p>> for TestBundleProtocol {
        type Error = Infallible;

        async fn send(&mut self, send_request: &send_request::SendRequest<'p>) -> Result<(), Self::Error> {
            let destination_length = send_request.destination_communications_endpoint_identifier.encode(&mut self.destinations[self.count]).unwrap();
            let application_data_unit_length = send_request.application_data_unit.len();

            self.destination_lengths[self.count] = destination_length;
            self.application_data_units[self.count][..application_data_unit_length].copy_from_slice(send_request.application_data_unit);
            self.application_data_unit_lengths[self.count] = application_data_unit_length;
            self.lifetimes[self.count] = send_request.lifetime;
            self.count += 1;

            Ok(())
        }
    }

    pub(crate) struct TestUser {
        pub(crate) user_applications: [u64; CAPACITY],
        pub(crate) topic_identifiers: [u64; CAPACITY],
        pub(crate) items: [[u8; 16]; CAPACITY],
        pub(crate) item_lengths: [usize; CAPACITY],
        pub(crate) count: usize,
        pub(crate) fault: Option<FaultExpression>,
    }

    impl TestUser {
        pub(crate) fn new() -> Self {
            Self {
                user_applications: [0; CAPACITY],
                topic_identifiers: [0; CAPACITY],
                items: [[0; 16]; CAPACITY],
                item_lengths: [0; CAPACITY],
                count: 0,
                fault: None,
            }
        }

        pub(crate) fn item(&self, index: usize) -> &[u8] {
            &self.items[index][..self.item_lengths[index]]
        }
    }

    impl<'p> Sender<UserApplicationIndication<ItemIndication<'p>>> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, user_application_indication: &UserApplicationIndication<ItemIndication<'p>>) -> Result<(), Self::Error> {
            let item = user_application_indication.indication.application_data_item;

            self.user_applications[self.count] = user_application_indication.user_application;
            self.topic_identifiers[self.count] = user_application_indication.indication.topic_identifier;
            self.items[self.count][..item.len()].copy_from_slice(item);
            self.item_lengths[self.count] = item.len();
            self.count += 1;

            Ok(())
        }
    }

    impl Sender<FaultIndication> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, fault_indication: &FaultIndication) -> Result<(), Self::Error> {
            self.fault = Some(fault_indication.fault_expression);

            Ok(())
        }
    }

    pub(crate) const ACKNOWLEDGMENT_TRANSMISSION_PARAMETERS: AcknowledgmentTransmissionParameters = AcknowledgmentTransmissionParameters {
        lifetime: 60,
        class_of_service: ClassOfService::Normal,
    };

    macro_rules! entity {
        ($entity:ident, $scheme_specific_part:expr, $transmission_profiles:expr) => {
            delay_tolerant_payload_conditioning_state!(state);

            let mut $entity = DelayTolerantPayloadConditioningEntity::new(
                endpoint_identifier($scheme_specific_part),
                $transmission_profiles,
                ACKNOWLEDGMENT_TRANSMISSION_PARAMETERS,
                state,
                TestClock { seconds: 10 },
                TestElisionFunction { invocations: 0 },
                TestBundleProtocol::new(),
                TestUser::new(),
            );
        };
    }

    pub(crate) fn bundle_delivery_indication<'a>(source: &'static [u8], time_of_delivery: u64, application_data_unit: &'a [u8]) -> BundleDeliveryIndication<'a> {
        let header_information = HeaderInformation {
            source_endpoint_identifier: endpoint_identifier(source),
            destination_endpoint_identifier: endpoint_identifier(b"2.1"),
            creation_timestamp: CreationTimestamp::new(time_of_delivery, 0),
            remaining_time_to_live: 50,
            time_of_delivery: DelayTolerantNetworkingTime::new(time_of_delivery, 0).unwrap(),
            application_data_unit_is_an_administrative_record: false,
            acknowledgement_by_application_is_requested: false,
        };

        BundleDeliveryIndication::new(header_information, application_data_unit)
    }

    #[test]
    fn indicates_a_fault_for_a_conflicting_registration() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, b"1.1", &transmission_profiles);

        block_on(entity.register_request(&RegisterRequest::new(1, 7, None))).unwrap();
        block_on(entity.register_request(&RegisterRequest::new(2, 7, None))).unwrap();

        assert_eq!(entity.user.fault, Some(FaultExpression::ProcedureError(DelayTolerantPayloadConditioningProcedureError::TopicRegisteredToAnotherUserApplication)));
    }

    #[test]
    fn indicates_a_fault_for_an_unknown_transmission_profile() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, b"1.1", &transmission_profiles);

        block_on(entity.send_request(&SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), 9))).unwrap();

        assert_eq!(entity.user.fault, Some(FaultExpression::ProcedureError(DelayTolerantPayloadConditioningProcedureError::UnknownTransmissionProfile)));
        assert_eq!(entity.bundle_protocol.count, 0);
    }

    #[test]
    fn transmits_an_unconditioned_application_data_item() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, b"1.1", &transmission_profiles);

        block_on(entity.send_request(&SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), UNCONDITIONED))).unwrap();

        assert_eq!(entity.bundle_protocol.count, 1);
        assert_eq!(entity.bundle_protocol.destination(0), b"ipn:2.1");
        assert_eq!(entity.bundle_protocol.application_data_unit(0), &[0b0000_0000, UNCONDITIONED as u8, 0, 7, 1, 1, b'a']);
        assert_eq!(entity.bundle_protocol.lifetimes[0], 100);
        assert!(entity.state.outbound_data_protocol_data_units.iter().all(|outbound| !outbound.in_use));
    }

    #[test]
    fn aggregates_until_the_aggregation_deadline() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, b"1.1", &transmission_profiles);

        block_on(entity.send_request(&SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), OPTIMIZATION))).unwrap();
        block_on(entity.send_request(&SendRequest::new(b"b", 7, endpoint_identifier(b"2.1"), OPTIMIZATION))).unwrap();
        block_on(entity.poll()).unwrap();

        assert_eq!(entity.bundle_protocol.count, 0);

        entity.clock.seconds = 20;

        block_on(entity.poll()).unwrap();

        assert_eq!(entity.bundle_protocol.count, 1);
        assert_eq!(entity.bundle_protocol.application_data_unit(0), &[0b0000_0000, OPTIMIZATION as u8, 0, 7, 2, 1, b'a', 1, b'b']);

        block_on(entity.poll()).unwrap();

        assert_eq!(entity.bundle_protocol.count, 1);
    }

    #[test]
    fn retransmits_until_the_retransmission_limit() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, b"1.1", &transmission_profiles);

        block_on(entity.send_request(&SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), TRANSPORT))).unwrap();

        for (seconds, count, lifetime) in [(35, 2, 75), (60, 3, 50), (85, 4, 25)] {
            entity.clock.seconds = seconds;

            block_on(entity.poll()).unwrap();

            assert_eq!(entity.bundle_protocol.count, count);
            assert_eq!(entity.bundle_protocol.lifetimes[count - 1], lifetime);
        }

        entity.clock.seconds = 110;

        block_on(entity.poll()).unwrap();

        assert_eq!(entity.bundle_protocol.count, 4);
        assert!(entity.state.outbound_data_protocol_data_units.iter().all(|outbound| !outbound.in_use));
    }

    #[test]
    fn delivers_unacknowledged_items_to_the_registered_user_application() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, b"2.1", &transmission_profiles);

        block_on(entity.register_request(&RegisterRequest::new(5, 7, None))).unwrap();
        block_on(entity.bundle_delivery_indication(&bundle_delivery_indication(b"1.1", 10, &[0b0000_0000, UNCONDITIONED as u8, 0, 7, 1, 1, b'a', 8, 1, 1, b'b']))).unwrap();

        assert_eq!(entity.user.count, 1);
        assert_eq!(entity.user.user_applications[0], 5);
        assert_eq!(entity.user.item(0), b"a");
        assert_eq!(entity.bundle_protocol.count, 0);
    }

    #[test]
    fn delivers_transport_payloads_in_transmission_order() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, b"2.1", &transmission_profiles);

        block_on(entity.register_request(&RegisterRequest::new(5, 7, None))).unwrap();
        block_on(entity.bundle_delivery_indication(&bundle_delivery_indication(b"1.1", 10, &[0b0000_0000, TRANSPORT as u8, 2, 7, 1, 1, b'b']))).unwrap();

        assert_eq!(entity.user.count, 0);
        assert_eq!(entity.bundle_protocol.count, 1);
        assert_eq!(entity.bundle_protocol.application_data_unit(0), &[0b0000_0001, TRANSPORT as u8, 2]);
        assert_eq!(entity.bundle_protocol.destination(0), b"ipn:1.1");

        block_on(entity.bundle_delivery_indication(&bundle_delivery_indication(b"1.1", 10, &[0b0000_0000, TRANSPORT as u8, 1, 7, 1, 1, b'a']))).unwrap();

        assert_eq!(entity.user.count, 2);
        assert_eq!(entity.user.item(0), b"a");
        assert_eq!(entity.user.item(1), b"b");

        block_on(entity.bundle_delivery_indication(&bundle_delivery_indication(b"1.1", 10, &[0b0000_0000, TRANSPORT as u8, 1, 7, 1, 1, b'a']))).unwrap();

        assert_eq!(entity.user.count, 2);
        assert_eq!(entity.bundle_protocol.count, 3);
    }

    #[test]
    fn delivers_past_expired_placeholders() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, b"2.1", &transmission_profiles);

        block_on(entity.register_request(&RegisterRequest::new(5, 7, None))).unwrap();
        block_on(entity.bundle_delivery_indication(&bundle_delivery_indication(b"1.1", 10, &[0b0000_0000, TRANSPORT as u8, 2, 7, 1, 1, b'b']))).unwrap();

        entity.clock.seconds = 58;

        block_on(entity.poll()).unwrap();

        assert_eq!(entity.user.count, 0);

        entity.clock.seconds = 59;

        block_on(entity.poll()).unwrap();

        assert_eq!(entity.user.count, 1);
        assert_eq!(entity.user.item(0), b"b");
    }

    #[test]
    fn discards_ill_formed_and_inappropriate_protocol_data_units() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, b"2.1", &transmission_profiles);

        block_on(entity.bundle_delivery_indication(&bundle_delivery_indication(b"1.1", 10, &[0b0100_0000, TRANSPORT as u8, 1, 7, 1, 1, b'a']))).unwrap();
        block_on(entity.bundle_delivery_indication(&bundle_delivery_indication(b"1.1", 10, &[0b0000_0001, TRANSPORT as u8, 1]))).unwrap();

        assert_eq!(entity.user.count, 0);
        assert_eq!(entity.user.fault, None);
        assert_eq!(entity.bundle_protocol.count, 0);
    }
}
