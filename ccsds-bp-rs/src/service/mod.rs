pub mod bundle_protocol_agent;
pub mod bundle_protocol_service;

#[cfg(test)]
mod test {
    use core::convert::Infallible;
    use core::future::Future;
    use core::pin::pin;
    use core::task::Context;
    use core::task::Poll;
    use core::task::Waker;

    use ccsds_io_rs::sender::Sender;

    use crate::function::RouteDecision;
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
        count: usize,
    }

    impl TestConvergenceLayer {
        fn new() -> Self {
            Self {
                bundles: [[0; 512]; CAPACITY],
                lengths: [0; CAPACITY],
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
            self.count += 1;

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
}
