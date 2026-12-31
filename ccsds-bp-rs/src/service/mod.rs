pub mod bundle_protocol_agent;
pub mod bundle_protocol_service;
pub mod convergence_layer_adapter;
pub mod delay_tolerant_payload_conditioning_entity;
pub mod delay_tolerant_payload_conditioning_service;

#[cfg(test)]
pub(crate) mod test {
    use ccsds_epp_rs::service::encapsulation_service::encapsulation_indication::EncapsulationIndication;

    use crate::function::RouteDecision;
    use crate::function::Routing;
    use crate::function::delay_tolerant_payload_conditioning::test::TRANSPORT;
    use crate::function::delay_tolerant_payload_conditioning::test::TestElisionFunction;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntity;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::ACKNOWLEDGMENT_TRANSMISSION_PARAMETERS;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::bundle_delivery_indication;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::drain as drain_entity;
    use crate::function::test::CUSTODY_TRANSFER_REQUESTED;
    use crate::function::test::SINGLETON;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestRouting;
    use crate::function::test::endpoint_identifier;
    use crate::function::test::forward_to;
    use crate::function::test::stored_bundle_count;
    use crate::function::test::time;
    use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
    use crate::protocol_data_unit::bundle::bundle::Bundle;
    use crate::protocol_data_unit::bundle_processing_control_flags::bundle_processing_control_flags::BundleProcessingControlFlags;
    use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
    use crate::protocol_data_unit::extended_class_of_service_block::extended_class_of_service_block::ExtendedClassOfServiceBlock;
    use crate::service::bundle_protocol_agent::BundleProtocolAgentOutput;
    use crate::service::bundle_protocol_agent::Clock;
    use crate::service::bundle_protocol_agent::ConvergenceLayerRequest;
    use crate::service::bundle_protocol_agent::bundle_protocol_agent::BundleProtocolAgent;
    use crate::service::bundle_protocol_service::ClassOfService;
    use crate::service::bundle_protocol_service::DeliveryOptions;
    use crate::service::bundle_protocol_service::RegistrationState;
    use crate::service::bundle_protocol_service::bundle_delivery_indication::BundleDeliveryIndication;
    use crate::service::bundle_protocol_service::cancel_request::CancelRequest;
    use crate::service::bundle_protocol_service::change_registration_state_request::ChangeRegistrationStateRequest;
    use crate::service::bundle_protocol_service::poll_request::PollRequest;
    use crate::service::bundle_protocol_service::send_request::SendRequest;
    use crate::service::convergence_layer_adapter::encapsulation_service_convergence_layer_adapter::EncapsulationServiceConvergenceLayerAdapter;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::Recorder;

    pub(crate) const CAPACITY: usize = 8;

    pub(crate) struct TestClock {
        pub(crate) seconds: u64,
    }

    impl Clock for TestClock {
        fn now(&self) -> DelayTolerantNetworkingTime {
            time(self.seconds)
        }
    }

    pub(crate) struct Loopback {
        pub(crate) bundles: [[u8; 512]; CAPACITY],
        pub(crate) lengths: [usize; CAPACITY],
        pub(crate) neighbors: [u8; CAPACITY],
        pub(crate) count: usize,
    }

    impl Loopback {
        pub(crate) fn new() -> Self {
            Self {
                bundles: [[0; 512]; CAPACITY],
                lengths: [0; CAPACITY],
                neighbors: [0; CAPACITY],
                count: 0,
            }
        }

        pub(crate) fn store(&mut self, convergence_layer_request: &ConvergenceLayerRequest<'_, u8>) {
            let length = convergence_layer_request.bundle.len();

            self.bundles[self.count][..length].copy_from_slice(convergence_layer_request.bundle);
            self.lengths[self.count] = length;
            self.neighbors[self.count] = convergence_layer_request.neighbor;
            self.count += 1;
        }
    }

    pub(crate) struct UserRecorder {
        payloads: [[u8; 64]; CAPACITY],
        pub(crate) lengths: [usize; CAPACITY],
        administrative_records: [bool; CAPACITY],
        pub(crate) count: usize,
    }

    impl UserRecorder {
        pub(crate) fn new() -> Self {
            Self {
                payloads: [[0; 64]; CAPACITY],
                lengths: [0; CAPACITY],
                administrative_records: [false; CAPACITY],
                count: 0,
            }
        }

        pub(crate) fn payload(&self, index: usize) -> &[u8] {
            &self.payloads[index][..self.lengths[index]]
        }

