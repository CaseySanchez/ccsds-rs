//! Transfers data units through the `ccsds-epp-rs` async wrappers over a tokio byte stream, framed by `EncapsulationPacketFraming` and adapted through `embedded-io-adapters`, on a tokio current-thread runtime.

use ccsds_epp_rs::function::ServiceAccessPoint;
use ccsds_epp_rs::function::de_encapsulation_function::de_encapsulation_function::DeEncapsulationFunction;
use ccsds_epp_rs::function::encapsulation_function::encapsulation_function::EncapsulationFunction;
use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::encapsulation_packet_framing::EncapsulationPacketFraming;
use ccsds_epp_rs::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
use ccsds_epp_rs::service::encapsulation_service::encapsulation_request::EncapsulationRequest;
use ccsds_epp_rs::service::receiving_end::async_receiving_end::AsyncReceivingEnd;
use ccsds_epp_rs::service::receiving_end::receiving_end::ReceivingEnd;
use ccsds_epp_rs::service::sending_end::async_sending_end::AsyncSendingEnd;
use ccsds_epp_rs::service::sending_end::sending_end::SendingEnd;
use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::error_type::ErrorType;
use ccsds_io_rs::receive::Receive;
use ccsds_io_rs::stream::deliver::StreamDeliver;
use ccsds_io_rs::stream::receive::StreamReceive;
use embedded_io_adapters::tokio_1::FromTokio;
use tokio::io::DuplexStream;

const ENCAPSULATION_PACKET_BUFFER_LENGTH: usize = 64;
const MINIMUM_DATA_UNIT_LENGTH: u64 = 1;
const MAXIMUM_DATA_UNIT_LENGTH: u64 = 32;
const STREAM_BUFFER_LENGTH: usize = 16;
const SPACE_DATA_LINK_PROTOCOL_CHANNEL: u16 = 0x2A;
const ENCAPSULATION_PROTOCOL_IDENTIFIER: u8 = 0b010;
const SERVICE_ACCESS_POINTS: [ServiceAccessPoint<u16>; 1] = [ServiceAccessPoint {
    space_data_link_protocol_channel: SPACE_DATA_LINK_PROTOCOL_CHANNEL,
    encapsulation_protocol_identifier: ENCAPSULATION_PROTOCOL_IDENTIFIER,
    encapsulation_protocol_identifier_extension: None,
}];
const DATA_UNITS: [&[u8]; 3] = [&[0xDE, 0xAD], &[0xBE, 0xEF, 0x01], &[0xCA, 0xFE, 0x02, 0x03]];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SpaceDataLinkProtocolChannelLinkError<IoError> {
    Io(IoError),
    UnknownSpaceDataLinkProtocolChannel,
}

/// Carries the Encapsulation Packets of one space data link protocol channel over a lower layer that carries octets alone.
struct SpaceDataLinkProtocolChannelLink<Lower> {
    lower: Lower,
    space_data_link_protocol_channel: u16,
}

impl<Lower: ErrorType> ErrorType for SpaceDataLinkProtocolChannelLink<Lower> {
    type Error = SpaceDataLinkProtocolChannelLinkError<Lower::Error>;
}

impl<'a, Lower: for<'r> Deliver<&'r [u8]>> Deliver<(&'a [u8], &'a u16)> for SpaceDataLinkProtocolChannelLink<Lower> {
    async fn deliver(&mut self, primitive: (&'a [u8], &'a u16)) -> Result<(), Self::Error> {
        let (encapsulation_packet, space_data_link_protocol_channel) = primitive;

        if *space_data_link_protocol_channel != self.space_data_link_protocol_channel {
            return Err(SpaceDataLinkProtocolChannelLinkError::UnknownSpaceDataLinkProtocolChannel);
        }

        match self.lower.deliver(encapsulation_packet).await {
            Ok(()) => Ok(()),
            Err(error) => Err(SpaceDataLinkProtocolChannelLinkError::Io(error)),
        }
    }
}

