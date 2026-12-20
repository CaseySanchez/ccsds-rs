pub mod encapsulation_service;
pub mod sending_end;
pub mod receiving_end;

#[cfg(test)]
mod test {
    use crate::function::ServiceAccessPoint;
    use crate::function::de_encapsulation_function::de_encapsulation_function::DeEncapsulationFunction;
    use crate::function::encapsulation_function::encapsulation_function::EncapsulationFunction;
    use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
    use crate::service::encapsulation_service::encapsulation_request::EncapsulationRequest;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;
    use crate::service::sending_end::sending_end::SendingEnd;

    pub(crate) const SPACE_DATA_LINK_PROTOCOL_CHANNEL: u16 = 0x2A;
    pub(crate) const VALID_ENCAPSULATION_PROTOCOL_IDENTIFIERS: [u8; 2] = [0b010, 0b110];
    pub(crate) const VALID_EXTENDED_ENCAPSULATION_PROTOCOL_IDENTIFIERS: [u8; 1] = [0b0011];

    pub(crate) const SERVICE_ACCESS_POINTS: [ServiceAccessPoint<u16>; 2] = [
        ServiceAccessPoint {
            space_data_link_protocol_channel: SPACE_DATA_LINK_PROTOCOL_CHANNEL,
            encapsulation_protocol_identifier: 0b010,
            encapsulation_protocol_identifier_extension: None,
        },
        ServiceAccessPoint {
            space_data_link_protocol_channel: SPACE_DATA_LINK_PROTOCOL_CHANNEL,
            encapsulation_protocol_identifier: 0b110,
            encapsulation_protocol_identifier_extension: Some(0b0011),
        },
    ];

    pub(crate) fn encapsulation_function(length_of_length: LengthOfLength) -> EncapsulationFunction<'static> {
        match EncapsulationFunction::new(length_of_length, 1, 32, &VALID_ENCAPSULATION_PROTOCOL_IDENTIFIERS, &VALID_EXTENDED_ENCAPSULATION_PROTOCOL_IDENTIFIERS) {
            Ok(encapsulation_function) => encapsulation_function,
            Err(encapsulation_function_error) => panic!("invalid encapsulation function: {:?}", encapsulation_function_error),
        }
    }

    pub(crate) fn encapsulation_request(data_unit: &[u8], encapsulation_protocol_identifier: u8, encapsulation_protocol_identifier_extension: Option<u8>) -> EncapsulationRequest<&[u8], u16> {
        match EncapsulationRequest::new(data_unit, SPACE_DATA_LINK_PROTOCOL_CHANNEL, encapsulation_protocol_identifier, encapsulation_protocol_identifier_extension, None) {
            Ok(encapsulation_request) => encapsulation_request,
            Err(encapsulation_service_error) => panic!("invalid encapsulation request: {:?}", encapsulation_service_error),
        }
    }

    fn transfers_data_unit(length_of_length: LengthOfLength, encapsulation_protocol_identifier: u8, encapsulation_protocol_identifier_extension: Option<u8>) {
        let sending_end = SendingEnd::new(encapsulation_function(length_of_length));
        let receiving_end = ReceivingEnd::new(DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS));
        let data_unit = [0xDE, 0xAD, 0xBE, 0xEF];
        let mut buffer = [0u8; 64];

        let encapsulation_request = encapsulation_request(&data_unit, encapsulation_protocol_identifier, encapsulation_protocol_identifier_extension);

        let encapsulation_packet = match sending_end.encapsulation_request(&encapsulation_request, &mut buffer) {
            Ok(encapsulation_packet) => encapsulation_packet,
            Err(sending_end_error) => panic!("encapsulation request failed: {:?}", sending_end_error),
        };

        match receiving_end.receive(encapsulation_packet.buffer(), encapsulation_request.space_data_link_protocol_channel) {
            Ok(Some(encapsulation_indication)) => {
                assert_eq!(encapsulation_indication.data_unit, &data_unit);
                assert_eq!(encapsulation_indication.space_data_link_protocol_channel, SPACE_DATA_LINK_PROTOCOL_CHANNEL);
                assert_eq!(encapsulation_indication.encapsulation_protocol_identifier, encapsulation_protocol_identifier);
                assert_eq!(encapsulation_indication.encapsulation_protocol_identifier_extension, encapsulation_protocol_identifier_extension);
            },
            Ok(None) => panic!("missing encapsulation indication"),
            Err(receiving_end_error) => panic!("encapsulation packet reception failed: {:?}", receiving_end_error),
        }
    }

    #[test]
    fn transfers_data_unit_end_to_end() {
        transfers_data_unit(LengthOfLength::OneOctet, 0b010, None);
    }

    #[test]
    fn transfers_data_unit_with_encapsulation_protocol_identifier_extension_end_to_end() {
        transfers_data_unit(LengthOfLength::FourOctets, 0b110, Some(0b0011));
    }
}

