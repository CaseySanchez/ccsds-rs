# ccsds-sps-rs

Implements the [CCSDS 851.0-M-1 Spacecraft Onboard Interface Services - Subnetwork Packet Service](https://ccsds.org/publications/magentabooks/entry/3296/) standard.

## Dependencies

None. CCSDS 851.0-M-1 contains no normative references (1.7).

## Modules

| Name | Description |
| --- | --- |
| [service](./src/service/) | Implements the PACKET_SEND.request, PACKET_RECEIVE.indication, and PACKET_FAILURE.indication primitives (3.2) and the provider and user traits of the Subnetwork Packet Service. |
| [service_data_unit](./src/service_data_unit/) | Implements the Data parameter (3.1.2). |

## Examples

The service is a pair of traits. The protocol providing the service implements `PacketServiceProvider`, and the user implements `PacketServiceUser`. `PacketSendRequest::validate_maximum_transmission_unit` checks the size of the Data against the MTU of the subnetwork (3.1.5.2).

### Sending and Receiving Data

```rust
use ccsds_sps_rs::service::packet_service::PacketServiceError;
use ccsds_sps_rs::service::packet_service::ServiceClass;
use ccsds_sps_rs::service::packet_service::packet_service_provider::PacketServiceProvider;
use ccsds_sps_rs::service::packet_service::packet_service_user::PacketServiceUser;
use ccsds_sps_rs::service::packet_service::primitive::packet_failure_indication::PacketFailureIndication;
use ccsds_sps_rs::service::packet_service::primitive::packet_receive_indication::PacketReceiveIndication;
use ccsds_sps_rs::service::packet_service::primitive::packet_send_request::PacketSendRequest;

struct User {
    data: [u8; 4],
}

impl PacketServiceUser<u8> for User {
    type Error = ();

    // PACKET_RECEIVE.indication
    fn packet_receive_indication<Channel, Data: AsRef<[u8]>>(&mut self, packet_receive_indication: PacketReceiveIndication<u8, Channel, Data>) -> Result<(), Self::Error> {
        self.data.copy_from_slice(packet_receive_indication.data.as_ref());

        Ok(())
    }

    // PACKET_FAILURE.indication
    fn packet_failure_indication<FailureMetadata>(&mut self, _packet_failure_indication: PacketFailureIndication<u8, FailureMetadata>) -> Result<(), Self::Error> {
        Err(())
    }
}

// The protocol providing the service. This one loops each packet back to the user.
struct Subnetwork<'u> {
    maximum_transmission_unit: usize,
    user: &'u mut User,
}

impl PacketServiceProvider<u8> for Subnetwork<'_> {
    type Error = PacketServiceError;

    // PACKET_SEND.request
    fn packet_send_request<Priority, Channel, Data: AsRef<[u8]>>(&mut self, packet_send_request: &PacketSendRequest<u8, Priority, Channel, Data>) -> Result<(), Self::Error> {
        if let Err(packet_service_error) = packet_send_request.validate_maximum_transmission_unit(self.maximum_transmission_unit) {
            return Err(packet_service_error);
        }

        let packet_receive_indication = match PacketReceiveIndication::<u8, Channel, &[u8]>::new(packet_send_request.packet_source_service_access_point_address, packet_send_request.packet_destination_service_access_point_address, packet_send_request.service_class, None, packet_send_request.data.as_ref()) {
            Ok(packet_receive_indication) => packet_receive_indication,
            Err(packet_service_error) => return Err(packet_service_error),
        };

        // A user error is the user's own; this example ignores it.
        let _ = self.user.packet_receive_indication(packet_receive_indication);

        Ok(())
    }
}

let mut user = User { data: [0; 4] };
let mut subnetwork = Subnetwork { maximum_transmission_unit: 8, user: &mut user };
let data = [0xDE, 0xAD, 0xBE, 0xEF];

let packet_send_request = match PacketSendRequest::new(0x01u8, 0x02u8, Some(ServiceClass::Reserved), Some(0u8), Some(7u8), data.as_slice()) {
    Ok(packet_send_request) => packet_send_request,
    Err(packet_service_error) => panic!("invalid packet send request: {:?}", packet_service_error),
};

assert_eq!(subnetwork.packet_send_request(&packet_send_request), Ok(()));
assert_eq!(user.data, data);
```
