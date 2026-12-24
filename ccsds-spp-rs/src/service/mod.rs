pub mod packet_service;
pub mod octet_string_service;
pub mod sending_end;
pub mod receiving_end;

#[cfg(test)]
pub(crate) mod test {
    use crate::function::ServiceAccessPoint;
    use crate::function::packet_assembly_function::packet_assembly_function::PacketAssemblyFunction;
    use crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
    use crate::function::packet_reception_function::packet_reception_function::PacketReceptionFunction;
    use crate::function::packet_transfer_function::packet_transfer_function::PacketTransferFunction;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketType;
    use crate::service::octet_string_service::DataLossIndicator;
    use crate::service::octet_string_service::SecondaryHeaderIndicator;
    use crate::service::octet_string_service::octet_string_request::OctetStringRequest;
    use crate::service::packet_service::packet_request::PacketRequest;
    use crate::service::receiving_end::Indication;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;
    use crate::service::sending_end::sending_end::SendingEnd;

    pub(crate) const SPACE_PACKET_BUFFER_LENGTH: usize = 64;

    pub(crate) const SERVICE_ACCESS_POINTS: [ServiceAccessPoint; 2] = [
        ServiceAccessPoint::PacketService { application_process_identifier: 0x123 },
        ServiceAccessPoint::OctetStringService { application_process_identifier: 0x124 },
    ];

    pub(crate) fn packet_assembly_functions() -> [PacketAssemblyFunction; 1] {
        match PacketAssemblyFunction::new(0x124, SPACE_PACKET_BUFFER_LENGTH, 0) {
            Ok(packet_assembly_function) => [packet_assembly_function],
            Err(packet_assembly_function_error) => panic!("invalid packet assembly function: {:?}", packet_assembly_function_error),
        }
    }

    pub(crate) fn packet_transfer_function(maximum_packet_length: usize) -> PacketTransferFunction {
        match PacketTransferFunction::new(maximum_packet_length) {
            Ok(packet_transfer_function) => packet_transfer_function,
            Err(packet_transfer_function_error) => panic!("invalid packet transfer function: {:?}", packet_transfer_function_error),
        }
    }

    pub(crate) fn packet_extraction_functions() -> [PacketExtractionFunction; 1] {
        match PacketExtractionFunction::new(0x124, true) {
            Ok(packet_extraction_function) => [packet_extraction_function],
            Err(packet_extraction_function_error) => panic!("invalid packet extraction function: {:?}", packet_extraction_function_error),
        }
    }

    pub(crate) fn octet_string_request(buffer: &[u8], application_process_identifier: u16) -> OctetStringRequest<&[u8]> {
        match OctetStringRequest::new(buffer, application_process_identifier, SecondaryHeaderIndicator::Absent, PacketType::Telemetry, None) {
            Ok(octet_string_request) => octet_string_request,
            Err(octet_string_service_error) => panic!("invalid octet string request: {:?}", octet_string_service_error),
        }
    }

    pub(crate) fn packet_request(buffer: &[u8], quality_of_service_requirement: Option<u8>) -> PacketRequest<&[u8], u8> {
        match PacketRequest::new(buffer, 0x123, quality_of_service_requirement) {
            Ok(packet_request) => packet_request,
            Err(packet_service_error) => panic!("invalid packet request: {:?}", packet_service_error),
        }
    }

    fn transfer_octet_string(sending_end: &mut SendingEnd<'_>, receiving_end: &mut ReceivingEnd<'_>, octet_string: &[u8]) -> Option<DataLossIndicator> {
        let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

        let space_packet = match sending_end.octet_string_request(&octet_string_request(octet_string, 0x124), &mut buffer) {
            Ok(space_packet) => space_packet,
            Err(sending_end_error) => panic!("octet string request failed: {:?}", sending_end_error),
        };

        match receiving_end.receive(space_packet.buffer()) {
            Ok(Indication::OctetStringIndication(octet_string_indication)) => {
                assert_eq!(octet_string_indication.octet_string, octet_string);
                assert_eq!(octet_string_indication.application_process_identifier, 0x124);

                octet_string_indication.data_loss_indicator
            },
            Ok(Indication::PacketIndication(_)) => panic!("unexpected packet indication"),
            Err(receiving_end_error) => panic!("packet reception failed: {:?}", receiving_end_error),
        }
    }