#[cfg(all(test, feature = "async"))]
pub(crate) mod async_test {
    use core::future::ready;

    use ccsds_io_rs::deliver::Deliver;
    use ccsds_io_rs::error_type::ErrorType;
    use ccsds_io_rs::receive::Receive;

    const CAPACITY: usize = 4;
    const LENGTH: usize = 64;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum TestIoError {
        Rejected,
        Exhausted,
    }

    pub(crate) struct TestSpaceDataLinkProtocol {
        pub(crate) encapsulation_packets: [[u8; LENGTH]; CAPACITY],
        pub(crate) lengths: [usize; CAPACITY],
        pub(crate) space_data_link_protocol_channels: [u16; CAPACITY],
        pub(crate) count: usize,
        pub(crate) rejected: bool,
    }

    impl TestSpaceDataLinkProtocol {
        pub(crate) fn new() -> Self {
            Self { encapsulation_packets: [[0; LENGTH]; CAPACITY], lengths: [0; CAPACITY], space_data_link_protocol_channels: [0; CAPACITY], count: 0, rejected: false }
        }

        pub(crate) fn store(&mut self, encapsulation_packet: &[u8], space_data_link_protocol_channel: u16) {
            let encapsulation_packet_start = 0usize;
            let encapsulation_packet_end = encapsulation_packet.len();

            self.encapsulation_packets[self.count][encapsulation_packet_start..encapsulation_packet_end].copy_from_slice(encapsulation_packet);
            self.lengths[self.count] = encapsulation_packet_end;
            self.space_data_link_protocol_channels[self.count] = space_data_link_protocol_channel;
            self.count += 1;
        }

        pub(crate) fn take(&mut self) -> Self {
            core::mem::replace(self, Self::new())
        }

        pub(crate) fn encapsulation_packet(&self, index: usize) -> &[u8] {
            &self.encapsulation_packets[index][..self.lengths[index]]
        }
    }

    impl ErrorType for TestSpaceDataLinkProtocol {
        type Error = TestIoError;
    }

    impl<'a> Deliver<(&'a [u8], &'a u16)> for TestSpaceDataLinkProtocol {
        fn deliver(&mut self, (encapsulation_packet, space_data_link_protocol_channel): (&'a [u8], &'a u16)) -> impl Future<Output = Result<(), TestIoError>> {
            if self.rejected || self.count == CAPACITY {
                return ready(Err(TestIoError::Rejected));
            }

            self.store(encapsulation_packet, *space_data_link_protocol_channel);

            ready(Ok(()))
        }
    }

    impl Receive for TestSpaceDataLinkProtocol {
        type Item<'r> = (&'r [u8], u16);

        async fn receive<'r>(&mut self, buffer: &'r mut [u8]) -> Result<(&'r [u8], u16), TestIoError> {
            if self.rejected {
                return Err(TestIoError::Rejected);
            }

            if self.count == 0 {
                return Err(TestIoError::Exhausted);
            }

            let length = self.lengths[0];
            let space_data_link_protocol_channel = self.space_data_link_protocol_channels[0];
            let encapsulation_packet_start = 0usize;
            let encapsulation_packet_end = length;

            buffer[encapsulation_packet_start..encapsulation_packet_end].copy_from_slice(&self.encapsulation_packets[0][encapsulation_packet_start..encapsulation_packet_end]);

            self.encapsulation_packets.copy_within(1.., 0);
            self.lengths.copy_within(1.., 0);
            self.space_data_link_protocol_channels.copy_within(1.., 0);
            self.count -= 1;

            Ok((&buffer[encapsulation_packet_start..encapsulation_packet_end], space_data_link_protocol_channel))
        }
    }
}