        pub(crate) fn record(&mut self, bundle_delivery_indication: &BundleDeliveryIndication<'_, &[u8]>) {
            let length = bundle_delivery_indication.application_data_unit.len();

            self.payloads[self.count][..length].copy_from_slice(bundle_delivery_indication.application_data_unit);
            self.lengths[self.count] = length;
            self.administrative_records[self.count] = bundle_delivery_indication.header_information.application_data_unit_is_an_administrative_record;
            self.count += 1;
        }
    }

    pub(crate) struct TestNode<'s, Route: Routing<Neighbor = u8>> {
        pub(crate) agent: BundleProtocolAgent<'s, TestManagementInformationBase, TestClock, Route>,
        pub(crate) convergence_layer: Loopback,
        pub(crate) user: UserRecorder,
    }

    impl<'s, Route: Routing<Neighbor = u8>> TestNode<'s, Route> {
        pub(crate) fn drain(&mut self) {
            while let Some(output) = self.agent.poll().unwrap() {
                match output {
                    BundleProtocolAgentOutput::ConvergenceLayerRequest(convergence_layer_request) => self.convergence_layer.store(&convergence_layer_request),
                    BundleProtocolAgentOutput::BundleDeliveryIndication(bundle_delivery_indication) => self.user.record(&bundle_delivery_indication),
                }
            }
        }
    }

    pub(crate) fn send_request(flags: u64, lifetime: u64, application_data_unit: &'static [u8]) -> SendRequest<'static, &'static [u8]> {
        let delivery_options = DeliveryOptions {
            bundle_processing_control_flags: BundleProcessingControlFlags::new(flags),
            extended_class_of_service: None,
        };

        SendRequest::new(endpoint_identifier(b"ipn:1.1"), endpoint_identifier(b"ipn:2.1"), endpoint_identifier(b"dtn:none"), ClassOfService::Normal, true, delivery_options, lifetime, application_data_unit).unwrap()
    }

    pub(crate) fn destination() -> InterplanetaryNetworkEndpointIdentifier {
        InterplanetaryNetworkEndpointIdentifier::new(2, 1).unwrap()
    }

    macro_rules! loopback {
        ($from:expr, $to:expr) => {
            let count = $from.convergence_layer.count;

            $from.convergence_layer.count = 0;

            for index in 0..count {
                let length = $from.convergence_layer.lengths[index];
                let bundle = $from.convergence_layer.bundles[index];

                $to.agent.receive(&bundle[..length]).unwrap();
                $to.drain();
            }
        };
    }

    macro_rules! agents {
        ($sender:ident, $receiver:ident, $sender_routing:expr) => {
            crate::function::test::agent_state!(sender_state, crate::service::test::CAPACITY);
            crate::function::test::agent_state!(receiver_state, crate::service::test::CAPACITY);

            #[allow(unused_mut)]
            let mut $sender = crate::service::test::TestNode {
                agent: crate::service::bundle_protocol_agent::bundle_protocol_agent::BundleProtocolAgent::new(crate::function::test::TestManagementInformationBase::new(1), crate::service::test::TestClock { seconds: 10 }, $sender_routing, sender_state),
                convergence_layer: crate::service::test::Loopback::new(),
                user: crate::service::test::UserRecorder::new(),
            };

            let mut $receiver = crate::service::test::TestNode {
                agent: crate::service::bundle_protocol_agent::bundle_protocol_agent::BundleProtocolAgent::new(crate::function::test::TestManagementInformationBase::new(2), crate::service::test::TestClock { seconds: 10 }, crate::function::test::forward_to(1), receiver_state),
                convergence_layer: crate::service::test::Loopback::new(),
                user: crate::service::test::UserRecorder::new(),
            };

            $receiver.agent.register_request(crate::service::bundle_protocol_service::register_request::RegisterRequest::new(crate::service::bundle_protocol_service::DeliveryFailureAction::Defer, crate::service::test::destination())).unwrap();
        };
    }

    pub(crate) use agents;

    pub(crate) fn activate() -> ChangeRegistrationStateRequest {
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
        receiver.agent.change_registration_state_request(activate()).unwrap();
        receiver.drain();

        sender.agent.send_request(send_request(SINGLETON | CUSTODY_TRANSFER_REQUESTED, 100, b"critical")).unwrap();
        sender.drain();

        let mut neighbors = [0u8; 3];

        neighbors.copy_from_slice(&sender.convergence_layer.neighbors[..3]);
        neighbors.sort_unstable();

        assert_eq!(sender.convergence_layer.count, 3);
        assert_eq!(neighbors, [2, 3, 4]);
        assert_eq!(sender.convergence_layer.bundles[0][..sender.convergence_layer.lengths[0]], sender.convergence_layer.bundles[1][..sender.convergence_layer.lengths[1]]);
        assert_eq!(sender.agent.routing.transmitted_count, 3);
        assert_eq!(&sender.agent.routing.transmitted_lengths[..3], &sender.convergence_layer.lengths[..3]);

        let mut transmitted_neighbors = sender.agent.routing.transmitted_neighbors;

        transmitted_neighbors[..3].sort_unstable();

        assert_eq!(&transmitted_neighbors[..3], &[2, 3, 4]);

        loopback!(sender, receiver);

        assert_eq!(receiver.user.payload(0), b"critical");
    }

    #[test]
    fn delivers_a_bundle_through_the_loopback() {
        agents!(sender, receiver, forward_to(2));
        receiver.agent.change_registration_state_request(activate()).unwrap();
        receiver.drain();

        sender.agent.send_request(send_request(SINGLETON, 100, b"hello")).unwrap();
        sender.drain();

        assert_eq!(sender.convergence_layer.count, 1);
        assert_eq!(stored_bundle_count(&sender.agent.state), 0);

        loopback!(sender, receiver);

        assert_eq!(receiver.user.count, 1);
        assert_eq!(receiver.user.payload(0), b"hello");
        assert_eq!(stored_bundle_count(&receiver.agent.state), 0);
    }

    #[test]
    fn releases_custody_after_custodial_delivery() {
        agents!(sender, receiver, forward_to(2));
        receiver.agent.change_registration_state_request(activate()).unwrap();
        receiver.drain();

        sender.agent.send_request(send_request(SINGLETON | CUSTODY_TRANSFER_REQUESTED, 100, b"custody")).unwrap();
        sender.drain();

        assert_eq!(stored_bundle_count(&sender.agent.state), 1);

        loopback!(sender, receiver);

        assert_eq!(receiver.user.payload(0), b"custody");
        assert_eq!(receiver.convergence_layer.count, 1);

        loopback!(receiver, sender);

        assert_eq!(stored_bundle_count(&sender.agent.state), 0);
        assert_eq!(sender.user.count, 0);
    }

    #[test]
    fn reforwards_after_custody_transfer_timer_expiration() {
        agents!(sender, receiver, forward_to(2));

        sender.agent.send_request(send_request(SINGLETON | CUSTODY_TRANSFER_REQUESTED, 1000, b"custody")).unwrap();
        sender.drain();

        assert_eq!(sender.convergence_layer.count, 1);

        sender.agent.clock.seconds = 110;
        sender.agent.expire_timers().unwrap();
        sender.drain();

        assert_eq!(sender.convergence_layer.count, 2);
        assert_eq!(sender.agent.state.managed_information.failed_custody_transfers.bundles, 1);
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
        receiver.agent.change_registration_state_request(activate()).unwrap();
        receiver.drain();

        sender.agent.send_request(send_request(SINGLETON, 100, b"0123456789abcdefghijklmnopqrstuvwxyz")).unwrap();
        sender.drain();

        assert!(sender.convergence_layer.count > 1);
        assert!(sender.convergence_layer.lengths[..sender.convergence_layer.count].iter().all(|length| *length <= 64));

        loopback!(sender, receiver);

        assert_eq!(receiver.user.count, 1);
        assert_eq!(receiver.user.payload(0), b"0123456789abcdefghijklmnopqrstuvwxyz");
        assert_eq!(stored_bundle_count(&receiver.agent.state), 0);
    }

    #[test]
    fn defers_delivery_until_polled() {
        agents!(sender, receiver, forward_to(2));

        sender.agent.send_request(send_request(SINGLETON, 100, b"deferred")).unwrap();
        sender.drain();
        loopback!(sender, receiver);

        assert_eq!(receiver.user.count, 0);
        assert_eq!(stored_bundle_count(&receiver.agent.state), 1);

        receiver.agent.poll_request(PollRequest::new(destination())).unwrap();
        receiver.drain();

        assert_eq!(receiver.user.payload(0), b"deferred");
        assert_eq!(stored_bundle_count(&receiver.agent.state), 0);
    }

    #[test]
    fn deletes_an_expired_bundle() {
        agents!(sender, receiver, forward_to(2));

        sender.agent.send_request(send_request(SINGLETON, 100, b"expired")).unwrap();
        sender.drain();
        loopback!(sender, receiver);

        receiver.agent.clock.seconds = 1000;
        receiver.agent.expire_timers().unwrap();
        receiver.drain();

        assert_eq!(stored_bundle_count(&receiver.agent.state), 0);
        assert_eq!(receiver.agent.state.managed_information.expired_deletions, 1);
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

        sender.agent.send_request(send_request(SINGLETON, 100, b"cancel")).unwrap();
        sender.drain();

        assert_eq!(stored_bundle_count(&sender.agent.state), 1);

        sender.agent.cancel_request(CancelRequest::new(0)).unwrap();
        sender.drain();

        assert_eq!(stored_bundle_count(&sender.agent.state), 0);
        assert_eq!(sender.agent.state.managed_information.cancellation_deletions, 1);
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
        receiver.agent.change_registration_state_request(activate()).unwrap();
        receiver.drain();

        sender.agent.send_request(send_request(SINGLETON, 100, b"later")).unwrap();
        sender.drain();

        assert_eq!(sender.convergence_layer.count, 0);

        sender.agent.routing = forward_to(2);
        sender.agent.expire_timers().unwrap();
        sender.drain();
        loopback!(sender, receiver);

        assert_eq!(receiver.user.payload(0), b"later");
    }

    #[test]
    fn releases_custody_through_an_aggregate_custody_signal() {
        agents!(sender, receiver, forward_to(2));
        sender.agent.management_information_base.aggregate_custody_signals_enabled = true;
        receiver.agent.management_information_base.aggregate_custody_signals_enabled = true;
        receiver.agent.change_registration_state_request(activate()).unwrap();
        receiver.drain();

        sender.agent.send_request(send_request(SINGLETON | CUSTODY_TRANSFER_REQUESTED, 1000, b"first")).unwrap();
        sender.drain();
        sender.agent.send_request(send_request(SINGLETON | CUSTODY_TRANSFER_REQUESTED, 1000, b"second")).unwrap();
        sender.drain();

        assert_eq!(stored_bundle_count(&sender.agent.state), 2);

        loopback!(sender, receiver);

        assert_eq!(receiver.user.payload(0), b"first");
        assert_eq!(receiver.user.payload(1), b"second");
        assert_eq!(receiver.convergence_layer.count, 0);
        assert_eq!(receiver.agent.state.pending_aggregate_custody_signals[0].custody_identifiers(), &[0, 1]);

        receiver.agent.clock.seconds = 60;
        receiver.agent.expire_timers().unwrap();
        receiver.drain();

        assert_eq!(receiver.convergence_layer.count, 1);

        loopback!(receiver, sender);

        assert_eq!(stored_bundle_count(&sender.agent.state), 0);
        assert_eq!(sender.user.count, 0);
    }

    #[test]
    fn delivers_a_bundle_through_the_encapsulation_service_convergence_layer_adapter() {
        const BUNDLE_PROTOCOL: u8 = 0b110;
        const BUNDLE_PROTOCOL_EXTENSION: u8 = 0b0011;

        agents!(sender, receiver, forward_to(2));
        receiver.agent.change_registration_state_request(activate()).unwrap();

        let mut sending_transmission_buffer = [0u8; 512];
        let mut sending_reception_buffer = [0u8; 512];
        let mut receiving_transmission_buffer = [0u8; 512];
        let mut receiving_reception_buffer = [0u8; 512];
        let mut sending_adapter = EncapsulationServiceConvergenceLayerAdapter::new(BUNDLE_PROTOCOL, Some(BUNDLE_PROTOCOL_EXTENSION), &mut sending_transmission_buffer, &mut sending_reception_buffer);
        let mut receiving_adapter = EncapsulationServiceConvergenceLayerAdapter::new(BUNDLE_PROTOCOL, Some(BUNDLE_PROTOCOL_EXTENSION), &mut receiving_transmission_buffer, &mut receiving_reception_buffer);

        sender.agent.send_request(send_request(SINGLETON, 100, b"hello")).unwrap();

        let convergence_layer_request = match sender.agent.poll().unwrap().unwrap() {
            BundleProtocolAgentOutput::ConvergenceLayerRequest(convergence_layer_request) => convergence_layer_request,
            output => panic!("{output:?}"),
        };

        let bundle_length = convergence_layer_request.bundle.len();
        let encapsulation_request = sending_adapter.convergence_layer_request(convergence_layer_request).unwrap();

        assert!(encapsulation_request.data_unit.len() < bundle_length);

        let encapsulation_indication = EncapsulationIndication::new(
            encapsulation_request.data_unit,
            encapsulation_request.space_data_link_protocol_channel,
            encapsulation_request.encapsulation_protocol_identifier,
            encapsulation_request.encapsulation_protocol_identifier_extension,
        )
        .unwrap();
        let convergence_layer_indication = receiving_adapter.encapsulation_indication(encapsulation_indication).unwrap();

        receiver.agent.receive(convergence_layer_indication.bundle).unwrap();
        receiver.drain();

        assert_eq!(receiver.user.count, 1);
        assert_eq!(receiver.user.payload(0), b"hello");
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
        );
        let mut receiver = DelayTolerantPayloadConditioningEntity::new(
            crate::function::delay_tolerant_payload_conditioning::test::endpoint_identifier(b"2.1"),
            &transmission_profiles,
            ACKNOWLEDGMENT_TRANSMISSION_PARAMETERS,
            receiver_state,
            crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::TestClock { seconds: 10 },
            TestElisionFunction { invocations: 0 },
        );

        let mut sender_recorder = Recorder::new();
        let mut receiver_recorder = Recorder::new();

        receiver.register_request(crate::service::delay_tolerant_payload_conditioning_service::register_request::RegisterRequest::new(5, 7, None)).unwrap();
        drain_entity(sender.send_request(crate::service::delay_tolerant_payload_conditioning_service::send_request::SendRequest::new(b"hello", 7, crate::function::delay_tolerant_payload_conditioning::test::endpoint_identifier(b"2.1"), TRANSPORT)), &mut sender_recorder);

        let data_protocol_data_unit = sender_recorder.bundle_protocol.application_data_units[0];
        let data_protocol_data_unit = &data_protocol_data_unit[..sender_recorder.bundle_protocol.application_data_unit_lengths[0]];

        drain_entity(receiver.bundle_delivery_indication(bundle_delivery_indication(b"1.1", 10, data_protocol_data_unit)), &mut receiver_recorder);

        assert_eq!(receiver_recorder.user.count, 1);
        assert_eq!(receiver_recorder.user.user_applications[0], 5);
        assert_eq!(receiver_recorder.user.item(0), b"hello");
        assert!(sender.state.outbound_data_protocol_data_units.iter().any(|outbound| outbound.in_use));

        let acknowledgment_protocol_data_unit = receiver_recorder.bundle_protocol.application_data_unit(0);

        drain_entity(sender.bundle_delivery_indication(bundle_delivery_indication(b"2.1", 10, acknowledgment_protocol_data_unit)), &mut sender_recorder);

        assert!(sender.state.outbound_data_protocol_data_units.iter().all(|outbound| !outbound.in_use));

        sender.clock.seconds = 100;

        drain_entity(sender.expire_timers(), &mut sender_recorder);

        assert_eq!(sender_recorder.bundle_protocol.count, 1);
    }
}

