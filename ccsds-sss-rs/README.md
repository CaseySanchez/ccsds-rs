# ccsds-sss-rs

Implements the [CCSDS 853.0-M-1 Spacecraft Onboard Interface Services - Subnetwork Synchronisation Service](https://ccsds.org/publications/magentabooks/entry/3298/) standard.

## Dependencies

None. CCSDS 853.0-M-1 contains no normative references (1.7).

## Modules

| Name | Description |
| --- | --- |
| [service](./src/service/) | Implements the TIME.request, TIME.indication, EVENT.request, and EVENT.indication primitives (3.2) and the provider and user traits of the Subnetwork Synchronisation Service. |

## Examples

The service is a pair of traits. The protocol providing the service implements `SynchronizationServiceProvider`, and the user implements `SynchronizationServiceUser`. `EventSubscriptions` records the subscriptions that EVENT.request starts and stops (3.2.4.4) in a caller-supplied pool. The caller defines the type of each service parameter that the document leaves to the implementation.

### Requesting the Time and Subscribing to an Event

```rust
use ccsds_sss_rs::service::synchronization_service::EventSubscription;
use ccsds_sss_rs::service::synchronization_service::StartStop;
use ccsds_sss_rs::service::synchronization_service::SynchronizationServiceParameters;
use ccsds_sss_rs::service::synchronization_service::event_subscriptions::EventSubscriptions;
use ccsds_sss_rs::service::synchronization_service::primitive::event_indication::EventIndication;
use ccsds_sss_rs::service::synchronization_service::primitive::event_request::EventRequest;
use ccsds_sss_rs::service::synchronization_service::primitive::time_indication::TimeIndication;
use ccsds_sss_rs::service::synchronization_service::primitive::time_request::TimeRequest;
use ccsds_sss_rs::service::synchronization_service::synchronization_service_provider::SynchronizationServiceProvider;
use ccsds_sss_rs::service::synchronization_service::synchronization_service_user::SynchronizationServiceUser;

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
    type Error = ();

    // TIME.indication
    fn time_indication(&mut self, time_indication: TimeIndication<Parameters>) -> Result<(), Self::Error> {
        self.time = Some(time_indication.time);

        Ok(())
    }

    // EVENT.indication
    fn event_indication(&mut self, _event_indication: EventIndication<Parameters>) -> Result<(), Self::Error> {
        self.event_indications += 1;

        Ok(())
    }
}

// The protocol providing the service reads its time source and detects subnetwork events.
struct Subnetwork<'p, 'u> {
    time: u64,
    event_subscriptions: EventSubscriptions<'p, Parameters>,
    user: &'u mut User,
}

impl Subnetwork<'_, '_> {
    // Issue EVENT.indication to each subscriber of the event.
    fn signal_event(&mut self, event_identifier: u16, event_data: u32) -> Result<(), ()> {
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
    type Error = ();

    // TIME.request
    fn time_request(&mut self, time_request: &TimeRequest<Parameters>) -> Result<(), Self::Error> {
        self.user.time_indication(TimeIndication { synchronization_service_access_point_address: time_request.synchronization_service_access_point_address, time: self.time })
    }

    // EVENT.request
    fn event_request(&mut self, event_request: &EventRequest<Parameters>) -> Result<(), Self::Error> {
        match self.event_subscriptions.event_request(event_request) {
            Ok(()) => Ok(()),
            Err(_event_subscriptions_error) => Err(()),
        }
    }
}

let mut pool: [Option<EventSubscription<Parameters>>; 4] = [const { None }; 4];
let mut user = User { time: None, event_indications: 0 };
let mut subnetwork = Subnetwork { time: 0x0102_0304, event_subscriptions: EventSubscriptions::new(&mut pool), user: &mut user };

assert_eq!(subnetwork.time_request(&TimeRequest { synchronization_service_access_point_address: 0x01 }), Ok(()));

for synchronization_service_access_point_address in [0x01, 0x02] {
    assert_eq!(subnetwork.event_request(&EventRequest { synchronization_service_access_point_address, event_identifier: 9, start_stop: StartStop::Start }), Ok(()));
}

assert_eq!(subnetwork.signal_event(9, 0x1234), Ok(()));
assert_eq!(user.time, Some(0x0102_0304));
assert_eq!(user.event_indications, 2);
```
