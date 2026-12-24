//! Implements the Subnetwork Synchronisation Service traits with a subnetwork that answers TIME.request and issues EVENT.indication to each subscriber recorded in `EventSubscriptions`.

use ccsds_sss_rs::service::synchronization_service::EventSubscription;
use ccsds_sss_rs::service::synchronization_service::EventSubscriptionsError;
use ccsds_sss_rs::service::synchronization_service::StartStop;
use ccsds_sss_rs::service::synchronization_service::SynchronizationServiceParameters;
use ccsds_sss_rs::service::synchronization_service::event_subscriptions::EventSubscriptions;
use ccsds_sss_rs::service::synchronization_service::primitive::event_indication::EventIndication;
use ccsds_sss_rs::service::synchronization_service::primitive::event_request::EventRequest;
use ccsds_sss_rs::service::synchronization_service::primitive::time_indication::TimeIndication;
use ccsds_sss_rs::service::synchronization_service::primitive::time_request::TimeRequest;
use ccsds_sss_rs::service::synchronization_service::synchronization_service_provider::SynchronizationServiceProvider;
use ccsds_sss_rs::service::synchronization_service::synchronization_service_user::SynchronizationServiceUser;

const EVENT_SUBSCRIPTION_POOL_LENGTH: usize = 4;
const TIME: u64 = 0x0102_0304;
const EVENT_IDENTIFIER: u16 = 9;
const EVENT_DATA: u32 = 0x1234;

// The caller defines the type of each service parameter that the document leaves to the implementation.
struct Parameters;

impl SynchronizationServiceParameters for Parameters {
    type SynchronizationServiceAccessPointAddress = u8;
    type Time = u64;
    type EventIdentifier = u16;
    type EventTime = u64;
    type EventData = u32;
}

struct User {
    time: Option<u64>,
    event_indications: usize,
}

impl SynchronizationServiceUser<Parameters> for User {
    type Error = core::convert::Infallible;

    // TIME.indication
    fn time_indication(&mut self, time_indication: TimeIndication<Parameters>) -> Result<(), Self::Error> {
        println!("requesting_the_time_and_subscribing_to_an_event: TIME.indication address {:#04X}, Time {:#X}", time_indication.synchronization_service_access_point_address, time_indication.time);

        self.time = Some(time_indication.time);

        Ok(())
    }

    // EVENT.indication
    fn event_indication(&mut self, event_indication: EventIndication<Parameters>) -> Result<(), Self::Error> {
        println!("requesting_the_time_and_subscribing_to_an_event: EVENT.indication address {:#04X}, Event Identifier {}, Event Time {:#X}, Event Data {:#X}", event_indication.synchronization_service_access_point_address, event_indication.event_identifier, event_indication.event_time, event_indication.event_data);

        self.event_indications += 1;

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SubnetworkError {
    EventSubscriptionsError(EventSubscriptionsError),
}

// The protocol providing the service reads its time source and detects subnetwork events.
struct Subnetwork<'p, 'u> {
    time: u64,
    event_subscriptions: EventSubscriptions<'p, Parameters>,
    user: &'u mut User,
}

impl Subnetwork<'_, '_> {
    // Issue EVENT.indication to each subscriber of the event.
    fn signal_event(&mut self, event_identifier: u16, event_data: u32) -> Result<(), core::convert::Infallible> {
        let mut event_notification = self.event_subscriptions.notify_event(event_identifier, self.time, event_data);

        while let Some(event_indication) = event_notification.poll() {
            if let Err(user_error) = self.user.event_indication(event_indication) {
                return Err(user_error);
            }
        }

        Ok(())
    }
}

impl SynchronizationServiceProvider<Parameters> for Subnetwork<'_, '_> {
    type Error = SubnetworkError;

    // TIME.request
    fn time_request(&mut self, time_request: &TimeRequest<Parameters>) -> Result<(), Self::Error> {
        let time_indication = TimeIndication { synchronization_service_access_point_address: time_request.synchronization_service_access_point_address, time: self.time };

        match self.user.time_indication(time_indication) {
            Ok(()) => Ok(()),
            Err(user_error) => match user_error {},
        }
    }

    // EVENT.request
    fn event_request(&mut self, event_request: &EventRequest<Parameters>) -> Result<(), Self::Error> {
        match self.event_subscriptions.event_request(event_request) {
            Ok(()) => Ok(()),
            Err(event_subscriptions_error) => Err(SubnetworkError::EventSubscriptionsError(event_subscriptions_error)),
        }
    }
}

fn run() -> Result<(), &'static str> {
    // The subscriptions are held in a caller-supplied pool.
    let mut event_subscription_pool: [Option<EventSubscription<Parameters>>; EVENT_SUBSCRIPTION_POOL_LENGTH] = [const { None }; EVENT_SUBSCRIPTION_POOL_LENGTH];
    let mut user = User { time: None, event_indications: 0 };
    let mut subnetwork = Subnetwork { time: TIME, event_subscriptions: EventSubscriptions::new(&mut event_subscription_pool), user: &mut user };

    // TIME.request
    if subnetwork.time_request(&TimeRequest { synchronization_service_access_point_address: 0x01 }).is_err() {
        return Err("time request failed");
    }

    // EVENT.request starts a subscription for each address.
    for synchronization_service_access_point_address in [0x01, 0x02, 0x03] {
        if subnetwork.event_request(&EventRequest { synchronization_service_access_point_address, event_identifier: EVENT_IDENTIFIER, start_stop: StartStop::Start }).is_err() {
            return Err("event request start failed");
        }
    }

    // EVENT.request stops the subscription of address 0x03.
    if subnetwork.event_request(&EventRequest { synchronization_service_access_point_address: 0x03, event_identifier: EVENT_IDENTIFIER, start_stop: StartStop::Stop }).is_err() {
        return Err("event request stop failed");
    }

    if subnetwork.signal_event(EVENT_IDENTIFIER, EVENT_DATA).is_err() {
        return Err("signal event failed");
    }

    if user.time != Some(TIME) {
        return Err("unexpected time");
    }

    if user.event_indications != 2 {
        return Err("unexpected number of event indications");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("requesting_the_time_and_subscribing_to_an_event: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("requesting_the_time_and_subscribing_to_an_event: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
