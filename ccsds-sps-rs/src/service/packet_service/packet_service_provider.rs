pub use crate::service::packet_service::PacketServiceProviderError;
pub use crate::service::packet_service::packet_failure_indication::PacketFailureIndication;
pub use crate::service::packet_service::packet_receive_indication::PacketReceiveIndication;
pub use crate::service::packet_service::packet_send_request::PacketSendRequest;

use core::convert::Infallible;

use ccsds_io_rs::sender::Sender;

/// CCSDS 851.0-M-1 - 3 Subnetwork Packet Service
pub struct PacketServiceProvider<'c, ServiceAccessPointAddress, LowerLayer> {
    pub maximum_transmission_unit: usize,
    pub service_access_point_addresses: &'c [ServiceAccessPointAddress],
    pub sender: LowerLayer,
}

impl<'c, ServiceAccessPointAddress: PartialEq, LowerLayer> PacketServiceProvider<'c, ServiceAccessPointAddress, LowerLayer> {
    /// CCSDS 851.0-M-1 - 4.3 MIB Guidance
    pub fn new(maximum_transmission_unit: usize, service_access_point_addresses: &'c [ServiceAccessPointAddress], sender: LowerLayer) -> Self {
        Self {
            maximum_transmission_unit,
            service_access_point_addresses,
            sender,
        }
    }

    /// CCSDS 851.0-M-1 - 3.2.3 PACKET_RECEIVE.indication
    pub async fn deliver_packet_receive_indication<'a, Channel, User, UserError>(&self, packet_receive_indication: &PacketReceiveIndication<'a, ServiceAccessPointAddress, Channel>, user: &mut User) -> Result<(), PacketServiceProviderError<Infallible, UserError>>
    where
        User: Sender<PacketReceiveIndication<'a, ServiceAccessPointAddress, Channel>, Error = UserError>,
    {
        if !self.service_access_point_addresses.contains(&packet_receive_indication.packet_destination_service_access_point_address) {
            return Err(PacketServiceProviderError::UnmanagedServiceAccessPointAddress);
        }

        match user.send(packet_receive_indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(PacketServiceProviderError::UserError(user_error)),
        }
    }

    /// CCSDS 851.0-M-1 - 3.2.4 PACKET_FAILURE.indication
    pub async fn deliver_packet_failure_indication<FailureMetadata, User, UserError>(&self, packet_failure_indication: &PacketFailureIndication<ServiceAccessPointAddress, FailureMetadata>, user: &mut User) -> Result<(), PacketServiceProviderError<Infallible, UserError>>
    where
        User: Sender<PacketFailureIndication<ServiceAccessPointAddress, FailureMetadata>, Error = UserError>,
    {
        if !self.service_access_point_addresses.contains(&packet_failure_indication.packet_source_service_access_point_address) {
            return Err(PacketServiceProviderError::UnmanagedServiceAccessPointAddress);
        }

        match user.send(packet_failure_indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(PacketServiceProviderError::UserError(user_error)),
        }
    }
}

