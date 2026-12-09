pub use crate::service::device_discovery_service::DeviceDiscoveryServiceParameters;
pub use crate::service::device_discovery_service::DeviceDiscoveryServiceProviderError;
pub use crate::service::device_discovery_service::device_discovery_indication::DeviceDiscoveryIndication;
pub use crate::service::device_discovery_service::device_discovery_loss_indication::DeviceDiscoveryLossIndication;
pub use crate::service::device_discovery_service::device_discovery_request::DeviceDiscoveryRequest;

use core::convert::Infallible;

use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

/// CCSDS 854.0-M-1 - 3 Subnetwork Device Discovery Service
pub struct DeviceDiscoveryServiceProvider<'c, Parameters: DeviceDiscoveryServiceParameters, Sender> {
    pub service_access_point_addresses: &'c [Parameters::DeviceDiscoveryServiceAccessPointAddress],
    pub sender: Sender,
}

impl<'c, Parameters, Sender> DeviceDiscoveryServiceProvider<'c, Parameters, Sender>
where
    Parameters: DeviceDiscoveryServiceParameters,
    Parameters::DeviceDiscoveryServiceAccessPointAddress: PartialEq,
{
    /// CCSDS 854.0-M-1 - 4.3 MIB Guidance
    pub fn new(service_access_point_addresses: &'c [Parameters::DeviceDiscoveryServiceAccessPointAddress], sender: Sender) -> Self {
        Self {
            service_access_point_addresses,
            sender,
        }
    }

    /// CCSDS 854.0-M-1 - 3.2.3 DEVICE_DISCOVERY.indication
    pub fn deliver_device_discovery_indication_sync<User, UserError>(&self, device_discovery_indication: &DeviceDiscoveryIndication<Parameters>, user: &mut User) -> Result<(), DeviceDiscoveryServiceProviderError<Infallible, UserError>>
    where
        User: SyncSender<DeviceDiscoveryIndication<Parameters>, Error = UserError>,
    {
        if !self.service_access_point_addresses.contains(&device_discovery_indication.device_discovery_service_access_point_address) {
            return Err(DeviceDiscoveryServiceProviderError::UnmanagedServiceAccessPointAddress);
        }

        match user.send(device_discovery_indication) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(DeviceDiscoveryServiceProviderError::UserError(user_error)),
        }
    }

    /// CCSDS 854.0-M-1 - 3.2.3 DEVICE_DISCOVERY.indication
    pub async fn deliver_device_discovery_indication_async<User, UserError>(&self, device_discovery_indication: &DeviceDiscoveryIndication<Parameters>, user: &mut User) -> Result<(), DeviceDiscoveryServiceProviderError<Infallible, UserError>>
    where
        User: AsyncSender<DeviceDiscoveryIndication<Parameters>, Error = UserError>,
    {
        if !self.service_access_point_addresses.contains(&device_discovery_indication.device_discovery_service_access_point_address) {
            return Err(DeviceDiscoveryServiceProviderError::UnmanagedServiceAccessPointAddress);
        }

        match user.send(device_discovery_indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(DeviceDiscoveryServiceProviderError::UserError(user_error)),
        }
    }

    /// CCSDS 854.0-M-1 - 3.2.4 DEVICE_DISCOVERY_LOSS.indication
    pub fn deliver_device_discovery_loss_indication_sync<User, UserError>(&self, device_discovery_loss_indication: &DeviceDiscoveryLossIndication<Parameters>, user: &mut User) -> Result<(), DeviceDiscoveryServiceProviderError<Infallible, UserError>>
    where
        User: SyncSender<DeviceDiscoveryLossIndication<Parameters>, Error = UserError>,
    {
        if !self.service_access_point_addresses.contains(&device_discovery_loss_indication.device_discovery_service_access_point_address) {
            return Err(DeviceDiscoveryServiceProviderError::UnmanagedServiceAccessPointAddress);
        }

        match user.send(device_discovery_loss_indication) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(DeviceDiscoveryServiceProviderError::UserError(user_error)),
        }
    }

    /// CCSDS 854.0-M-1 - 3.2.4 DEVICE_DISCOVERY_LOSS.indication
    pub async fn deliver_device_discovery_loss_indication_async<User, UserError>(&self, device_discovery_loss_indication: &DeviceDiscoveryLossIndication<Parameters>, user: &mut User) -> Result<(), DeviceDiscoveryServiceProviderError<Infallible, UserError>>
    where
        User: AsyncSender<DeviceDiscoveryLossIndication<Parameters>, Error = UserError>,
    {
        if !self.service_access_point_addresses.contains(&device_discovery_loss_indication.device_discovery_service_access_point_address) {
            return Err(DeviceDiscoveryServiceProviderError::UnmanagedServiceAccessPointAddress);
        }

        match user.send(device_discovery_loss_indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(DeviceDiscoveryServiceProviderError::UserError(user_error)),
        }
    }
}

