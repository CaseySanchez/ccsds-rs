pub mod packet_service;
pub mod octet_string_service;
pub mod sending_end;
pub mod receiving_end;

#[cfg(test)]
pub(crate) mod test {
    use core::convert::Infallible;
    use core::future::Future;
    use core::pin::pin;
    use core::task::Context;
    use core::task::Poll;
    use core::task::Waker;

    use ccsds_io_rs::async_receiver::AsyncReceiver;
    use ccsds_io_rs::async_sender::AsyncSender;
    use ccsds_io_rs::sync_receiver::SyncReceiver;
    use ccsds_io_rs::sync_sender::SyncSender;

    use crate::function::ServiceAccessPoint;
    use crate::function::packet_assembly_function::packet_assembly_function::PacketAssemblyFunction;
    use crate::function::packet_extraction_function::packet_extraction_function::PacketExtractionFunction;
    use crate::function::packet_reception_function::packet_reception_function::PacketReceptionFunction;
    use crate::function::packet_transfer_function::packet_transfer_function::PacketTransferFunction;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketType;
    use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;
    use crate::service::octet_string_service::DataLossIndicator;
    use crate::service::octet_string_service::SecondaryHeaderIndicator;
    use crate::service::octet_string_service::octet_string_indication::OctetStringIndication;
    use crate::service::octet_string_service::octet_string_request::OctetStringRequest;
    use crate::service::packet_service::packet_indication::PacketIndication;
    use crate::service::packet_service::packet_request::PacketRequest;
    use crate::service::receiving_end::receiving_end::ReceivingEnd;
    use crate::service::sending_end::sending_end::SendingEnd;
    use crate::service_data_unit::octet_string::octet_string::OctetString;

    pub(crate) const LOOPBACK_LENGTH: usize = 64;

    pub(crate) struct Loopback {
        pub(crate) buffer: [u8; LOOPBACK_LENGTH],
        pub(crate) length: usize,
        pub(crate) quality_of_service_requirement: Option<u8>,
    }

    impl Loopback {
        pub(crate) fn new() -> Self {
            Self {
                buffer: [0u8; LOOPBACK_LENGTH],
                length: 0,
                quality_of_service_requirement: None,
            }
        }

        fn store(&mut self, buffer: &[u8]) {
            let stored_start = 0usize;
            let stored_end = stored_start + buffer.len();

            self.buffer[stored_start..stored_end].copy_from_slice(buffer);
            self.length = buffer.len();
        }

        fn load(&mut self, buffer: &mut [u8]) -> usize {
            let loaded_start = 0usize;
            let loaded_end = loaded_start + self.length;

            buffer[loaded_start..loaded_end].copy_from_slice(&self.buffer[loaded_start..loaded_end]);

            self.length
        }
    }

    impl<'p> SyncSender<SpacePacket<'p>> for Loopback {
        type Error = Infallible;

        fn send(&mut self, space_packet: &SpacePacket<'p>) -> Result<(), Self::Error> {
            self.store(space_packet.buffer);

            Ok(())
        }
    }

    impl<'p> AsyncSender<SpacePacket<'p>> for Loopback {
        type Error = Infallible;

        fn send(&mut self, space_packet: &SpacePacket<'p>) -> impl Future<Output = Result<(), Self::Error>> {
            self.store(space_packet.buffer);

            async { Ok(()) }
        }
    }

    impl<'p> SyncSender<PacketRequest<'p, u8>> for Loopback {
        type Error = Infallible;

        fn send(&mut self, packet_request: &PacketRequest<'p, u8>) -> Result<(), Self::Error> {
            self.store(packet_request.space_packet.buffer);
            self.quality_of_service_requirement = packet_request.quality_of_service_requirement;

            Ok(())
        }
    }

    impl<'p> AsyncSender<PacketRequest<'p, u8>> for Loopback {
        type Error = Infallible;

        fn send(&mut self, packet_request: &PacketRequest<'p, u8>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::<PacketRequest<'p, u8>>::send(self, packet_request);

            async move { result }
        }
    }

    impl SyncReceiver for Loopback {
        type Error = Infallible;

        fn receive(&mut self, buffer: &mut [u8]) -> Result<usize, Self::Error> {
            Ok(self.load(buffer))
        }
    }

    impl AsyncReceiver for Loopback {
        type Error = Infallible;

        fn receive(&mut self, buffer: &mut [u8]) -> impl Future<Output = Result<usize, Self::Error>> {
            let length = self.load(buffer);

            async move { Ok(length) }
        }
    }

    pub(crate) struct RecordingUser {
        pub(crate) buffer: [u8; LOOPBACK_LENGTH],
        pub(crate) length: usize,
        pub(crate) application_process_identifier: Option<u16>,
        pub(crate) data_loss_indicator: Option<DataLossIndicator>,
        pub(crate) packet_indications: usize,
        pub(crate) octet_string_indications: usize,
    }

