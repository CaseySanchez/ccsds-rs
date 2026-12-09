pub mod packet_assembly;
pub mod packet_transfer;
pub mod packet_reception;
pub mod packet_extraction;

use crate::function::packet_extraction::packet_extraction::PacketExtraction;

/// CCSDS 133.0-B-2 - 5.2 Protocol Configuration Parameters
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceType {
    PacketService,
    OctetStringService,
}

/// CCSDS 133.0-B-2 - 2.2.2 Summary of Services
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceAccessPoint {
    PacketService {
        application_process_identifier: u16,
    },
    OctetStringService {
        application_process_identifier: u16,
        packet_extraction: PacketExtraction,
    },
}

impl ServiceAccessPoint {
    /// CCSDS 133.0-B-2 - 2.2.2 Summary of Services
    pub fn application_process_identifier(&self) -> u16 {
        match self {
            ServiceAccessPoint::PacketService { application_process_identifier } => *application_process_identifier,
            ServiceAccessPoint::OctetStringService { application_process_identifier, .. } => *application_process_identifier,
        }
    }

    /// CCSDS 133.0-B-2 - 5.2 Protocol Configuration Parameters
    pub fn service_type(&self) -> ServiceType {
        match self {
            ServiceAccessPoint::PacketService { .. } => ServiceType::PacketService,
            ServiceAccessPoint::OctetStringService { .. } => ServiceType::OctetStringService,
        }
    }
}

#[cfg(test)]
mod test {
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
    use crate::function::packet_assembly::packet_assembly::PacketAssembly;
    use crate::function::packet_extraction::packet_extraction::PacketExtraction;
    use crate::function::packet_reception::packet_reception::PacketReception;
    use crate::function::packet_transfer::packet_transfer::PacketTransfer;
    use crate::protocol_data_unit::space_packet::space_packet::SpacePacket;
    use crate::protocol_data_unit::space_packet::packet_primary_header::packet_identification::PacketType;
    use crate::service::octet_string_service::DataLossIndicator;
    use crate::service::octet_string_service::SecondaryHeaderIndicator;
    use crate::service::octet_string_service::octet_string_indication::OctetStringIndication;
    use crate::service::octet_string_service::octet_string_request::OctetStringRequest;
    use crate::service::octet_string_service::octet_string_service_provider::OctetStringServiceProvider;
    use crate::service::packet_service::packet_indication::PacketIndication;
    use crate::service_data_unit::octet_string::octet_string::OctetString;

    const LOOPBACK_LENGTH: usize = 64;

    struct Loopback {
        buffer: [u8; LOOPBACK_LENGTH],
        length: usize,
    }

    impl Loopback {
        fn new() -> Self {
            Self {
                buffer: [0u8; LOOPBACK_LENGTH],
                length: 0,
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

    struct RecordingUser {
        buffer: [u8; LOOPBACK_LENGTH],
        length: usize,
        application_process_identifier: Option<u16>,
        data_loss_indicator: Option<DataLossIndicator>,
        packet_indications: usize,
    }

    impl RecordingUser {
        fn new() -> Self {
            Self {
                buffer: [0u8; LOOPBACK_LENGTH],
                length: 0,
                application_process_identifier: None,
                data_loss_indicator: None,
                packet_indications: 0,
            }
        }
    }

    impl<'a> SyncSender<PacketIndication<'a>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, _packet_indication: &PacketIndication<'a>) -> Result<(), Self::Error> {
            self.packet_indications += 1;

            Ok(())
        }
    }

    impl<'a> SyncSender<OctetStringIndication<'a>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, octet_string_indication: &OctetStringIndication<'a>) -> Result<(), Self::Error> {
            let octet_string = octet_string_indication.octet_string.buffer;
            let octet_string_start = 0usize;
            let octet_string_end = octet_string_start + octet_string.len();

            self.buffer[octet_string_start..octet_string_end].copy_from_slice(octet_string);
            self.length = octet_string.len();
            self.application_process_identifier = Some(octet_string_indication.application_process_identifier);
            self.data_loss_indicator = octet_string_indication.data_loss_indicator;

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

    fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        let mut context = Context::from_waker(Waker::noop());

