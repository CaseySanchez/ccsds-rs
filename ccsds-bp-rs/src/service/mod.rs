pub mod bundle_protocol_agent;
pub mod bundle_protocol_service;
pub mod convergence_layer_adapter;
pub mod delay_tolerant_payload_conditioning_entity;
pub mod delay_tolerant_payload_conditioning_service;

#[cfg(test)]
pub(crate) mod test {
    use core::convert::Infallible;
    use core::future::Future;
    use core::pin::pin;
    use core::task::Context;
    use core::task::Poll;
    use core::task::Waker;

    use ccsds_epp_rs::service::encapsulation_service::encapsulation_indication::EncapsulationIndication;
    use ccsds_epp_rs::service::encapsulation_service::encapsulation_request::EncapsulationRequest;
    use ccsds_epp_rs::service_data_unit::data_unit::data_unit::DataUnit;
    use ccsds_io_rs::sender::Sender;

    use crate::function::RouteDecision;
    use crate::function::Routing;
    use crate::function::delay_tolerant_payload_conditioning::test::TRANSPORT;
    use crate::function::delay_tolerant_payload_conditioning::test::TestElisionFunction;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntity;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::ACKNOWLEDGMENT_TRANSMISSION_PARAMETERS;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::TestBundleProtocol;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::bundle_delivery_indication;
    use crate::function::test::CUSTODY_TRANSFER_REQUESTED;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestRouting;
    use crate::function::test::agent_state;
    use crate::function::test::endpoint_identifier;
    use crate::function::test::forward_to;
    use crate::function::test::stored_bundle_count;
    use crate::function::test::time;
    use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
    use crate::protocol_data_unit::bundle::bundle::Bundle;
    use crate::protocol_data_unit::extended_class_of_service_block::extended_class_of_service_block::ExtendedClassOfServiceBlock;
    use crate::protocol_data_unit::bundle_processing_control_flags::bundle_processing_control_flags::BundleProcessingControlFlags;
    use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
    use crate::service::bundle_protocol_agent::Clock;
    use crate::service::bundle_protocol_agent::ConvergenceLayerRequest;
    use crate::service::bundle_protocol_agent::bundle_protocol_agent::BundleProtocolAgent;
    use crate::service::bundle_protocol_service::ClassOfService;
    use crate::service::bundle_protocol_service::DeliveryFailureAction;
    use crate::service::bundle_protocol_service::DeliveryOptions;
    use crate::service::bundle_protocol_service::RegistrationState;
    use crate::service::bundle_protocol_service::bundle_delivery_indication::BundleDeliveryIndication;
    use crate::service::bundle_protocol_service::cancel_request::CancelRequest;
    use crate::service::bundle_protocol_service::change_registration_state_request::ChangeRegistrationStateRequest;
    use crate::service::bundle_protocol_service::local_bundle_identifier_indication::LocalBundleIdentifierIndication;
    use crate::service::bundle_protocol_service::poll_request::PollRequest;
    use crate::service::bundle_protocol_service::register_request::RegisterRequest;
    use crate::service::bundle_protocol_service::send_request::SendRequest;
    use crate::service::convergence_layer_adapter::ConvergenceLayerIndication;
    use crate::service::convergence_layer_adapter::encapsulation_service_convergence_layer_adapter::EncapsulationServiceConvergenceLayerAdapter;

    const CAPACITY: usize = 8;

    pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        let mut context = Context::from_waker(Waker::noop());