#[cfg(all(test, feature = "async"))]
pub(crate) mod async_test {
    use core::future::pending;
    use core::future::ready;

    use ccsds_io_rs::alarm::Alarm;
    use ccsds_io_rs::deliver::Deliver;
    use ccsds_io_rs::error_type::ErrorType;
    use ccsds_io_rs::receive::Receive;

    use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
    use crate::service::bundle_protocol_agent::BundleProtocolAgentError;
    use crate::service::bundle_protocol_agent::BundleProtocolAgentInput;
    use crate::service::bundle_protocol_agent::ConvergenceLayerRequest;
    use crate::service::bundle_protocol_service::bundle_delivery_indication::BundleDeliveryIndication;
    use crate::service::bundle_protocol_service::local_bundle_identifier_indication::LocalBundleIdentifierIndication;
    use crate::service::bundle_protocol_service::send_request;
    use crate::service::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntityError;
    use crate::service::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntityInput;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::BundleProtocolRecorder;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::TestClock as EntityTestClock;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::UserRecorder as EntityUserRecorder;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::bundle_delivery_indication;
    use crate::service::delay_tolerant_payload_conditioning_service::UserApplicationIndication;
    use crate::service::delay_tolerant_payload_conditioning_service::fault_indication::FaultIndication;
    use crate::service::delay_tolerant_payload_conditioning_service::item_indication::ItemIndication;
    use crate::service::test::CAPACITY;
    use crate::service::test::Loopback;
    use crate::service::test::TestClock;
    use crate::service::test::UserRecorder;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum TestIoError {
        Rejected,
        Exhausted,
    }