impl<Lower: for<'r> Receive<Item<'r> = &'r mut [u8]>> Receive for SpaceDataLinkProtocolChannelLink<Lower> {
    type Item<'b> = (&'b [u8], u16);

    async fn receive<'b>(&mut self, buffer: &'b mut [u8]) -> Result<Self::Item<'b>, Self::Error> {
        match self.lower.receive(buffer).await {
            Ok(encapsulation_packet) => Ok((encapsulation_packet, self.space_data_link_protocol_channel)),
            Err(error) => Err(SpaceDataLinkProtocolChannelLinkError::Io(error)),
        }
    }
}

async fn send(stream: DuplexStream) -> Result<(), &'static str> {
    let encapsulation_function = match EncapsulationFunction::new(LengthOfLength::OneOctet, MINIMUM_DATA_UNIT_LENGTH, MAXIMUM_DATA_UNIT_LENGTH, &[ENCAPSULATION_PROTOCOL_IDENTIFIER], &[]) {
        Ok(encapsulation_function) => encapsulation_function,
        Err(_) => return Err("invalid encapsulation function"),
    };

    let space_data_link_protocol_channel_link = SpaceDataLinkProtocolChannelLink { lower: StreamDeliver::new(FromTokio::new(stream)), space_data_link_protocol_channel: SPACE_DATA_LINK_PROTOCOL_CHANNEL };
    let mut async_sending_end = AsyncSendingEnd::new(SendingEnd::new(encapsulation_function), space_data_link_protocol_channel_link);
    let mut buffer = [0u8; ENCAPSULATION_PACKET_BUFFER_LENGTH];

    for data_unit in DATA_UNITS {
        let encapsulation_request = match EncapsulationRequest::new(data_unit, SPACE_DATA_LINK_PROTOCOL_CHANNEL, ENCAPSULATION_PROTOCOL_IDENTIFIER, None, None) {
            Ok(encapsulation_request) => encapsulation_request,
            Err(_) => return Err("invalid encapsulation request"),
        };

        if async_sending_end.encapsulation_request(&encapsulation_request, &mut buffer).await.is_err() {
            return Err("encapsulation request failed");
        }
    }

    Ok(())
}

async fn receive(stream: DuplexStream) -> Result<(), &'static str> {
    let receiving_end = ReceivingEnd::new(DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS));
    let stream_receive = match StreamReceive::<_, _, ENCAPSULATION_PACKET_BUFFER_LENGTH>::new(FromTokio::new(stream), EncapsulationPacketFraming) {
        Ok(stream_receive) => stream_receive,
        Err(_) => return Err("invalid stream buffer length"),
    };

    let space_data_link_protocol_channel_link = SpaceDataLinkProtocolChannelLink { lower: stream_receive, space_data_link_protocol_channel: SPACE_DATA_LINK_PROTOCOL_CHANNEL };
    let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, space_data_link_protocol_channel_link);
    let mut buffer = [0u8; ENCAPSULATION_PACKET_BUFFER_LENGTH];

    for data_unit in DATA_UNITS {
        match async_receiving_end.receive(&mut buffer).await {
            Ok(Some(encapsulation_indication)) if encapsulation_indication.data_unit == data_unit => {
                println!("encapsulation_packet_stream_tokio: ENCAPSULATION.indication {:02X?}, channel {:#04X}, Encapsulation Protocol ID {}", encapsulation_indication.data_unit, encapsulation_indication.space_data_link_protocol_channel, encapsulation_indication.encapsulation_protocol_identifier);
            },
            Ok(_) => return Err("unexpected indication"),
            Err(_) => return Err("receive failed"),
        }
    }

    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let (sending_stream, receiving_stream) = tokio::io::duplex(STREAM_BUFFER_LENGTH);

    let passed = match tokio::join!(send(sending_stream), receive(receiving_stream)) {
        (Ok(()), Ok(())) => true,
        (send_result, receive_result) => {
            println!("encapsulation_packet_stream_tokio: FAILED: send {send_result:?}, receive {receive_result:?}");

            false
        },
    };

    if passed {
        println!("encapsulation_packet_stream_tokio: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