impl<'c, 'r, ServiceAccessPointAddress, Priority, Channel, LowerLayer, SenderError> Sender<PacketSendRequest<'r, ServiceAccessPointAddress, Priority, Channel>> for PacketServiceProvider<'c, ServiceAccessPointAddress, LowerLayer>
where
    LowerLayer: Sender<PacketSendRequest<'r, ServiceAccessPointAddress, Priority, Channel>, Error = SenderError>,
{
    type Error = PacketServiceProviderError<SenderError>;

    /// CCSDS 851.0-M-1 - 3.2.2.4 Effect on Receipt
    async fn send(&mut self, packet_send_request: &PacketSendRequest<'r, ServiceAccessPointAddress, Priority, Channel>) -> Result<(), Self::Error> {
        if packet_send_request.data.buffer.len() > self.maximum_transmission_unit {
            return Err(PacketServiceProviderError::DataExceedsMaximumTransmissionUnit);
        }

        match self.sender.send(packet_send_request).await {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(PacketServiceProviderError::SenderError(sender_error)),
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

    use ccsds_io_rs::sender::Sender;

    use crate::service::packet_service::PacketServiceProviderError;
    use crate::service::packet_service::ServiceClass;
    use crate::service::packet_service::packet_failure_indication::PacketFailureIndication;
    use crate::service::packet_service::packet_receive_indication::PacketReceiveIndication;
    use crate::service::packet_service::packet_send_request::PacketSendRequest;
    use crate::service::packet_service::packet_service_provider::PacketServiceProvider;
    use crate::service_data_unit::data::data::Data;

    const LOOPBACK_LENGTH: usize = 16;
    const SERVICE_ACCESS_POINT_ADDRESSES: [u8; 2] = [0x01, 0x02];

    struct Loopback {
        buffer: [u8; LOOPBACK_LENGTH],
        length: usize,
        packet_source_service_access_point_address: u8,
        packet_destination_service_access_point_address: u8,
        service_class: Option<ServiceClass>,
        channel: Option<u8>,
    }

    impl Loopback {
        fn new() -> Self {
            Self {
                buffer: [0u8; LOOPBACK_LENGTH],
                length: 0,
                packet_source_service_access_point_address: 0,
                packet_destination_service_access_point_address: 0,
                service_class: None,
                channel: None,
            }
        }

        fn store(&mut self, packet_send_request: &PacketSendRequest<'_, u8, u8, u8>) {
            let data = packet_send_request.data.buffer;
            let data_start = 0usize;
            let data_end = data_start + data.len();

            self.buffer[data_start..data_end].copy_from_slice(data);
            self.length = data.len();
            self.packet_source_service_access_point_address = packet_send_request.packet_source_service_access_point_address;
            self.packet_destination_service_access_point_address = packet_send_request.packet_destination_service_access_point_address;
            self.service_class = packet_send_request.service_class;
            self.channel = packet_send_request.channel;
        }

        fn packet_receive_indication(&self) -> PacketReceiveIndication<'_, u8, u8> {
            let data_start = 0usize;
            let data_end = data_start + self.length;

            match PacketReceiveIndication::new(self.packet_source_service_access_point_address, self.packet_destination_service_access_point_address, self.service_class, self.channel, Data::new(&self.buffer[data_start..data_end])) {
                Ok(packet_receive_indication) => packet_receive_indication,
                Err(packet_service_error) => panic!("invalid packet receive indication: {:?}", packet_service_error),
            }
        }
    }

    impl<'r> Sender<PacketSendRequest<'r, u8, u8, u8>> for Loopback {
        type Error = Infallible;

        async fn send(&mut self, packet_send_request: &PacketSendRequest<'r, u8, u8, u8>) -> Result<(), Self::Error> {
            self.store(packet_send_request);

            Ok(())
        }
    }

    #[derive(Default)]
    struct RecordingUser {
        data: [u8; LOOPBACK_LENGTH],
        length: usize,
        packet_source_service_access_point_address: Option<u8>,
        failure_metadata: Option<u8>,
    }

    impl<'a> Sender<PacketReceiveIndication<'a, u8, u8>> for RecordingUser {
        type Error = Infallible;

        async fn send(&mut self, packet_receive_indication: &PacketReceiveIndication<'a, u8, u8>) -> Result<(), Self::Error> {
            let data = packet_receive_indication.data.buffer;
            let data_start = 0usize;
            let data_end = data_start + data.len();

            self.data[data_start..data_end].copy_from_slice(data);
            self.length = data.len();
            self.packet_source_service_access_point_address = Some(packet_receive_indication.packet_source_service_access_point_address);

            Ok(())
        }
    }

    impl Sender<PacketFailureIndication<u8, u8>> for RecordingUser {
        type Error = Infallible;

        async fn send(&mut self, packet_failure_indication: &PacketFailureIndication<u8, u8>) -> Result<(), Self::Error> {
            self.failure_metadata = Some(packet_failure_indication.failure_metadata);

            Ok(())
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

    fn packet_send_request(buffer: &[u8], packet_destination_service_access_point_address: u8) -> PacketSendRequest<'_, u8, u8, u8> {
        match PacketSendRequest::new(0x01, packet_destination_service_access_point_address, Some(ServiceClass::Reserved), Some(0), Some(7), Data::new(buffer)) {
            Ok(packet_send_request) => packet_send_request,
            Err(packet_service_error) => panic!("invalid packet send request: {:?}", packet_service_error),
        }
    }

    #[test]
    fn transfers_data_end_to_end() {
        let mut provider = PacketServiceProvider::new(8, &SERVICE_ACCESS_POINT_ADDRESSES, Loopback::new());
        let mut user = RecordingUser::default();
        let data = [0xDE, 0xAD, 0xBE, 0xEF];

        if let Err(provider_error) = block_on(provider.send(&packet_send_request(&data, 0x02))) {
            panic!("packet send request failed: {:?}", provider_error);
        }

        assert_eq!(block_on(provider.deliver_packet_receive_indication(&provider.sender.packet_receive_indication(), &mut user)), Ok(()));
        assert_eq!(&user.data[..user.length], &data);
        assert_eq!(user.packet_source_service_access_point_address, Some(0x01));
        assert_eq!(provider.sender.channel, Some(7));
    }

    #[test]
    fn rejects_data_exceeding_maximum_transmission_unit() {
        let mut provider = PacketServiceProvider::new(2, &SERVICE_ACCESS_POINT_ADDRESSES, Loopback::new());

        assert_eq!(block_on(provider.send(&packet_send_request(&[0u8; 3], 0x02))), Err(PacketServiceProviderError::DataExceedsMaximumTransmissionUnit));
    }

    #[test]
    fn rejects_unmanaged_packet_destination_service_access_point_address() {
        let mut provider = PacketServiceProvider::new(8, &SERVICE_ACCESS_POINT_ADDRESSES, Loopback::new());
        let mut user = RecordingUser::default();

        if let Err(provider_error) = block_on(provider.send(&packet_send_request(&[0xAA], 0x03))) {
            panic!("packet send request failed: {:?}", provider_error);
        }

        assert_eq!(block_on(provider.deliver_packet_receive_indication(&provider.sender.packet_receive_indication(), &mut user)), Err(PacketServiceProviderError::UnmanagedServiceAccessPointAddress));
        assert_eq!(user.length, 0);
    }

    #[test]
    fn delivers_packet_failure_indication_to_packet_source_service_access_point() {
        let provider = PacketServiceProvider::new(8, &SERVICE_ACCESS_POINT_ADDRESSES, Loopback::new());
        let mut user = RecordingUser::default();

        assert_eq!(block_on(provider.deliver_packet_failure_indication(&PacketFailureIndication::new(0x01, 0x05, 0x09), &mut user)), Ok(()));
        assert_eq!(block_on(provider.deliver_packet_failure_indication(&PacketFailureIndication::new(0x02, 0x05, 0x0A), &mut user)), Ok(()));
        assert_eq!(user.failure_metadata, Some(0x0A));
        assert_eq!(block_on(provider.deliver_packet_failure_indication(&PacketFailureIndication::new(0x05, 0x01, 0x0B), &mut user)), Err(PacketServiceProviderError::UnmanagedServiceAccessPointAddress));
    }
}