    impl Alarm for TestClock {
        type Instant = DelayTolerantNetworkingTime;

        fn wait_until(&mut self, instant: DelayTolerantNetworkingTime) -> impl Future<Output = ()> {
            self.seconds = self.seconds.max(instant.seconds);

            ready(())
        }
    }

    impl Alarm for EntityTestClock {
        type Instant = DelayTolerantNetworkingTime;

        fn wait_until(&mut self, instant: DelayTolerantNetworkingTime) -> impl Future<Output = ()> {
            self.seconds = self.seconds.max(instant.seconds);

            ready(())
        }
    }

    pub(crate) struct ReceivedQueue {
        pub(crate) data_units: [Option<([u8; 512], usize)>; 4],
        pub(crate) failing: bool,
        pub(crate) pending_when_empty: bool,
    }

    impl ReceivedQueue {
        pub(crate) fn new() -> Self {
            Self {
                data_units: [None; 4],
                failing: false,
                pending_when_empty: true,
            }
        }

        pub(crate) fn push(&mut self, data_unit: &[u8]) {
            let mut buffer = [0u8; 512];

            buffer[..data_unit.len()].copy_from_slice(data_unit);

            let entry = self.data_units.iter_mut().find(|entry| entry.is_none()).unwrap();

            *entry = Some((buffer, data_unit.len()));
        }