#[cfg(all(test, feature = "async"))]
mod async_end_to_end {
    use ccsds_io_rs::test_support::block_on;

    use crate::function::de_encapsulation_function::de_encapsulation_function::DeEncapsulationFunction;
    use crate::protocol_data_unit::encapsulation_packet::packet_header::LengthOfLength;
    use crate::service::async_test::TestSpaceDataLinkProtocol;
    use crate::service::receiving_end::async_receiving_end::AsyncReceivingEnd;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;
    use crate::service::sending_end::async_sending_end::AsyncSendingEnd;
    use crate::service::sending_end::sending_end::SendingEnd;
    use crate::service::test::SERVICE_ACCESS_POINTS;
    use crate::service::test::SPACE_DATA_LINK_PROTOCOL_CHANNEL;
    use crate::service::test::encapsulation_function;
    use crate::service::test::encapsulation_request;

    #[test]
    fn transfers_data_units_through_the_async_ends() {
        let mut async_sending_end = AsyncSendingEnd::new(SendingEnd::new(encapsulation_function(LengthOfLength::FourOctets)), TestSpaceDataLinkProtocol::new());
        let mut buffer = [0u8; 64];

        if let Err(async_sending_end_error) = block_on(async_sending_end.encapsulation_request(&encapsulation_request(&[0xDE, 0xAD, 0xBE, 0xEF], 0b010, None), &mut buffer)) {
            panic!("encapsulation request failed: {:?}", async_sending_end_error);
        }

        if let Err(async_sending_end_error) = block_on(async_sending_end.encapsulation_request(&encapsulation_request(&[0xCA, 0xFE], 0b110, Some(0b0011)), &mut buffer)) {
            panic!("encapsulation request failed: {:?}", async_sending_end_error);
        }

        let mut async_receiving_end = AsyncReceivingEnd::new(ReceivingEnd::new(DeEncapsulationFunction::new(&SERVICE_ACCESS_POINTS)), async_sending_end.lower_mut().take());

        match block_on(async_receiving_end.receive(&mut buffer)) {
            Ok(Some(encapsulation_indication)) => {
                assert_eq!(encapsulation_indication.data_unit, &[0xDE, 0xAD, 0xBE, 0xEF]);
                assert_eq!(encapsulation_indication.space_data_link_protocol_channel, SPACE_DATA_LINK_PROTOCOL_CHANNEL);
                assert_eq!(encapsulation_indication.encapsulation_protocol_identifier, 0b010);
            },
            Ok(None) => panic!("missing encapsulation indication"),
            Err(async_receiving_end_error) => panic!("encapsulation packet reception failed: {:?}", async_receiving_end_error),
        }

        match block_on(async_receiving_end.receive(&mut buffer)) {
            Ok(Some(encapsulation_indication)) => {
                assert_eq!(encapsulation_indication.data_unit, &[0xCA, 0xFE]);
                assert_eq!(encapsulation_indication.encapsulation_protocol_identifier, 0b110);
                assert_eq!(encapsulation_indication.encapsulation_protocol_identifier_extension, Some(0b0011));
            },
            Ok(None) => panic!("missing encapsulation indication"),
            Err(async_receiving_end_error) => panic!("encapsulation packet reception failed: {:?}", async_receiving_end_error),
        }
    }
}