impl<'c, Parameters, Sender, SenderError> SyncSender<DeviceDiscoveryRequest<Parameters>> for DeviceDiscoveryServiceProvider<'c, Parameters, Sender>
where
    Parameters: DeviceDiscoveryServiceParameters,
    Sender: SyncSender<DeviceDiscoveryRequest<Parameters>, Error = SenderError>,
{
    type Error = DeviceDiscoveryServiceProviderError<SenderError>;

    /// CCSDS 854.0-M-1 - 3.2.2.4 Effect on Receipt
    fn send(&mut self, device_discovery_request: &DeviceDiscoveryRequest<Parameters>) -> Result<(), Self::Error> {
        match self.sender.send(device_discovery_request) {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(DeviceDiscoveryServiceProviderError::SenderError(sender_error)),
        }
    }
}

impl<'c, Parameters, Sender, SenderError> AsyncSender<DeviceDiscoveryRequest<Parameters>> for DeviceDiscoveryServiceProvider<'c, Parameters, Sender>
where
    Parameters: DeviceDiscoveryServiceParameters,
    Sender: AsyncSender<DeviceDiscoveryRequest<Parameters>, Error = SenderError>,
{
    type Error = DeviceDiscoveryServiceProviderError<SenderError>;

    /// CCSDS 854.0-M-1 - 3.2.2.4 Effect on Receipt
    async fn send(&mut self, device_discovery_request: &DeviceDiscoveryRequest<Parameters>) -> Result<(), Self::Error> {
        match self.sender.send(device_discovery_request).await {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(DeviceDiscoveryServiceProviderError::SenderError(sender_error)),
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

    use ccsds_io_rs::async_sender::AsyncSender;
    use ccsds_io_rs::sync_sender::SyncSender;

    use crate::service::device_discovery_service::DeviceDiscoveryServiceProviderError;
    use crate::service::device_discovery_service::device_discovery_indication::DeviceDiscoveryIndication;
    use crate::service::device_discovery_service::device_discovery_loss_indication::DeviceDiscoveryLossIndication;
    use crate::service::device_discovery_service::device_discovery_request::DeviceDiscoveryRequest;
    use crate::service::device_discovery_service::device_discovery_service_provider::DeviceDiscoveryServiceProvider;
    use crate::service::device_discovery_service::test::TestParameters;

    const SERVICE_ACCESS_POINT_ADDRESSES: [u8; 1] = [0x01];
    const DEVICE_ADDRESSES: [u16; 2] = [0x0010, 0x0020];

    #[derive(Default)]
    struct Loopback {
        invoking_address: Option<u8>,
    }

    impl Loopback {
        fn device_discovery_indication(&self, device_address: u16) -> DeviceDiscoveryIndication<TestParameters> {
            let device_discovery_service_access_point_address = match self.invoking_address {
                Some(device_discovery_service_access_point_address) => device_discovery_service_access_point_address,
                None => panic!("missing device discovery request"),
            };

            DeviceDiscoveryIndication {
                device_discovery_service_access_point_address,
                device_address,
                device_metadata: Some(u32::from(device_address)),
            }
        }
    }

    impl SyncSender<DeviceDiscoveryRequest<TestParameters>> for Loopback {
        type Error = Infallible;

        fn send(&mut self, device_discovery_request: &DeviceDiscoveryRequest<TestParameters>) -> Result<(), Self::Error> {
            self.invoking_address = Some(device_discovery_request.device_discovery_service_access_point_address);

            Ok(())
        }
    }

    impl AsyncSender<DeviceDiscoveryRequest<TestParameters>> for Loopback {
        type Error = Infallible;

        fn send(&mut self, device_discovery_request: &DeviceDiscoveryRequest<TestParameters>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::send(self, device_discovery_request);

            async move { result }
        }
    }

    #[derive(Default)]
    struct RecordingUser {
        device_discovery_indications: usize,
        device_discovery_loss_indications: usize,
        last_device_address: Option<u16>,
        last_device_metadata: Option<u32>,
    }

    impl SyncSender<DeviceDiscoveryIndication<TestParameters>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, device_discovery_indication: &DeviceDiscoveryIndication<TestParameters>) -> Result<(), Self::Error> {
            self.device_discovery_indications += 1;
            self.last_device_address = Some(device_discovery_indication.device_address);
            self.last_device_metadata = device_discovery_indication.device_metadata;

            Ok(())
        }
    }

    impl AsyncSender<DeviceDiscoveryIndication<TestParameters>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, device_discovery_indication: &DeviceDiscoveryIndication<TestParameters>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::send(self, device_discovery_indication);

            async move { result }
        }
    }

    impl SyncSender<DeviceDiscoveryLossIndication<TestParameters>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, device_discovery_loss_indication: &DeviceDiscoveryLossIndication<TestParameters>) -> Result<(), Self::Error> {
            self.device_discovery_loss_indications += 1;
            self.last_device_address = Some(device_discovery_loss_indication.device_address);
            self.last_device_metadata = device_discovery_loss_indication.device_metadata;

            Ok(())
        }
    }

    impl AsyncSender<DeviceDiscoveryLossIndication<TestParameters>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, device_discovery_loss_indication: &DeviceDiscoveryLossIndication<TestParameters>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::send(self, device_discovery_loss_indication);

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

    #[test]
    fn discovers_devices_end_to_end_synchronously() {
        let mut provider = DeviceDiscoveryServiceProvider::<TestParameters, Loopback>::new(&SERVICE_ACCESS_POINT_ADDRESSES, Loopback::default());
        let mut user = RecordingUser::default();

        assert_eq!(SyncSender::send(&mut provider, &DeviceDiscoveryRequest::<TestParameters> { device_discovery_service_access_point_address: 0x01 }), Ok(()));

        for device_address in DEVICE_ADDRESSES {
            assert_eq!(provider.deliver_device_discovery_indication_sync(&provider.sender.device_discovery_indication(device_address), &mut user), Ok(()));
        }

        assert_eq!(user.device_discovery_indications, 2);
        assert_eq!(user.last_device_address, Some(0x0020));
        assert_eq!(user.last_device_metadata, Some(0x0020));
    }

    #[test]
    fn discovers_devices_end_to_end_asynchronously() {
        let mut provider = DeviceDiscoveryServiceProvider::<TestParameters, Loopback>::new(&SERVICE_ACCESS_POINT_ADDRESSES, Loopback::default());
        let mut user = RecordingUser::default();

        assert_eq!(block_on(AsyncSender::send(&mut provider, &DeviceDiscoveryRequest::<TestParameters> { device_discovery_service_access_point_address: 0x01 })), Ok(()));
        assert_eq!(block_on(provider.deliver_device_discovery_indication_async(&provider.sender.device_discovery_indication(0x0010), &mut user)), Ok(()));
        assert_eq!(user.device_discovery_indications, 1);
    }

    #[test]
    fn delivers_unsolicited_indications() {
        let provider = DeviceDiscoveryServiceProvider::<TestParameters, Loopback>::new(&SERVICE_ACCESS_POINT_ADDRESSES, Loopback::default());
        let mut user = RecordingUser::default();
        let device_discovery_indication = DeviceDiscoveryIndication::<TestParameters> {
            device_discovery_service_access_point_address: 0x01,
            device_address: 0x0030,
            device_metadata: None,
        };

        let device_discovery_loss_indication = DeviceDiscoveryLossIndication::<TestParameters> {
            device_discovery_service_access_point_address: 0x01,
            device_address: 0x0030,
            device_metadata: Some(0xDEAD),
        };

        assert_eq!(provider.deliver_device_discovery_indication_sync(&device_discovery_indication, &mut user), Ok(()));
        assert_eq!(user.last_device_metadata, None);
        assert_eq!(block_on(provider.deliver_device_discovery_loss_indication_async(&device_discovery_loss_indication, &mut user)), Ok(()));
        assert_eq!(provider.deliver_device_discovery_loss_indication_sync(&device_discovery_loss_indication, &mut user), Ok(()));
        assert_eq!(user.device_discovery_loss_indications, 2);
        assert_eq!(user.last_device_metadata, Some(0xDEAD));
    }

    #[test]
    fn rejects_unmanaged_device_discovery_service_access_point_address() {
        let provider = DeviceDiscoveryServiceProvider::<TestParameters, Loopback>::new(&SERVICE_ACCESS_POINT_ADDRESSES, Loopback::default());
        let mut user = RecordingUser::default();
        let device_discovery_loss_indication = DeviceDiscoveryLossIndication::<TestParameters> {
            device_discovery_service_access_point_address: 0x02,
            device_address: 0x0030,
            device_metadata: None,
        };

        assert_eq!(provider.deliver_device_discovery_loss_indication_sync(&device_discovery_loss_indication, &mut user), Err(DeviceDiscoveryServiceProviderError::UnmanagedServiceAccessPointAddress));
        assert_eq!(user.device_discovery_loss_indications, 0);
    }
}