        async fn take<'b>(&mut self, buffer: &'b mut [u8]) -> Result<&'b [u8], TestIoError> {
            if self.failing {
                return Err(TestIoError::Rejected);
            }

            match self.data_units.iter_mut().find_map(|entry| entry.take()) {
                Some((data_unit, length)) => {
                    buffer[..length].copy_from_slice(&data_unit[..length]);

                    let buffer: &'b [u8] = buffer;

                    Ok(&buffer[..length])
                },
                None if self.pending_when_empty => pending().await,
                None => Err(TestIoError::Exhausted),
            }
        }
    }

    pub(crate) struct TestConvergenceLayer {
        pub(crate) sent: Loopback,
        pub(crate) received: ReceivedQueue,
        pub(crate) capacity: usize,
    }

    impl TestConvergenceLayer {
        pub(crate) fn new() -> Self {
            Self {
                sent: Loopback::new(),
                received: ReceivedQueue::new(),
                capacity: CAPACITY,
            }
        }
    }

    impl ErrorType for TestConvergenceLayer {
        type Error = TestIoError;
    }

    impl<'a> Deliver<ConvergenceLayerRequest<'a, u8>> for TestConvergenceLayer {
        fn deliver(&mut self, convergence_layer_request: ConvergenceLayerRequest<'a, u8>) -> impl Future<Output = Result<(), TestIoError>> {
            if self.sent.count >= self.capacity {
                return ready(Err(TestIoError::Rejected));
            }

            self.sent.store(&convergence_layer_request);

            ready(Ok(()))
        }
    }

    impl Receive for TestConvergenceLayer {
        type Item<'b> = &'b [u8];

        async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<&'b [u8], TestIoError> {
            self.received.take(buffer).await
        }
    }

    pub(crate) struct TestApplication {
        pub(crate) bundles: UserRecorder,
        pub(crate) local_bundle_identifiers: [Option<LocalBundleIdentifierIndication>; CAPACITY],
        pub(crate) local_bundle_identifier_count: usize,
        pub(crate) failing: bool,
        pub(crate) provider_errors: usize,
    }

    impl TestApplication {
        pub(crate) fn new() -> Self {
            Self {
                bundles: UserRecorder::new(),
                local_bundle_identifiers: [None; CAPACITY],
                local_bundle_identifier_count: 0,
                failing: false,
                provider_errors: 0,
            }
        }
    }

    impl ErrorType for TestApplication {
        type Error = TestIoError;
    }

    impl<'a> Deliver<BundleDeliveryIndication<'a, &'a [u8]>> for TestApplication {
        fn deliver(&mut self, bundle_delivery_indication: BundleDeliveryIndication<'a, &'a [u8]>) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing {
                return ready(Err(TestIoError::Rejected));
            }

            self.bundles.record(&bundle_delivery_indication);

            ready(Ok(()))
        }
    }

    impl Deliver<LocalBundleIdentifierIndication> for TestApplication {
        fn deliver(&mut self, local_bundle_identifier_indication: LocalBundleIdentifierIndication) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing {
                return ready(Err(TestIoError::Rejected));
            }

            self.local_bundle_identifiers[self.local_bundle_identifier_count] = Some(local_bundle_identifier_indication);
            self.local_bundle_identifier_count += 1;

            ready(Ok(()))
        }
    }

    impl Deliver<BundleProtocolAgentError> for TestApplication {
        fn deliver(&mut self, _bundle_protocol_agent_error: BundleProtocolAgentError) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing {
                return ready(Err(TestIoError::Rejected));
            }

            self.provider_errors += 1;

            ready(Ok(()))
        }
    }

    pub(crate) struct TestBundleProtocolService {
        pub(crate) sent: BundleProtocolRecorder,
        pub(crate) received: ReceivedQueue,
        pub(crate) source: &'static [u8],
        pub(crate) time_of_delivery: u64,
        pub(crate) capacity: usize,
    }

    impl TestBundleProtocolService {
        pub(crate) fn new(source: &'static [u8], time_of_delivery: u64) -> Self {
            Self {
                sent: BundleProtocolRecorder::new(),
                received: ReceivedQueue::new(),
                source,
                time_of_delivery,
                capacity: CAPACITY,
            }
        }
    }

    impl ErrorType for TestBundleProtocolService {
        type Error = TestIoError;
    }

    impl<'a> Deliver<send_request::SendRequest<'a, &'a [u8]>> for TestBundleProtocolService {
        fn deliver(&mut self, send_request: send_request::SendRequest<'a, &'a [u8]>) -> impl Future<Output = Result<(), TestIoError>> {
            if self.sent.count >= self.capacity {
                return ready(Err(TestIoError::Rejected));
            }

            self.sent.record(&send_request);

            ready(Ok(()))
        }
    }

    impl Receive for TestBundleProtocolService {
        type Item<'b> = BundleDeliveryIndication<'b, &'b [u8]>;

        async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<BundleDeliveryIndication<'b, &'b [u8]>, TestIoError> {
            let source = self.source;
            let time_of_delivery = self.time_of_delivery;

            match self.received.take(buffer).await {
                Ok(application_data_unit) => Ok(bundle_delivery_indication(source, time_of_delivery, application_data_unit)),
                Err(test_io_error) => Err(test_io_error),
            }
        }
    }

    pub(crate) struct TestUserApplication {
        pub(crate) items: EntityUserRecorder,
        pub(crate) failing: bool,
        pub(crate) provider_errors: usize,
    }

    impl TestUserApplication {
        pub(crate) fn new() -> Self {
            Self {
                items: EntityUserRecorder::new(),
                failing: false,
                provider_errors: 0,
            }
        }
    }

    impl ErrorType for TestUserApplication {
        type Error = TestIoError;
    }

    impl<'a> Deliver<UserApplicationIndication<ItemIndication<'a, &'a [u8]>>> for TestUserApplication {
        fn deliver(&mut self, user_application_indication: UserApplicationIndication<ItemIndication<'a, &'a [u8]>>) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing {
                return ready(Err(TestIoError::Rejected));
            }

            self.items.record(&user_application_indication);

            ready(Ok(()))
        }
    }

    impl Deliver<FaultIndication> for TestUserApplication {
        fn deliver(&mut self, fault_indication: FaultIndication) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing {
                return ready(Err(TestIoError::Rejected));
            }

            self.items.fault = Some(fault_indication.fault_expression);

            ready(Ok(()))
        }
    }

    impl Deliver<DelayTolerantPayloadConditioningEntityError> for TestUserApplication {
        fn deliver(&mut self, _delay_tolerant_payload_conditioning_entity_error: DelayTolerantPayloadConditioningEntityError) -> impl Future<Output = Result<(), TestIoError>> {
            if self.failing {
                return ready(Err(TestIoError::Rejected));
            }

            self.provider_errors += 1;

            ready(Ok(()))
        }
    }

    pub(crate) struct TestInputs<Input> {
        pub(crate) inputs: [Option<Input>; 2],
        pub(crate) pending_when_empty: bool,
    }

    impl<Input> TestInputs<Input> {
        pub(crate) fn new(input: Option<Input>, pending_when_empty: bool) -> Self {
            Self {
                inputs: [input, None],
                pending_when_empty,
            }
        }

        async fn next(&mut self) -> Result<Input, TestIoError> {
            match self.inputs.iter_mut().find_map(|entry| entry.take()) {
                Some(input) => Ok(input),
                None if self.pending_when_empty => pending().await,
                None => Err(TestIoError::Exhausted),
            }
        }
    }

    impl<Input> ErrorType for TestInputs<Input> {
        type Error = TestIoError;
    }

    impl Receive for TestInputs<BundleProtocolAgentInput<'static, &'static [u8]>> {
        type Item<'b> = BundleProtocolAgentInput<'b, &'b [u8]>;

        async fn receive<'b>(&mut self, _buffer: &'b mut [u8]) -> Result<BundleProtocolAgentInput<'b, &'b [u8]>, TestIoError> {
            self.next().await
        }
    }

    impl Receive for TestInputs<DelayTolerantPayloadConditioningEntityInput<'static, &'static [u8]>> {
        type Item<'b> = DelayTolerantPayloadConditioningEntityInput<'b, &'b [u8]>;

        async fn receive<'b>(&mut self, _buffer: &'b mut [u8]) -> Result<DelayTolerantPayloadConditioningEntityInput<'b, &'b [u8]>, TestIoError> {
            self.next().await
        }
    }
}

