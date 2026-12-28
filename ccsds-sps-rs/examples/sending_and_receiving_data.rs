//! Implements the Subnetwork Packet Service traits with a subnetwork that loops each PACKET_SEND.request back to the user as a PACKET_RECEIVE.indication.

use ccsds_sps_rs::service::packet_service::PacketServiceError;
use ccsds_sps_rs::service::packet_service::PacketServiceParameters;
use ccsds_sps_rs::service::packet_service::ServiceClass;
use ccsds_sps_rs::service::packet_service::packet_service_provider::PacketServiceProvider;
use ccsds_sps_rs::service::packet_service::packet_service_user::PacketServiceUser;
use ccsds_sps_rs::service::packet_service::packet_failure_indication::PacketFailureIndication;
use ccsds_sps_rs::service::packet_service::packet_receive_indication::PacketReceiveIndication;
use ccsds_sps_rs::service::packet_service::packet_send_request::PacketSendRequest;

const MAXIMUM_TRANSMISSION_UNIT: usize = 8;
const PACKET_SOURCE_SERVICE_ACCESS_POINT_ADDRESS: u8 = 0x01;
const PACKET_DESTINATION_SERVICE_ACCESS_POINT_ADDRESS: u8 = 0x02;
const DATA: [u8; 4] = [0xDE, 0xAD, 0xBE, 0xEF];

struct Parameters;

impl PacketServiceParameters for Parameters {
    type ServiceAccessPointAddress = u8;
    type Channel = u8;
    type Priority = u8;
    type FailureMetadata = u8;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UserError {
    UnexpectedDataLength,
    PacketFailure,
}

struct User {
    packet_source_service_access_point_address: Option<u8>,
    data: [u8; 4],
}

impl PacketServiceUser<Parameters> for User {
    type Error = UserError;

    // PACKET_RECEIVE.indication
    fn packet_receive_indication<Data: AsRef<[u8]>>(&mut self, packet_receive_indication: PacketReceiveIndication<Parameters, Data>) -> Result<(), Self::Error> {
        println!("sending_and_receiving_data: PACKET_RECEIVE.indication source {:#04X}, destination {:#04X}, {:?}, Data {:02X?}", packet_receive_indication.packet_source_service_access_point_address, packet_receive_indication.packet_destination_service_access_point_address, packet_receive_indication.service_class, packet_receive_indication.data.as_ref());

        if packet_receive_indication.data.as_ref().len() != self.data.len() {
            return Err(UserError::UnexpectedDataLength);
        }

        self.packet_source_service_access_point_address = Some(packet_receive_indication.packet_source_service_access_point_address);
        self.data.copy_from_slice(packet_receive_indication.data.as_ref());

        Ok(())
    }

    // PACKET_FAILURE.indication
    fn packet_failure_indication(&mut self, packet_failure_indication: PacketFailureIndication<Parameters>) -> Result<(), Self::Error> {
        println!("sending_and_receiving_data: PACKET_FAILURE.indication source {:#04X}, destination {:#04X}, Failure Metadata {:#04X}", packet_failure_indication.packet_source_service_access_point_address, packet_failure_indication.packet_destination_service_access_point_address, packet_failure_indication.failure_metadata);

        Err(UserError::PacketFailure)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SubnetworkError {
    PacketServiceError(PacketServiceError),
    UserError(UserError),
}

// The protocol providing the service. This one loops each packet back to the user.
struct Subnetwork<'u> {
    maximum_transmission_unit: usize,
    user: &'u mut User,
}

impl PacketServiceProvider<Parameters> for Subnetwork<'_> {
    type Error = SubnetworkError;

    // PACKET_SEND.request
    fn packet_send_request<Data: AsRef<[u8]>>(&mut self, packet_send_request: &PacketSendRequest<Parameters, Data>) -> Result<(), Self::Error> {
        // CCSDS 851.0-M-1 3.1.5.2: the Data does not exceed the MTU of the subnetwork.
        if let Err(packet_service_error) = packet_send_request.validate_maximum_transmission_unit(self.maximum_transmission_unit) {
            return Err(SubnetworkError::PacketServiceError(packet_service_error));
        }

        let packet_receive_indication = match PacketReceiveIndication::<Parameters, &[u8]>::new(packet_send_request.packet_source_service_access_point_address, packet_send_request.packet_destination_service_access_point_address, packet_send_request.service_class, None, packet_send_request.data.as_ref()) {
            Ok(packet_receive_indication) => packet_receive_indication,
            Err(packet_service_error) => return Err(SubnetworkError::PacketServiceError(packet_service_error)),
        };

        match self.user.packet_receive_indication(packet_receive_indication) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(SubnetworkError::UserError(user_error)),
        }
    }
}

fn run() -> Result<(), &'static str> {
    let mut user = User { packet_source_service_access_point_address: None, data: [0; 4] };
    let mut subnetwork = Subnetwork { maximum_transmission_unit: MAXIMUM_TRANSMISSION_UNIT, user: &mut user };

    // PACKET_SEND.request
    let packet_send_request = match PacketSendRequest::new(PACKET_SOURCE_SERVICE_ACCESS_POINT_ADDRESS, PACKET_DESTINATION_SERVICE_ACCESS_POINT_ADDRESS, Some(ServiceClass::Reserved), Some(0), Some(7), DATA.as_slice()) {
        Ok(packet_send_request) => packet_send_request,
        Err(_) => return Err("invalid packet send request"),
    };

    println!("sending_and_receiving_data: PACKET_SEND.request source {:#04X}, destination {:#04X}, {:?}, Data {:02X?}", packet_send_request.packet_source_service_access_point_address, packet_send_request.packet_destination_service_access_point_address, packet_send_request.service_class, packet_send_request.data);

    if subnetwork.packet_send_request(&packet_send_request).is_err() {
        return Err("packet send request failed");
    }

    // Data larger than the MTU is rejected.
    let oversized_data = [0u8; MAXIMUM_TRANSMISSION_UNIT + 1];

    let oversized_packet_send_request = match PacketSendRequest::new(PACKET_SOURCE_SERVICE_ACCESS_POINT_ADDRESS, PACKET_DESTINATION_SERVICE_ACCESS_POINT_ADDRESS, Some(ServiceClass::BestEffort), None, None, oversized_data.as_slice()) {
        Ok(packet_send_request) => packet_send_request,
        Err(_) => return Err("invalid oversized packet send request"),
    };

    if subnetwork.packet_send_request(&oversized_packet_send_request) != Err(SubnetworkError::PacketServiceError(PacketServiceError::DataExceedsMaximumTransmissionUnit)) {
        return Err("oversized data was not rejected");
    }

    if user.packet_source_service_access_point_address != Some(PACKET_SOURCE_SERVICE_ACCESS_POINT_ADDRESS) {
        return Err("unexpected packet source service access point address");
    }

    if user.data != DATA {
        return Err("unexpected data");
    }

    Ok(())
}

fn main() {
    let passed = match run() {
        Ok(()) => true,
        Err(error) => {
            println!("sending_and_receiving_data: FAILED: {error}");

            false
        },
    };

    if passed {
        println!("sending_and_receiving_data: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