        loop {
            if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
                return output;
            }
        }
    }

    fn octet_string_service_provider(assembly_buffer: &mut [u8]) -> OctetStringServiceProvider<'_, Loopback> {
        let packet_assembly = match PacketAssembly::new(LOOPBACK_LENGTH, 0) {
            Ok(packet_assembly) => packet_assembly,
            Err(packet_assembly_error) => panic!("invalid packet assembly: {:?}", packet_assembly_error),
        };

        let packet_transfer = match PacketTransfer::new(Loopback::new(), LOOPBACK_LENGTH) {
            Ok(packet_transfer) => packet_transfer,
            Err(packet_transfer_error) => panic!("invalid packet transfer: {:?}", packet_transfer_error),
        };

        OctetStringServiceProvider::new(packet_assembly, packet_transfer, assembly_buffer)
    }

    fn octet_string_request(buffer: &[u8]) -> OctetStringRequest<'_> {
        let octet_string = match OctetString::new(buffer) {
            Ok(octet_string) => octet_string,
            Err(octet_string_error) => panic!("invalid octet string: {:?}", octet_string_error),
        };

        match OctetStringRequest::new(octet_string, 0x124, SecondaryHeaderIndicator::Absent, PacketType::Telemetry, None) {
            Ok(octet_string_request) => octet_string_request,
            Err(octet_string_service_error) => panic!("invalid octet string request: {:?}", octet_string_service_error),
        }
    }

    fn service_access_points() -> [ServiceAccessPoint; 1] {
        [ServiceAccessPoint::OctetStringService {
            application_process_identifier: 0x124,
            packet_extraction: PacketExtraction::new(true),
        }]
    }

    #[test]
    fn transfers_octet_string_end_to_end_synchronously() {
        let mut assembly_buffer = [0u8; LOOPBACK_LENGTH];
        let mut reception_buffer = [0u8; LOOPBACK_LENGTH];
        let mut provider = octet_string_service_provider(&mut assembly_buffer);
        let mut service_access_points = service_access_points();
        let mut packet_reception = PacketReception::new(&mut service_access_points);
        let mut user = RecordingUser::new();
        let octet_string = [0xDE, 0xAD, 0xBE, 0xEF];

        if let Err(provider_error) = SyncSender::send(&mut provider, &octet_string_request(&octet_string)) {
            panic!("octet string request failed: {:?}", provider_error);
        }

        if let Err(packet_reception_error) = packet_reception.receive_from_sync(&mut provider.packet_transfer.sender, &mut reception_buffer, &mut user) {
            panic!("packet reception failed: {:?}", packet_reception_error);
        }

        assert_eq!(&user.buffer[..user.length], &octet_string);
        assert_eq!(user.application_process_identifier, Some(0x124));
        assert_eq!(user.data_loss_indicator, Some(DataLossIndicator::NoDataLost));
        assert_eq!(user.packet_indications, 0);
    }

    #[test]
    fn transfers_octet_string_end_to_end_asynchronously() {
        let mut assembly_buffer = [0u8; LOOPBACK_LENGTH];
        let mut reception_buffer = [0u8; LOOPBACK_LENGTH];
        let mut provider = octet_string_service_provider(&mut assembly_buffer);
        let mut service_access_points = service_access_points();
        let mut packet_reception = PacketReception::new(&mut service_access_points);
        let mut user = RecordingUser::new();
        let octet_string = [0x01, 0x02, 0x03];

        if let Err(provider_error) = block_on(AsyncSender::send(&mut provider, &octet_string_request(&octet_string))) {
            panic!("octet string request failed: {:?}", provider_error);
        }

        if let Err(packet_reception_error) = block_on(packet_reception.receive_from_async(&mut provider.packet_transfer.sender, &mut reception_buffer, &mut user)) {
            panic!("packet reception failed: {:?}", packet_reception_error);
        }

        assert_eq!(&user.buffer[..user.length], &octet_string);
        assert_eq!(user.data_loss_indicator, Some(DataLossIndicator::NoDataLost));
    }

    #[test]
    fn detects_data_loss_end_to_end() {
        let mut assembly_buffer = [0u8; LOOPBACK_LENGTH];
        let mut provider = octet_string_service_provider(&mut assembly_buffer);
        let mut service_access_points = service_access_points();
        let mut packet_reception = PacketReception::new(&mut service_access_points);
        let mut user = RecordingUser::new();
        let octet_string = [0xAA];

        for index in 0..3 {
            let mut reception_buffer = [0u8; LOOPBACK_LENGTH];

            if let Err(provider_error) = SyncSender::send(&mut provider, &octet_string_request(&octet_string)) {
                panic!("octet string request failed: {:?}", provider_error);
            }

            if index == 1 {
                continue;
            }

            if let Err(packet_reception_error) = packet_reception.receive_from_sync(&mut provider.packet_transfer.sender, &mut reception_buffer, &mut user) {
                panic!("packet reception failed: {:?}", packet_reception_error);
            }
        }

        assert_eq!(user.data_loss_indicator, Some(DataLossIndicator::DataLost));
    }
}