#[cfg(all(test, feature = "async"))]
mod async_end_to_end {
    use ccsds_io_rs::test_support::block_on;

    use crate::function::delay_tolerant_payload_conditioning::test::TestElisionFunction;
    use crate::function::delay_tolerant_payload_conditioning::test::UNCONDITIONED;
    use crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state;
    use crate::function::delay_tolerant_payload_conditioning::test::endpoint_identifier;
    use crate::function::delay_tolerant_payload_conditioning::test::transmission_profiles;
    use crate::function::test::SINGLETON;
    use crate::function::test::forward_to;
    use crate::service::async_test::TestApplication;
    use crate::service::async_test::TestBundleProtocolService;
    use crate::service::async_test::TestConvergenceLayer;
    use crate::service::async_test::TestUserApplication;
    use crate::service::bundle_protocol_agent::async_bundle_protocol_agent::AsyncBundleProtocolAgent;
    use crate::service::delay_tolerant_payload_conditioning_entity::async_delay_tolerant_payload_conditioning_entity::AsyncDelayTolerantPayloadConditioningEntity;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntity;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::ACKNOWLEDGMENT_TRANSMISSION_PARAMETERS;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::test::TestClock;
    use crate::service::delay_tolerant_payload_conditioning_service::register_request::RegisterRequest;
    use crate::service::delay_tolerant_payload_conditioning_service::send_request::SendRequest;
    use crate::service::test::activate;
    use crate::service::test::agents;
    use crate::service::test::send_request;