        loop {
            if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
                return output;
            }
        }
    }

    struct TestClock {
        seconds: u64,
    }

    impl Clock for TestClock {
        fn now(&self) -> DelayTolerantNetworkingTime {
            time(self.seconds)
        }
    }

    struct TestConvergenceLayer {
        bundles: [[u8; 512]; CAPACITY],
        lengths: [usize; CAPACITY],
        neighbors: [u8; CAPACITY],
        count: usize,
    }

    impl TestConvergenceLayer {
        fn new() -> Self {
            Self {
                bundles: [[0; 512]; CAPACITY],
                lengths: [0; CAPACITY],
                neighbors: [0; CAPACITY],
                count: 0,
            }
        }
    }

    impl<'p> Sender<ConvergenceLayerRequest<'p, u8>> for TestConvergenceLayer {
        type Error = Infallible;

        async fn send(&mut self, convergence_layer_request: &ConvergenceLayerRequest<'p, u8>) -> Result<(), Self::Error> {
            let length = convergence_layer_request.bundle.len();

            self.bundles[self.count][..length].copy_from_slice(convergence_layer_request.bundle);
            self.lengths[self.count] = length;
            self.neighbors[self.count] = convergence_layer_request.neighbor;
            self.count += 1;

            Ok(())
        }
    }

    struct TestEncapsulation {
        data: [[u8; 512]; CAPACITY],
        lengths: [usize; CAPACITY],
        count: usize,
    }

    impl TestEncapsulation {
        fn new() -> Self {
            Self {
                data: [[0; 512]; CAPACITY],
                lengths: [0; CAPACITY],
                count: 0,
            }
        }
    }

    impl<'p> Sender<EncapsulationRequest<'p, u8>> for TestEncapsulation {
        type Error = Infallible;

        async fn send(&mut self, encapsulation_request: &EncapsulationRequest<'p, u8>) -> Result<(), Self::Error> {
            let length = encapsulation_request.data_unit.buffer.len();

            self.data[self.count][..length].copy_from_slice(encapsulation_request.data_unit.buffer);
            self.lengths[self.count] = length;
            self.count += 1;

            Ok(())
        }
    }

    struct TestUpperLayer;

    impl<'p> Sender<ConvergenceLayerIndication<'p>> for TestUpperLayer {
        type Error = Infallible;

        async fn send(&mut self, _: &ConvergenceLayerIndication<'p>) -> Result<(), Self::Error> {
            Ok(())
        }
    }

    struct TestUser {
        local_bundle_identifiers: usize,
        payloads: [[u8; 64]; CAPACITY],
        lengths: [usize; CAPACITY],
        administrative_records: [bool; CAPACITY],
        count: usize,
    }

    impl TestUser {
        fn new() -> Self {
            Self {
                local_bundle_identifiers: 0,
                payloads: [[0; 64]; CAPACITY],
                lengths: [0; CAPACITY],
                administrative_records: [false; CAPACITY],
                count: 0,
            }
        }

        fn payload(&self, index: usize) -> &[u8] {
            &self.payloads[index][..self.lengths[index]]
        }
    }

    impl Sender<LocalBundleIdentifierIndication> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, _: &LocalBundleIdentifierIndication) -> Result<(), Self::Error> {
            self.local_bundle_identifiers += 1;

            Ok(())
        }
    }

    impl<'p> Sender<BundleDeliveryIndication<'p>> for TestUser {
        type Error = Infallible;

        async fn send(&mut self, bundle_delivery_indication: &BundleDeliveryIndication<'p>) -> Result<(), Self::Error> {
            let length = bundle_delivery_indication.application_data_unit.len();

            self.payloads[self.count][..length].copy_from_slice(bundle_delivery_indication.application_data_unit);
            self.lengths[self.count] = length;
            self.administrative_records[self.count] = bundle_delivery_indication.header_information.application_data_unit_is_an_administrative_record;
            self.count += 1;

            Ok(())
        }
    }

    fn send_request(flags: u64, lifetime: u64, application_data_unit: &'static [u8]) -> SendRequest<'static> {
        let delivery_options = DeliveryOptions {
            bundle_processing_control_flags: BundleProcessingControlFlags::new(flags),
            extended_class_of_service: None,
        };

        SendRequest::new(endpoint_identifier(b"ipn:1.1"), endpoint_identifier(b"ipn:2.1"), endpoint_identifier(b"dtn:none"), ClassOfService::Normal, true, delivery_options, lifetime, application_data_unit).unwrap()
    }

    fn destination() -> InterplanetaryNetworkEndpointIdentifier {
        InterplanetaryNetworkEndpointIdentifier::new(2, 1).unwrap()
    }

    macro_rules! loopback {
        ($from:expr, $to:expr) => {
            let count = $from.convergence_layer.count;

            $from.convergence_layer.count = 0;

            for index in 0..count {
                let length = $from.convergence_layer.lengths[index];
                let bundle = $from.convergence_layer.bundles[index];

                block_on($to.bundle_indication(&bundle[..length])).unwrap();
            }
        };
    }

    macro_rules! agents {
        ($sender:ident, $receiver:ident, $sender_routing:expr) => {
            agent_state!(sender_state, CAPACITY);
            agent_state!(receiver_state, CAPACITY);

            let mut $sender = BundleProtocolAgent::new(TestManagementInformationBase::new(1), TestClock { seconds: 10 }, $sender_routing, sender_state, TestConvergenceLayer::new(), TestUser::new());
            let mut $receiver = BundleProtocolAgent::new(TestManagementInformationBase::new(2), TestClock { seconds: 10 }, forward_to(1), receiver_state, TestConvergenceLayer::new(), TestUser::new());

            block_on($receiver.register_request(&RegisterRequest::new(DeliveryFailureAction::Defer, destination()))).unwrap();
        };
    }

    fn activate() -> ChangeRegistrationStateRequest {
        ChangeRegistrationStateRequest::new(destination(), RegistrationState::Active)
    }

    struct CopyingRouting {
        additional_neighbors: [u8; 2],
        transmitted_neighbors: [u8; CAPACITY],
        transmitted_lengths: [usize; CAPACITY],
        transmitted_count: usize,
    }

    impl Routing for CopyingRouting {
        type Neighbor = u8;

        fn route(&mut self, _bundle: &Bundle<'_>, _extended_class_of_service: Option<&ExtendedClassOfServiceBlock>, _now: DelayTolerantNetworkingTime) -> RouteDecision<u8> {
            RouteDecision::Forward {
                neighbor: 2,
                maximum_bundle_length: None,
                unidirectional: false,
            }
        }

        fn additional_neighbor(&mut self, index: usize) -> Option<u8> {
            self.additional_neighbors.get(index).copied()
        }

        fn transmitted(&mut self, neighbor: u8, _bundle: &Bundle<'_>, _extended_class_of_service: Option<&ExtendedClassOfServiceBlock>, bundle_length: usize) {
            self.transmitted_neighbors[self.transmitted_count] = neighbor;
            self.transmitted_lengths[self.transmitted_count] = bundle_length;
            self.transmitted_count += 1;
        }
    }

    #[test]
    fn forwards_copies_to_additional_neighbors() {
        let routing = CopyingRouting {
            additional_neighbors: [3, 4],
            transmitted_neighbors: [0; CAPACITY],
            transmitted_lengths: [0; CAPACITY],
            transmitted_count: 0,
        };

        agents!(sender, receiver, routing);
        block_on(receiver.change_registration_state_request(&activate())).unwrap();

        block_on(sender.send_request(&send_request(SINGLETON | CUSTODY_TRANSFER_REQUESTED, 100, b"critical"))).unwrap();

        let mut neighbors = [0u8; 3];

        neighbors.copy_from_slice(&sender.convergence_layer.neighbors[..3]);
        neighbors.sort_unstable();

        assert_eq!(sender.convergence_layer.count, 3);
        assert_eq!(neighbors, [2, 3, 4]);
        assert_eq!(sender.convergence_layer.bundles[0][..sender.convergence_layer.lengths[0]], sender.convergence_layer.bundles[1][..sender.convergence_layer.lengths[1]]);
        assert_eq!(sender.routing.transmitted_count, 3);
        assert_eq!(&sender.routing.transmitted_lengths[..3], &sender.convergence_layer.lengths[..3]);

        let mut transmitted_neighbors = sender.routing.transmitted_neighbors;

        transmitted_neighbors[..3].sort_unstable();

        assert_eq!(&transmitted_neighbors[..3], &[2, 3, 4]);

        loopback!(sender, receiver);

        assert_eq!(receiver.user.payload(0), b"critical");
    }

    #[test]
    fn delivers_a_bundle_through_the_loopback() {
        agents!(sender, receiver, forward_to(2));
        block_on(receiver.change_registration_state_request(&activate())).unwrap();

        block_on(sender.send_request(&send_request(SINGLETON, 100, b"hello"))).unwrap();

        assert_eq!(sender.user.local_bundle_identifiers, 1);
        assert_eq!(sender.convergence_layer.count, 1);
        assert_eq!(stored_bundle_count(&sender.state), 0);

        loopback!(sender, receiver);

        assert_eq!(receiver.user.count, 1);
        assert_eq!(receiver.user.payload(0), b"hello");
        assert_eq!(stored_bundle_count(&receiver.state), 0);
    }

    #[test]
    fn releases_custody_after_custodial_delivery() {
        agents!(sender, receiver, forward_to(2));
        block_on(receiver.change_registration_state_request(&activate())).unwrap();

        block_on(sender.send_request(&send_request(SINGLETON | CUSTODY_TRANSFER_REQUESTED, 100, b"custody"))).unwrap();

        assert_eq!(stored_bundle_count(&sender.state), 1);

        loopback!(sender, receiver);

        assert_eq!(receiver.user.payload(0), b"custody");
        assert_eq!(receiver.convergence_layer.count, 1);

        loopback!(receiver, sender);

        assert_eq!(stored_bundle_count(&sender.state), 0);
        assert_eq!(sender.user.count, 0);
    }

    #[test]
    fn reforwards_after_custody_transfer_timer_expiration() {
        agents!(sender, receiver, forward_to(2));

        block_on(sender.send_request(&send_request(SINGLETON | CUSTODY_TRANSFER_REQUESTED, 1000, b"custody"))).unwrap();

        assert_eq!(sender.convergence_layer.count, 1);

        sender.clock.seconds = 110;
        block_on(sender.poll()).unwrap();

        assert_eq!(sender.convergence_layer.count, 2);
        assert_eq!(sender.state.managed_information.failed_custody_transfers.bundles, 1);
        assert_eq!(receiver.user.count, 0);
    }

    #[test]
    fn fragments_and_reassembles_a_bundle() {
        let routing = TestRouting {
            decision: RouteDecision::Forward {
                neighbor: 2,
                maximum_bundle_length: Some(64),
                unidirectional: false,
            },
        };

        agents!(sender, receiver, routing);
        block_on(receiver.change_registration_state_request(&activate())).unwrap();

        block_on(sender.send_request(&send_request(SINGLETON, 100, b"0123456789abcdefghijklmnopqrstuvwxyz"))).unwrap();

        assert!(sender.convergence_layer.count > 1);
        assert!(sender.convergence_layer.lengths[..sender.convergence_layer.count].iter().all(|length| *length <= 64));

        loopback!(sender, receiver);

        assert_eq!(receiver.user.count, 1);
        assert_eq!(receiver.user.payload(0), b"0123456789abcdefghijklmnopqrstuvwxyz");
        assert_eq!(stored_bundle_count(&receiver.state), 0);
    }

    #[test]
    fn defers_delivery_until_polled() {
        agents!(sender, receiver, forward_to(2));

        block_on(sender.send_request(&send_request(SINGLETON, 100, b"deferred"))).unwrap();
        loopback!(sender, receiver);

        assert_eq!(receiver.user.count, 0);
        assert_eq!(stored_bundle_count(&receiver.state), 1);

        block_on(receiver.poll_request(&PollRequest::new(destination()))).unwrap();

        assert_eq!(receiver.user.payload(0), b"deferred");
        assert_eq!(stored_bundle_count(&receiver.state), 0);
    }

    #[test]
    fn deletes_an_expired_bundle() {
        agents!(sender, receiver, forward_to(2));

        block_on(sender.send_request(&send_request(SINGLETON, 100, b"expired"))).unwrap();
        loopback!(sender, receiver);

        receiver.clock.seconds = 1000;
        block_on(receiver.poll()).unwrap();

        assert_eq!(stored_bundle_count(&receiver.state), 0);
        assert_eq!(receiver.state.managed_information.expired_deletions, 1);
    }

    #[test]
    fn cancels_a_contraindicated_transmission() {
        let routing = TestRouting {
            decision: RouteDecision::Contraindicated {
                reason_code: crate::protocol_data_unit::administrative_record::StatusReportReasonCode::NoTimelyContactWithNextNodeOnRoute,
                declare_failure: false,
            },
        };

        agents!(sender, receiver, routing);

        block_on(sender.send_request(&send_request(SINGLETON, 100, b"cancel"))).unwrap();

        assert_eq!(stored_bundle_count(&sender.state), 1);

        block_on(sender.cancel_request(&CancelRequest::new(0))).unwrap();

        assert_eq!(stored_bundle_count(&sender.state), 0);
        assert_eq!(sender.state.managed_information.cancellation_deletions, 1);
        assert_eq!(receiver.user.count, 0);
    }

    #[test]
    fn forwards_a_contraindicated_bundle_once_a_route_exists() {
        let routing = TestRouting {
            decision: RouteDecision::Contraindicated {
                reason_code: crate::protocol_data_unit::administrative_record::StatusReportReasonCode::NoTimelyContactWithNextNodeOnRoute,
                declare_failure: false,
            },
        };

        agents!(sender, receiver, routing);
        block_on(receiver.change_registration_state_request(&activate())).unwrap();

        block_on(sender.send_request(&send_request(SINGLETON, 100, b"later"))).unwrap();

        assert_eq!(sender.convergence_layer.count, 0);

        sender.routing = forward_to(2);
        block_on(sender.poll()).unwrap();
        loopback!(sender, receiver);

        assert_eq!(receiver.user.payload(0), b"later");
    }

    #[test]
    fn releases_custody_through_an_aggregate_custody_signal() {
        agents!(sender, receiver, forward_to(2));
        sender.management_information_base.aggregate_custody_signals_enabled = true;
        receiver.management_information_base.aggregate_custody_signals_enabled = true;
        block_on(receiver.change_registration_state_request(&activate())).unwrap();

        block_on(sender.send_request(&send_request(SINGLETON | CUSTODY_TRANSFER_REQUESTED, 1000, b"first"))).unwrap();
        block_on(sender.send_request(&send_request(SINGLETON | CUSTODY_TRANSFER_REQUESTED, 1000, b"second"))).unwrap();

        assert_eq!(stored_bundle_count(&sender.state), 2);

        loopback!(sender, receiver);

        assert_eq!(receiver.user.payload(0), b"first");
        assert_eq!(receiver.user.payload(1), b"second");
        assert_eq!(receiver.convergence_layer.count, 0);
        assert_eq!(receiver.state.pending_aggregate_custody_signals[0].custody_identifiers(), &[0, 1]);

        receiver.clock.seconds = 60;
        block_on(receiver.poll()).unwrap();

        assert_eq!(receiver.convergence_layer.count, 1);

        loopback!(receiver, sender);

        assert_eq!(stored_bundle_count(&sender.state), 0);
        assert_eq!(sender.user.count, 0);
    }

    #[test]
    fn delivers_a_bundle_through_the_encapsulation_service_convergence_layer_adapter() {
        const BUNDLE_PROTOCOL: u8 = 0b110;
        const BUNDLE_PROTOCOL_EXTENSION: u8 = 0b0011;

        agents!(sender, receiver, forward_to(2));
        block_on(receiver.change_registration_state_request(&activate())).unwrap();

        let mut sending_transmission_buffer = [0u8; 512];
        let mut sending_reception_buffer = [0u8; 512];
        let mut receiving_transmission_buffer = [0u8; 512];
        let mut receiving_reception_buffer = [0u8; 512];
        let mut sending_adapter = EncapsulationServiceConvergenceLayerAdapter::new(
            BUNDLE_PROTOCOL,
            Some(BUNDLE_PROTOCOL_EXTENSION),
            TestEncapsulation::new(),
            TestUpperLayer,
            &mut sending_transmission_buffer,
            &mut sending_reception_buffer,
        );
        let mut receiving_adapter = EncapsulationServiceConvergenceLayerAdapter::new(
            BUNDLE_PROTOCOL,
            Some(BUNDLE_PROTOCOL_EXTENSION),
            TestEncapsulation::new(),
            receiver,
            &mut receiving_transmission_buffer,
            &mut receiving_reception_buffer,
        );

        block_on(sender.send_request(&send_request(SINGLETON, 100, b"hello"))).unwrap();

        let bundle_length = sender.convergence_layer.lengths[0];
        let bundle = sender.convergence_layer.bundles[0];

        block_on(sending_adapter.send(&ConvergenceLayerRequest { neighbor: 4u8, bundle: &bundle[..bundle_length] })).unwrap();

        let data_length = sending_adapter.encapsulation.lengths[0];
        let data = sending_adapter.encapsulation.data[0];

        assert!(data_length < bundle_length);

        let encapsulation_indication = EncapsulationIndication::new(DataUnit::new(&data[..data_length]).unwrap(), 4u8, BUNDLE_PROTOCOL, Some(BUNDLE_PROTOCOL_EXTENSION)).unwrap();

        block_on(receiving_adapter.send(&encapsulation_indication)).unwrap();

        assert_eq!(receiving_adapter.upper_layer.user.count, 1);
        assert_eq!(receiving_adapter.upper_layer.user.payload(0), b"hello");
    }

    #[test]
    fn acknowledges_a_transport_payload_through_the_loopback() {
        let transmission_profiles = crate::function::delay_tolerant_payload_conditioning::test::transmission_profiles();

        crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state!(sender_state);
        crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state!(receiver_state);

        let mut sender = DelayTolerantPayloadConditioningEntity::new(
            crate::function::delay_tolerant_payload_conditioning::test::endpoint_identifier(b"1.1"),
            &transmission_profiles,
            ACKNOWLEDGMENT_TRANSMISSION_PARAMETERS,
            sender_state,
            crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::TestClock { seconds: 10 },
            TestElisionFunction { invocations: 0 },
            TestBundleProtocol::new(),
            crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::TestUser::new(),
        );
        let mut receiver = DelayTolerantPayloadConditioningEntity::new(
            crate::function::delay_tolerant_payload_conditioning::test::endpoint_identifier(b"2.1"),
            &transmission_profiles,
            ACKNOWLEDGMENT_TRANSMISSION_PARAMETERS,
            receiver_state,
            crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::TestClock { seconds: 10 },
            TestElisionFunction { invocations: 0 },
            TestBundleProtocol::new(),
            crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::TestUser::new(),
        );

        block_on(receiver.register_request(&crate::service::delay_tolerant_payload_conditioning_service::register_request::RegisterRequest::new(5, 7, None))).unwrap();
        block_on(sender.send_request(&crate::service::delay_tolerant_payload_conditioning_service::send_request::SendRequest::new(b"hello", 7, crate::function::delay_tolerant_payload_conditioning::test::endpoint_identifier(b"2.1"), TRANSPORT))).unwrap();

        let data_protocol_data_unit = sender.bundle_protocol.application_data_unit(0);

        block_on(receiver.send(&bundle_delivery_indication(b"1.1", 10, data_protocol_data_unit))).unwrap();

        assert_eq!(receiver.user.count, 1);
        assert_eq!(receiver.user.user_applications[0], 5);
        assert_eq!(receiver.user.item(0), b"hello");
        assert!(sender.state.outbound_data_protocol_data_units.iter().any(|outbound| outbound.in_use));

        let acknowledgment_protocol_data_unit = receiver.bundle_protocol.application_data_unit(0);

        block_on(sender.send(&bundle_delivery_indication(b"2.1", 10, acknowledgment_protocol_data_unit))).unwrap();

        assert!(sender.state.outbound_data_protocol_data_units.iter().all(|outbound| !outbound.in_use));

        sender.clock.seconds = 100;

        block_on(sender.poll()).unwrap();

        assert_eq!(sender.bundle_protocol.count, 1);
    }
}