    #[test]
    fn transfers_octet_string_end_to_end() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut packet_extraction_functions = packet_extraction_functions();
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(SPACE_PACKET_BUFFER_LENGTH));
        let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);

        assert_eq!(transfer_octet_string(&mut sending_end, &mut receiving_end, &[0xDE, 0xAD, 0xBE, 0xEF]), Some(DataLossIndicator::NoDataLost));
    }

    #[test]
    fn transfers_space_packet_end_to_end() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut packet_extraction_functions = packet_extraction_functions();
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(SPACE_PACKET_BUFFER_LENGTH));
        let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let space_packet = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        let packet_request = match sending_end.packet_request(packet_request(&space_packet, Some(7))) {
            Ok(packet_request) => packet_request,
            Err(sending_end_error) => panic!("packet request failed: {:?}", sending_end_error),
        };

        assert_eq!(packet_request.quality_of_service_requirement, Some(7));

        match receiving_end.receive(packet_request.space_packet) {
            Ok(Indication::PacketIndication(packet_indication)) => {
                assert_eq!(packet_indication.space_packet, &space_packet);
                assert_eq!(packet_indication.application_process_identifier, 0x123);
            },
            Ok(Indication::OctetStringIndication(_)) => panic!("unexpected octet string indication"),
            Err(receiving_end_error) => panic!("packet reception failed: {:?}", receiving_end_error),
        }
    }

    #[test]
    fn detects_data_loss_end_to_end() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut packet_extraction_functions = packet_extraction_functions();
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(SPACE_PACKET_BUFFER_LENGTH));
        let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let octet_string = [0xAA];

        assert_eq!(transfer_octet_string(&mut sending_end, &mut receiving_end, &octet_string), Some(DataLossIndicator::NoDataLost));

        let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

        if let Err(sending_end_error) = sending_end.octet_string_request(&octet_string_request(&octet_string, 0x124), &mut buffer) {
            panic!("octet string request failed: {:?}", sending_end_error);
        }

        assert_eq!(transfer_octet_string(&mut sending_end, &mut receiving_end, &octet_string), Some(DataLossIndicator::DataLost));
    }

    #[cfg(feature = "async")]
    mod async_end_to_end {
        use ccsds_io_rs::stream::deliver::StreamDeliver;
        use ccsds_io_rs::stream::receive::StreamReceive;
        use ccsds_io_rs::test_support::RecordingDeliver;
        use ccsds_io_rs::test_support::ReplayReceive;
        use ccsds_io_rs::test_support::block_on;

        use crate::function::packet_reception_function::packet_reception_function::PacketReceptionFunction;
        use crate::protocol_data_unit::space_packet::space_packet_framing::SpacePacketFraming;
        use crate::service::octet_string_service::DataLossIndicator;
        use crate::service::receiving_end::Indication;
        use crate::service::receiving_end::async_receiving_end::AsyncReceivingEnd;
        use crate::service::receiving_end::receiving_end::ReceivingEnd;
        use crate::service::sending_end::async_sending_end::AsyncSendingEnd;
        use crate::service::sending_end::sending_end::SendingEnd;
        use crate::service::test::SERVICE_ACCESS_POINTS;
        use crate::service::test::SPACE_PACKET_BUFFER_LENGTH;
        use crate::service::test::octet_string_request;
        use crate::service::test::packet_assembly_functions;
        use crate::service::test::packet_extraction_functions;
        use crate::service::test::packet_request;
        use crate::service::test::packet_transfer_function;

        #[test]
        fn transfers_space_packets_end_to_end() {
            let mut packet_assembly_functions = packet_assembly_functions();
            let mut packet_extraction_functions = packet_extraction_functions();
            let sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(SPACE_PACKET_BUFFER_LENGTH));
            let mut async_sending_end = AsyncSendingEnd::new(sending_end, RecordingDeliver::<SPACE_PACKET_BUFFER_LENGTH, 2>::new());
            let octet_string = [0xDE, 0xAD, 0xBE, 0xEF];
            let space_packet = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xCA, 0xFE];
            let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

            if let Err(async_sending_end_error) = block_on(async_sending_end.octet_string_request(&octet_string_request(&octet_string, 0x124), &mut buffer)) {
                panic!("octet string request failed: {:?}", async_sending_end_error);
            }

            if let Err(async_sending_end_error) = block_on(async_sending_end.packet_request(packet_request(&space_packet, None))) {
                panic!("packet request failed: {:?}", async_sending_end_error);
            }

            let data_units: [&[u8]; 2] = match (async_sending_end.lower().data_unit(0), async_sending_end.lower().data_unit(1)) {
                (Some(first), Some(second)) => [first, second],
                _ => panic!("missing delivered space packets"),
            };

            let receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
            let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, ReplayReceive::new(&data_units));
            let mut receive_buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

            match block_on(async_receiving_end.receive(&mut receive_buffer)) {
                Ok(Indication::OctetStringIndication(octet_string_indication)) => {
                    assert_eq!(octet_string_indication.octet_string, &octet_string);
                    assert_eq!(octet_string_indication.application_process_identifier, 0x124);
                    assert_eq!(octet_string_indication.data_loss_indicator, Some(DataLossIndicator::NoDataLost));
                },
                Ok(Indication::PacketIndication(_)) => panic!("unexpected packet indication"),
                Err(async_receiving_end_error) => panic!("packet reception failed: {:?}", async_receiving_end_error),
            }

            match block_on(async_receiving_end.receive(&mut receive_buffer)) {
                Ok(Indication::PacketIndication(packet_indication)) => {
                    assert_eq!(packet_indication.space_packet, &space_packet);
                    assert_eq!(packet_indication.application_process_identifier, 0x123);
                },
                Ok(Indication::OctetStringIndication(_)) => panic!("unexpected octet string indication"),
                Err(async_receiving_end_error) => panic!("packet reception failed: {:?}", async_receiving_end_error),
            }
        }

        #[test]
        fn transfers_space_packets_through_stream_end_to_end() {
            let mut packet_assembly_functions = packet_assembly_functions();
            let mut packet_extraction_functions = packet_extraction_functions();
            let mut stream = [0u8; SPACE_PACKET_BUFFER_LENGTH];
            let octet_string = [0xDE, 0xAD, 0xBE, 0xEF];
            let space_packet = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xCA, 0xFE];
            let mut buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

            let stream_length = {
                let sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(SPACE_PACKET_BUFFER_LENGTH));
                let mut async_sending_end = AsyncSendingEnd::new(sending_end, StreamDeliver::new(&mut stream[..]));

                if let Err(async_sending_end_error) = block_on(async_sending_end.octet_string_request(&octet_string_request(&octet_string, 0x124), &mut buffer)) {
                    panic!("octet string request failed: {:?}", async_sending_end_error);
                }

                if let Err(async_sending_end_error) = block_on(async_sending_end.packet_request(packet_request(&space_packet, None))) {
                    panic!("packet request failed: {:?}", async_sending_end_error);
                }

                SPACE_PACKET_BUFFER_LENGTH - async_sending_end.lower().writer().len()
            };

            let stream_receive = match StreamReceive::<_, _, SPACE_PACKET_BUFFER_LENGTH>::new(&stream[..stream_length], SpacePacketFraming) {
                Ok(stream_receive) => stream_receive,
                Err(stream_receive_error) => panic!("invalid length: {:?}", stream_receive_error),
            };

            let receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
            let mut async_receiving_end = AsyncReceivingEnd::new(receiving_end, stream_receive);
            let mut receive_buffer = [0u8; SPACE_PACKET_BUFFER_LENGTH];

            match block_on(async_receiving_end.receive(&mut receive_buffer)) {
                Ok(Indication::OctetStringIndication(octet_string_indication)) => {
                    assert_eq!(octet_string_indication.octet_string, &octet_string);
                    assert_eq!(octet_string_indication.data_loss_indicator, Some(DataLossIndicator::NoDataLost));
                },
                Ok(Indication::PacketIndication(_)) => panic!("unexpected packet indication"),
                Err(async_receiving_end_error) => panic!("packet reception failed: {:?}", async_receiving_end_error),
            }

            match block_on(async_receiving_end.receive(&mut receive_buffer)) {
                Ok(Indication::PacketIndication(packet_indication)) => assert_eq!(packet_indication.space_packet, &space_packet),
                Ok(Indication::OctetStringIndication(_)) => panic!("unexpected octet string indication"),
                Err(async_receiving_end_error) => panic!("packet reception failed: {:?}", async_receiving_end_error),
            }
        }
    }
}