    #[test]
    fn delivers_a_bundle_through_the_async_bundle_protocol_agents() {
        agents!(sender, receiver, forward_to(2));

        let mut async_sender = AsyncBundleProtocolAgent::new(sender.agent, TestConvergenceLayer::new(), TestApplication::new());
        let mut async_receiver = AsyncBundleProtocolAgent::new(receiver.agent, TestConvergenceLayer::new(), TestApplication::new());
        let mut buffer = [0u8; 512];

        assert!(block_on(async_sender.send_request(send_request(SINGLETON, 100, b"hello"))).is_ok());
        assert_eq!(block_on(async_receiver.change_registration_state_request(activate())), Ok(()));

        for index in 0..async_sender.lower().sent.count {
            let length = async_sender.lower().sent.lengths[index];

            async_receiver.lower_mut().received.push(&async_sender.lower().sent.bundles[index][..length]);

            assert_eq!(block_on(async_receiver.receive(&mut buffer)), Ok(()));
        }

        assert_eq!(async_receiver.user().bundles.count, 1);
        assert_eq!(async_receiver.user().bundles.payload(0), b"hello");
    }

    #[test]
    fn delivers_an_item_through_the_async_delay_tolerant_payload_conditioning_entities() {
        let transmission_profiles = transmission_profiles();

        delay_tolerant_payload_conditioning_state!(sender_state);
        delay_tolerant_payload_conditioning_state!(receiver_state);

        let sender = DelayTolerantPayloadConditioningEntity::new(endpoint_identifier(b"1.1"), &transmission_profiles, ACKNOWLEDGMENT_TRANSMISSION_PARAMETERS, sender_state, TestClock { seconds: 10 }, TestElisionFunction { invocations: 0 });
        let receiver = DelayTolerantPayloadConditioningEntity::new(endpoint_identifier(b"2.1"), &transmission_profiles, ACKNOWLEDGMENT_TRANSMISSION_PARAMETERS, receiver_state, TestClock { seconds: 10 }, TestElisionFunction { invocations: 0 });
        let mut async_sender = AsyncDelayTolerantPayloadConditioningEntity::new(sender, TestBundleProtocolService::new(b"2.1", 10), TestUserApplication::new());
        let mut async_receiver = AsyncDelayTolerantPayloadConditioningEntity::new(receiver, TestBundleProtocolService::new(b"1.1", 10), TestUserApplication::new());
        let mut buffer = [0u8; 64];

        assert_eq!(block_on(async_receiver.register_request(RegisterRequest::new(5, 7, None))), Ok(()));
        assert_eq!(block_on(async_sender.send_request(SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), UNCONDITIONED))), Ok(()));

        for index in 0..async_sender.lower().sent.count {
            async_receiver.lower_mut().received.push(async_sender.lower().sent.application_data_unit(index));

            assert_eq!(block_on(async_receiver.bundle_delivery_indication(&mut buffer)), Ok(()));
        }

        assert_eq!(async_receiver.user().items.count, 1);
        assert_eq!(async_receiver.user().items.user_applications[0], 5);
        assert_eq!(async_receiver.user().items.item(0), b"a");
    }
}