    impl RecordingUser {
        pub(crate) fn new() -> Self {
            Self {
                buffer: [0u8; LOOPBACK_LENGTH],
                length: 0,
                application_process_identifier: None,
                data_loss_indicator: None,
                packet_indications: 0,
                octet_string_indications: 0,
            }
        }

        fn store(&mut self, buffer: &[u8], application_process_identifier: u16) {
            let stored_start = 0usize;
            let stored_end = stored_start + buffer.len();

            self.buffer[stored_start..stored_end].copy_from_slice(buffer);
            self.length = buffer.len();
            self.application_process_identifier = Some(application_process_identifier);
        }
    }

    impl<'a> SyncSender<PacketIndication<'a>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, packet_indication: &PacketIndication<'a>) -> Result<(), Self::Error> {
            self.store(packet_indication.space_packet.buffer, packet_indication.application_process_identifier);
            self.packet_indications += 1;

            Ok(())
        }
    }

    impl<'a> SyncSender<OctetStringIndication<'a>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, octet_string_indication: &OctetStringIndication<'a>) -> Result<(), Self::Error> {
            self.store(octet_string_indication.octet_string.buffer, octet_string_indication.application_process_identifier);
            self.data_loss_indicator = octet_string_indication.data_loss_indicator;
            self.octet_string_indications += 1;

            Ok(())
        }
    }

    impl<'a> AsyncSender<PacketIndication<'a>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, packet_indication: &PacketIndication<'a>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::<PacketIndication<'a>>::send(self, packet_indication);

            async move { result }
        }
    }

    impl<'a> AsyncSender<OctetStringIndication<'a>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, octet_string_indication: &OctetStringIndication<'a>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::<OctetStringIndication<'a>>::send(self, octet_string_indication);

            async move { result }
        }
    }

    pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        let mut context = Context::from_waker(Waker::noop());

        loop {
            if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
                return output;
            }
        }
    }

    pub(crate) const SERVICE_ACCESS_POINTS: [ServiceAccessPoint; 2] = [
        ServiceAccessPoint::PacketService { application_process_identifier: 0x123 },
        ServiceAccessPoint::OctetStringService { application_process_identifier: 0x124 },
    ];

    pub(crate) fn packet_assembly_functions() -> [PacketAssemblyFunction; 1] {
        match PacketAssemblyFunction::new(0x124, LOOPBACK_LENGTH, 0) {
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

    pub(crate) fn octet_string_request(buffer: &[u8], application_process_identifier: u16) -> OctetStringRequest<'_> {
        let octet_string = match OctetString::new(buffer) {
            Ok(octet_string) => octet_string,
            Err(octet_string_error) => panic!("invalid octet string: {:?}", octet_string_error),
        };

        match OctetStringRequest::new(octet_string, application_process_identifier, SecondaryHeaderIndicator::Absent, PacketType::Telemetry, None) {
            Ok(octet_string_request) => octet_string_request,
            Err(octet_string_service_error) => panic!("invalid octet string request: {:?}", octet_string_service_error),
        }
    }

    pub(crate) fn packet_request(buffer: &[u8], quality_of_service_requirement: Option<u8>) -> PacketRequest<'_, u8> {
        let space_packet = match SpacePacket::new(buffer) {
            Ok(space_packet) => space_packet,
            Err(space_packet_error) => panic!("invalid space packet: {:?}", space_packet_error),
        };

        match PacketRequest::new(space_packet, 0x123, quality_of_service_requirement) {
            Ok(packet_request) => packet_request,
            Err(packet_service_error) => panic!("invalid packet request: {:?}", packet_service_error),
        }
    }

    #[test]
    fn transfers_octet_string_end_to_end_synchronously() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut packet_extraction_functions = packet_extraction_functions();
        let mut assembly_buffer = [0u8; LOOPBACK_LENGTH];
        let mut reception_buffer = [0u8; LOOPBACK_LENGTH];
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(LOOPBACK_LENGTH), Loopback::new(), &mut assembly_buffer);
        let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let mut user = RecordingUser::new();
        let octet_string = [0xDE, 0xAD, 0xBE, 0xEF];

        if let Err(sending_end_error) = SyncSender::send(&mut sending_end, &octet_string_request(&octet_string, 0x124)) {
            panic!("octet string request failed: {:?}", sending_end_error);
        }

        if let Err(receiving_end_error) = receiving_end.receive_from_sync(&mut sending_end.sender, &mut reception_buffer, &mut user) {
            panic!("packet reception failed: {:?}", receiving_end_error);
        }

        assert_eq!(&user.buffer[..user.length], &octet_string);
        assert_eq!(user.application_process_identifier, Some(0x124));
        assert_eq!(user.data_loss_indicator, Some(DataLossIndicator::NoDataLost));
        assert_eq!(user.octet_string_indications, 1);
        assert_eq!(user.packet_indications, 0);
    }

    #[test]
    fn transfers_octet_string_end_to_end_asynchronously() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut packet_extraction_functions = packet_extraction_functions();
        let mut assembly_buffer = [0u8; LOOPBACK_LENGTH];
        let mut reception_buffer = [0u8; LOOPBACK_LENGTH];
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(LOOPBACK_LENGTH), Loopback::new(), &mut assembly_buffer);
        let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let mut user = RecordingUser::new();
        let octet_string = [0x01, 0x02, 0x03];

        if let Err(sending_end_error) = block_on(AsyncSender::send(&mut sending_end, &octet_string_request(&octet_string, 0x124))) {
            panic!("octet string request failed: {:?}", sending_end_error);
        }

        if let Err(receiving_end_error) = block_on(receiving_end.receive_from_async(&mut sending_end.sender, &mut reception_buffer, &mut user)) {
            panic!("packet reception failed: {:?}", receiving_end_error);
        }

        assert_eq!(&user.buffer[..user.length], &octet_string);
        assert_eq!(user.data_loss_indicator, Some(DataLossIndicator::NoDataLost));
    }

    #[test]
    fn transfers_space_packet_end_to_end_synchronously() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut packet_extraction_functions = packet_extraction_functions();
        let mut assembly_buffer = [0u8; LOOPBACK_LENGTH];
        let mut reception_buffer = [0u8; LOOPBACK_LENGTH];
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(LOOPBACK_LENGTH), Loopback::new(), &mut assembly_buffer);
        let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let mut user = RecordingUser::new();
        let space_packet = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        if let Err(sending_end_error) = SyncSender::send(&mut sending_end, &packet_request(&space_packet, Some(7))) {
            panic!("packet request failed: {:?}", sending_end_error);
        }

        if let Err(receiving_end_error) = receiving_end.receive_from_sync(&mut sending_end.sender, &mut reception_buffer, &mut user) {
            panic!("packet reception failed: {:?}", receiving_end_error);
        }

        assert_eq!(&user.buffer[..user.length], &space_packet);
        assert_eq!(user.application_process_identifier, Some(0x123));
        assert_eq!(user.packet_indications, 1);
        assert_eq!(user.octet_string_indications, 0);
    }

    #[test]
    fn transfers_space_packet_end_to_end_asynchronously() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut packet_extraction_functions = packet_extraction_functions();
        let mut assembly_buffer = [0u8; LOOPBACK_LENGTH];
        let mut reception_buffer = [0u8; LOOPBACK_LENGTH];
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(LOOPBACK_LENGTH), Loopback::new(), &mut assembly_buffer);
        let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let mut user = RecordingUser::new();
        let space_packet = [0x01, 0x23, 0xC0, 0x00, 0x00, 0x01, 0xDE, 0xAD];

        if let Err(sending_end_error) = block_on(AsyncSender::send(&mut sending_end, &packet_request(&space_packet, None))) {
            panic!("packet request failed: {:?}", sending_end_error);
        }

        if let Err(receiving_end_error) = block_on(receiving_end.receive_from_async(&mut sending_end.sender, &mut reception_buffer, &mut user)) {
            panic!("packet reception failed: {:?}", receiving_end_error);
        }

        assert_eq!(&user.buffer[..user.length], &space_packet);
        assert_eq!(user.packet_indications, 1);
    }

    #[test]
    fn detects_data_loss_end_to_end() {
        let mut packet_assembly_functions = packet_assembly_functions();
        let mut packet_extraction_functions = packet_extraction_functions();
        let mut assembly_buffer = [0u8; LOOPBACK_LENGTH];
        let mut sending_end = SendingEnd::new(&mut packet_assembly_functions, packet_transfer_function(LOOPBACK_LENGTH), Loopback::new(), &mut assembly_buffer);
        let mut receiving_end = ReceivingEnd::new(PacketReceptionFunction::new(&SERVICE_ACCESS_POINTS), &mut packet_extraction_functions);
        let mut user = RecordingUser::new();
        let octet_string = [0xAA];

        for index in 0..3 {
            let mut reception_buffer = [0u8; LOOPBACK_LENGTH];

            if let Err(sending_end_error) = SyncSender::send(&mut sending_end, &octet_string_request(&octet_string, 0x124)) {
                panic!("octet string request failed: {:?}", sending_end_error);
            }

            if index == 1 {
                continue;
            }

            if let Err(receiving_end_error) = receiving_end.receive_from_sync(&mut sending_end.sender, &mut reception_buffer, &mut user) {
                panic!("packet reception failed: {:?}", receiving_end_error);
            }
        }

        assert_eq!(user.data_loss_indicator, Some(DataLossIndicator::DataLost));
    }
}
