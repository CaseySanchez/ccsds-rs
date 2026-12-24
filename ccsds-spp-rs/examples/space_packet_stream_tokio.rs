//! Transfers octet strings through the `ccsds-spp-rs` async wrappers over a tokio byte stream, framed by `SpacePacketFraming` and adapted through `embedded-io-adapters`, on a tokio current-thread runtime.

use ccsds_io_rs::stream::deliver::StreamDeliver;
use ccsds_io_rs::stream::receive::StreamReceive;
use ccsds_spp_rs::function::ServiceAccessPoint;
use ccsds_spp_rs::function::packet_assembly_function::packet_assembly_function::PacketAssemblyFunction;
use ccsds_spp_rs::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
use ccsds_spp_rs::function::packet_reception_function::packet_reception_function::PacketReceptionFunction;
use ccsds_spp_rs::function::packet_transfer_function::packet_transfer_function::PacketTransferFunction;
use ccsds_spp_rs::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketType;
use ccsds_spp_rs::protocol_data_unit::space_packet::space_packet_framing::SpacePacketFraming;
use ccsds_spp_rs::service::octet_string_service::SecondaryHeaderIndicator;
use ccsds_spp_rs::service::octet_string_service::octet_string_request::OctetStringRequest;
use ccsds_spp_rs::service::receiving_end::Indication;
use ccsds_spp_rs::service::receiving_end::async_receiving_end::AsyncReceivingEnd;
use ccsds_spp_rs::service::receiving_end::receiving_end::ReceivingEnd;
use ccsds_spp_rs::service::sending_end::async_sending_end::AsyncSendingEnd;
use ccsds_spp_rs::service::sending_end::sending_end::SendingEnd;
use embedded_io_adapters::tokio_1::FromTokio;
use tokio::io::DuplexStream;

const SPACE_PACKET_BUFFER_LENGTH: usize = 64;
const STREAM_BUFFER_LENGTH: usize = 16;
const APPLICATION_PROCESS_IDENTIFIER: u16 = 0x124;
const SERVICE_ACCESS_POINTS: [ServiceAccessPoint; 1] = [ServiceAccessPoint::OctetStringService { application_process_identifier: APPLICATION_PROCESS_IDENTIFIER }];
const OCTET_STRINGS: [&[u8]; 3] = [&[0xDE, 0xAD], &[0xBE, 0xEF, 0x01], &[0xCA, 0xFE, 0x02, 0x03]];

async fn send(stream: DuplexStream) -> Result<(), &'static str> {
    let mut packet_assembly_functions = match PacketAssemblyFunction::new(APPLICATION_PROCESS_IDENTIFIER, SPACE_PACKET_BUFFER_LENGTH, 0) {
        Ok(packet_assembly_function) => [packet_assembly_function],
        Err(_) => return Err("invalid packet assembly function"),
    };

    let packet_transfer_function = match PacketTransferFunction::new(SPACE_PACKET_BUFFER_LENGTH) {
        Ok(packet_transfer_function) => packet_transfer_function,
        Err(_) => return Err("invalid packet transfer function"),
    };

    let sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function);
    let mut async_sending_end = AsyncSendingEnd::new(sending_end, StreamDeliver::new(FromTokio::new(stream)));
    let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

    for octet_string in OCTET_STRINGS {
        let octet_string_request = match OctetStringRequest::new(octet_string, APPLICATION_PROCESS_IDENTIFIER, SecondaryHeaderIndicator::Absent, PacketType::Telemetry, None) {
            Ok(octet_string_request) => octet_string_request,
            Err(_) => return Err("invalid octet string request"),
        };

        if async_sending_end.octet_string_request(&octet_string_request, &mut buffer).await.is_err() {
            return Err("octet string request failed");
        }
    }

    Ok(())
}

async fn receive(stream: DuplexStream) -> Result<(), &'static str> {
    let mut packet_extraction_functions = match PacketExtractionFunction::new(APPLICATION_PROCESS_IDENTIFIER, true) {
        Ok(packet_extraction_function) => [packet_extraction_function],
        Err(_) => return Err("invalid packet extraction function"),
    };

    let receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
    let stream_receive = match StreamReceive::<_, _, SPACE_PACKET_BUFFER_LENGTH>::new(FromTokio::new(stream), SpacePacketFraming) {
        Ok(stream_receive) => stream_receive,
        Err(_) => return Err("invalid stream buffer length"),
    };

    let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, stream_receive);
    let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

    for octet_string in OCTET_STRINGS {
        match async_receiving_end.receive(&mut buffer).await {
            Ok(Indication::OctetStringIndication(octet_string_indication)) if octet_string_indication.octet_string == octet_string => {
                println!("space_packet_stream_tokio: OCTET_STRING.indication {:02X?}, {:?}", octet_string_indication.octet_string, octet_string_indication.data_loss_indicator);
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
            println!("space_packet_stream_tokio: FAILED: send {send_result:?}, receive {receive_result:?}");

            false
        },
    };

    if passed {
        println!("space_packet_stream_tokio: PASSED");
    }

    std::process::exit(if passed { 0 } else { 1 });
}
