pub use crate::service::memory_access_service::MemoryAccessServiceParameters;
pub use crate::service::memory_access_service::MemoryAccessServiceProviderError;
pub use crate::service::memory_access_service::memory_access_result_indication::MemoryAccessResultIndication;
pub use crate::service::memory_access_service::read_indication::ReadIndication;
pub use crate::service::memory_access_service::read_modify_write_request::ReadModifyWriteRequest;
pub use crate::service::memory_access_service::read_request::ReadRequest;
pub use crate::service::memory_access_service::write_request::WriteRequest;

use core::convert::Infallible;

use ccsds_io_rs::async_sender::AsyncSender;
use ccsds_io_rs::sync_sender::SyncSender;

/// CCSDS 852.0-M-1 - 3 Subnetwork Memory Access Service
pub struct MemoryAccessServiceProvider<'c, Parameters: MemoryAccessServiceParameters, Sender> {
    pub service_access_point_addresses: &'c [Parameters::MemoryAccessServiceAccessPointAddress],
    pub sender: Sender,
}

impl<'c, Parameters, Sender> MemoryAccessServiceProvider<'c, Parameters, Sender>
where
    Parameters: MemoryAccessServiceParameters,
    Parameters::MemoryAccessServiceAccessPointAddress: PartialEq,
{
    /// CCSDS 852.0-M-1 - 4.3 MIB Guidance
    pub fn new(service_access_point_addresses: &'c [Parameters::MemoryAccessServiceAccessPointAddress], sender: Sender) -> Self {
        Self {
            service_access_point_addresses,
            sender,
        }
    }

    /// CCSDS 852.0-M-1 - 3.2.3 READ.indication
    pub fn deliver_read_indication_sync<'a, User, UserError>(&self, read_indication: &ReadIndication<'a, Parameters>, user: &mut User) -> Result<(), MemoryAccessServiceProviderError<Infallible, UserError>>
    where
        User: SyncSender<ReadIndication<'a, Parameters>, Error = UserError>,
    {
        if !self.service_access_point_addresses.contains(&read_indication.memory_access_service_access_point_address) {
            return Err(MemoryAccessServiceProviderError::UnmanagedServiceAccessPointAddress);
        }

        match user.send(read_indication) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(MemoryAccessServiceProviderError::UserError(user_error)),
        }
    }

    /// CCSDS 852.0-M-1 - 3.2.3 READ.indication
    pub async fn deliver_read_indication_async<'a, User, UserError>(&self, read_indication: &ReadIndication<'a, Parameters>, user: &mut User) -> Result<(), MemoryAccessServiceProviderError<Infallible, UserError>>
    where
        User: AsyncSender<ReadIndication<'a, Parameters>, Error = UserError>,
    {
        if !self.service_access_point_addresses.contains(&read_indication.memory_access_service_access_point_address) {
            return Err(MemoryAccessServiceProviderError::UnmanagedServiceAccessPointAddress);
        }

        match user.send(read_indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(MemoryAccessServiceProviderError::UserError(user_error)),
        }
    }

    /// CCSDS 852.0-M-1 - 3.2.6 MEMORY_ACCESS_RESULT.indication
    pub fn deliver_memory_access_result_indication_sync<User, UserError>(&self, memory_access_result_indication: &MemoryAccessResultIndication<Parameters>, user: &mut User) -> Result<(), MemoryAccessServiceProviderError<Infallible, UserError>>
    where
        User: SyncSender<MemoryAccessResultIndication<Parameters>, Error = UserError>,
    {
        if !self.service_access_point_addresses.contains(&memory_access_result_indication.memory_access_service_access_point_address) {
            return Err(MemoryAccessServiceProviderError::UnmanagedServiceAccessPointAddress);
        }

        match user.send(memory_access_result_indication) {
            Ok(()) => Ok(()),
            Err(user_error) => Err(MemoryAccessServiceProviderError::UserError(user_error)),
        }
    }

    /// CCSDS 852.0-M-1 - 3.2.6 MEMORY_ACCESS_RESULT.indication
    pub async fn deliver_memory_access_result_indication_async<User, UserError>(&self, memory_access_result_indication: &MemoryAccessResultIndication<Parameters>, user: &mut User) -> Result<(), MemoryAccessServiceProviderError<Infallible, UserError>>
    where
        User: AsyncSender<MemoryAccessResultIndication<Parameters>, Error = UserError>,
    {
        if !self.service_access_point_addresses.contains(&memory_access_result_indication.memory_access_service_access_point_address) {
            return Err(MemoryAccessServiceProviderError::UnmanagedServiceAccessPointAddress);
        }

        match user.send(memory_access_result_indication).await {
            Ok(()) => Ok(()),
            Err(user_error) => Err(MemoryAccessServiceProviderError::UserError(user_error)),
        }
    }
}

impl<'c, Parameters, Sender, SenderError> SyncSender<ReadRequest<Parameters>> for MemoryAccessServiceProvider<'c, Parameters, Sender>
where
    Parameters: MemoryAccessServiceParameters,
    Sender: SyncSender<ReadRequest<Parameters>, Error = SenderError>,
{
    type Error = MemoryAccessServiceProviderError<SenderError>;

    /// CCSDS 852.0-M-1 - 3.2.2.4 Effect on Receipt
    fn send(&mut self, read_request: &ReadRequest<Parameters>) -> Result<(), Self::Error> {
        match self.sender.send(read_request) {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(MemoryAccessServiceProviderError::SenderError(sender_error)),
        }
    }
}

impl<'c, Parameters, Sender, SenderError> AsyncSender<ReadRequest<Parameters>> for MemoryAccessServiceProvider<'c, Parameters, Sender>
where
    Parameters: MemoryAccessServiceParameters,
    Sender: AsyncSender<ReadRequest<Parameters>, Error = SenderError>,
{
    type Error = MemoryAccessServiceProviderError<SenderError>;

    /// CCSDS 852.0-M-1 - 3.2.2.4 Effect on Receipt
    async fn send(&mut self, read_request: &ReadRequest<Parameters>) -> Result<(), Self::Error> {
        match self.sender.send(read_request).await {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(MemoryAccessServiceProviderError::SenderError(sender_error)),
        }
    }
}

impl<'c, 'r, Parameters, Sender, SenderError> SyncSender<WriteRequest<'r, Parameters>> for MemoryAccessServiceProvider<'c, Parameters, Sender>
where
    Parameters: MemoryAccessServiceParameters,
    Sender: SyncSender<WriteRequest<'r, Parameters>, Error = SenderError>,
{
    type Error = MemoryAccessServiceProviderError<SenderError>;

    /// CCSDS 852.0-M-1 - 3.2.4.4 Effect on Receipt
    fn send(&mut self, write_request: &WriteRequest<'r, Parameters>) -> Result<(), Self::Error> {
        match self.sender.send(write_request) {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(MemoryAccessServiceProviderError::SenderError(sender_error)),
        }
    }
}

impl<'c, 'r, Parameters, Sender, SenderError> AsyncSender<WriteRequest<'r, Parameters>> for MemoryAccessServiceProvider<'c, Parameters, Sender>
where
    Parameters: MemoryAccessServiceParameters,
    Sender: AsyncSender<WriteRequest<'r, Parameters>, Error = SenderError>,
{
    type Error = MemoryAccessServiceProviderError<SenderError>;

    /// CCSDS 852.0-M-1 - 3.2.4.4 Effect on Receipt
    async fn send(&mut self, write_request: &WriteRequest<'r, Parameters>) -> Result<(), Self::Error> {
        match self.sender.send(write_request).await {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(MemoryAccessServiceProviderError::SenderError(sender_error)),
        }
    }
}

impl<'c, 'r, Parameters, Sender, SenderError> SyncSender<ReadModifyWriteRequest<'r, Parameters>> for MemoryAccessServiceProvider<'c, Parameters, Sender>
where
    Parameters: MemoryAccessServiceParameters,
    Sender: SyncSender<ReadModifyWriteRequest<'r, Parameters>, Error = SenderError>,
{
    type Error = MemoryAccessServiceProviderError<SenderError>;

    /// CCSDS 852.0-M-1 - 3.2.5.4 Effect on Receipt
    fn send(&mut self, read_modify_write_request: &ReadModifyWriteRequest<'r, Parameters>) -> Result<(), Self::Error> {
        match self.sender.send(read_modify_write_request) {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(MemoryAccessServiceProviderError::SenderError(sender_error)),
        }
    }
}

impl<'c, 'r, Parameters, Sender, SenderError> AsyncSender<ReadModifyWriteRequest<'r, Parameters>> for MemoryAccessServiceProvider<'c, Parameters, Sender>
where
    Parameters: MemoryAccessServiceParameters,
    Sender: AsyncSender<ReadModifyWriteRequest<'r, Parameters>, Error = SenderError>,
{
    type Error = MemoryAccessServiceProviderError<SenderError>;

    /// CCSDS 852.0-M-1 - 3.2.5.4 Effect on Receipt
    async fn send(&mut self, read_modify_write_request: &ReadModifyWriteRequest<'r, Parameters>) -> Result<(), Self::Error> {
        match self.sender.send(read_modify_write_request).await {
            Ok(()) => Ok(()),
            Err(sender_error) => Err(MemoryAccessServiceProviderError::SenderError(sender_error)),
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

    use crate::service::memory_access_service::MemoryAccessServiceProviderError;
    use crate::service::memory_access_service::memory_access_result_indication::MemoryAccessResultIndication;
    use crate::service::memory_access_service::memory_access_service_provider::MemoryAccessServiceProvider;
    use crate::service::memory_access_service::read_indication::ReadIndication;
    use crate::service::memory_access_service::read_modify_write_request::ReadModifyWriteRequest;
    use crate::service::memory_access_service::read_request::ReadRequest;
    use crate::service::memory_access_service::test::TestParameters;
    use crate::service::memory_access_service::write_request::WriteRequest;
    use crate::service_data_unit::data::data::Data;
    use crate::service_data_unit::mask::mask::Mask;

    const MEMORY_LENGTH: usize = 8;
    const SERVICE_ACCESS_POINT_ADDRESSES: [u8; 1] = [0x01];
    const RESULT_METADATA_SUCCESS: u8 = 0;

    struct LoopbackMemory {
        memory: [u8; MEMORY_LENGTH],
        read_requests: usize,
        acknowledged_transaction_identifier: Option<u16>,
    }

    impl LoopbackMemory {
        fn new() -> Self {
            Self {
                memory: [0u8; MEMORY_LENGTH],
                read_requests: 0,
                acknowledged_transaction_identifier: None,
            }
        }

        fn region(start_memory_address: u32, size: u32) -> (usize, usize) {
            let region_start = start_memory_address as usize;
            let region_end = region_start + size as usize;

            (region_start, region_end)
        }

        fn read_indication(&self, read_request: &ReadRequest<TestParameters>) -> ReadIndication<'_, TestParameters> {
            let (region_start, region_end) = LoopbackMemory::region(read_request.start_memory_address, read_request.size);

            ReadIndication {
                memory_access_service_access_point_address: read_request.memory_access_service_access_point_address,
                destination_address: read_request.destination_address,
                transaction_identifier: read_request.transaction_identifier,
                memory_identifier: read_request.memory_identifier,
                start_memory_address: read_request.start_memory_address,
                size: read_request.size,
                priority: read_request.priority,
                channel: read_request.channel,
                data: Some(Data::new(&self.memory[region_start..region_end])),
                result_metadata: RESULT_METADATA_SUCCESS,
            }
        }
    }

    impl SyncSender<ReadRequest<TestParameters>> for LoopbackMemory {
        type Error = Infallible;

        fn send(&mut self, _read_request: &ReadRequest<TestParameters>) -> Result<(), Self::Error> {
            self.read_requests += 1;

            Ok(())
        }
    }

    impl AsyncSender<ReadRequest<TestParameters>> for LoopbackMemory {
        type Error = Infallible;

        fn send(&mut self, read_request: &ReadRequest<TestParameters>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::send(self, read_request);

            async move { result }
        }
    }

    impl<'r> SyncSender<WriteRequest<'r, TestParameters>> for LoopbackMemory {
        type Error = Infallible;

        fn send(&mut self, write_request: &WriteRequest<'r, TestParameters>) -> Result<(), Self::Error> {
            let (region_start, region_end) = LoopbackMemory::region(write_request.start_memory_address, write_request.size);

            self.memory[region_start..region_end].copy_from_slice(write_request.data.buffer);

            if write_request.acknowledge == Some(true) {
                self.acknowledged_transaction_identifier = Some(write_request.transaction_identifier);
            }

            Ok(())
        }
    }

    impl<'r> AsyncSender<WriteRequest<'r, TestParameters>> for LoopbackMemory {
        type Error = Infallible;

        fn send(&mut self, write_request: &WriteRequest<'r, TestParameters>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::send(self, write_request);

            async move { result }
        }
    }

    impl<'r> SyncSender<ReadModifyWriteRequest<'r, TestParameters>> for LoopbackMemory {
        type Error = Infallible;

        fn send(&mut self, read_modify_write_request: &ReadModifyWriteRequest<'r, TestParameters>) -> Result<(), Self::Error> {
            let (region_start, region_end) = LoopbackMemory::region(read_modify_write_request.start_memory_address, read_modify_write_request.size);

            if let Err(read_modify_write_error) = read_modify_write_request.modify(&mut self.memory[region_start..region_end]) {
                panic!("read/modify/write failed: {:?}", read_modify_write_error);
            }

            Ok(())
        }
    }

    impl<'r> AsyncSender<ReadModifyWriteRequest<'r, TestParameters>> for LoopbackMemory {
        type Error = Infallible;

        fn send(&mut self, read_modify_write_request: &ReadModifyWriteRequest<'r, TestParameters>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::send(self, read_modify_write_request);

            async move { result }
        }
    }

    #[derive(Default)]
    struct RecordingUser {
        data: [u8; MEMORY_LENGTH],
        length: usize,
        transaction_identifier: Option<u16>,
        result_metadata: Option<u8>,
    }

    impl<'a> SyncSender<ReadIndication<'a, TestParameters>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, read_indication: &ReadIndication<'a, TestParameters>) -> Result<(), Self::Error> {
            if let Some(data) = &read_indication.data {
                let data_start = 0usize;
                let data_end = data_start + data.buffer.len();

                self.data[data_start..data_end].copy_from_slice(data.buffer);
                self.length = data.buffer.len();
            }

            self.transaction_identifier = Some(read_indication.transaction_identifier);
            self.result_metadata = Some(read_indication.result_metadata);

            Ok(())
        }
    }

    impl<'a> AsyncSender<ReadIndication<'a, TestParameters>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, read_indication: &ReadIndication<'a, TestParameters>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::send(self, read_indication);

            async move { result }
        }
    }

    impl SyncSender<MemoryAccessResultIndication<TestParameters>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, memory_access_result_indication: &MemoryAccessResultIndication<TestParameters>) -> Result<(), Self::Error> {
            self.transaction_identifier = Some(memory_access_result_indication.transaction_identifier);
            self.result_metadata = Some(memory_access_result_indication.result_metadata);

            Ok(())
        }
    }

    impl AsyncSender<MemoryAccessResultIndication<TestParameters>> for RecordingUser {
        type Error = Infallible;

        fn send(&mut self, memory_access_result_indication: &MemoryAccessResultIndication<TestParameters>) -> impl Future<Output = Result<(), Self::Error>> {
            let result = SyncSender::send(self, memory_access_result_indication);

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

    fn read_request(memory_access_service_access_point_address: u8, start_memory_address: u32, size: u32) -> ReadRequest<TestParameters> {
        ReadRequest {
            memory_access_service_access_point_address,
            destination_address: 0x10,
            transaction_identifier: 0x0102,
            memory_identifier: 0,
            start_memory_address,
            size,
            priority: Some(1),
            channel: None,
            authorization: None,
        }
    }

    fn write_request(data: &[u8]) -> WriteRequest<'_, TestParameters> {
        WriteRequest {
            memory_access_service_access_point_address: 0x01,
            destination_address: 0x10,
            transaction_identifier: 0x0203,
            memory_identifier: 0,
            start_memory_address: 2,
            size: data.len() as u32,
            priority: Some(1),
            channel: None,
            data: Data::new(data),
            acknowledge: Some(true),
            authorization: None,
            verification: Some(true),
        }
    }

    fn memory_access_result_indication(memory_access_service_access_point_address: u8, transaction_identifier: u16) -> MemoryAccessResultIndication<TestParameters> {
        MemoryAccessResultIndication {
            memory_access_service_access_point_address,
            destination_address: 0x10,
            transaction_identifier,
            memory_identifier: 0,
            start_memory_address: 2,
            size: 2,
            result_metadata: RESULT_METADATA_SUCCESS,
        }
    }

    #[test]
    fn writes_and_reads_memory_end_to_end_synchronously() {
        let mut provider = MemoryAccessServiceProvider::<TestParameters, LoopbackMemory>::new(&SERVICE_ACCESS_POINT_ADDRESSES, LoopbackMemory::new());
        let mut user = RecordingUser::default();

        assert_eq!(SyncSender::send(&mut provider, &write_request(&[0xDE, 0xAD])), Ok(()));

        let transaction_identifier = match provider.sender.acknowledged_transaction_identifier {
            Some(transaction_identifier) => transaction_identifier,
            None => panic!("missing acknowledgement"),
        };

        assert_eq!(provider.deliver_memory_access_result_indication_sync(&memory_access_result_indication(0x01, transaction_identifier), &mut user), Ok(()));
        assert_eq!(user.transaction_identifier, Some(0x0203));

        let read_request = read_request(0x01, 2, 2);

        assert_eq!(SyncSender::send(&mut provider, &read_request), Ok(()));
        assert_eq!(provider.deliver_read_indication_sync(&provider.sender.read_indication(&read_request), &mut user), Ok(()));
        assert_eq!(&user.data[..user.length], &[0xDE, 0xAD]);
        assert_eq!(user.transaction_identifier, Some(0x0102));
        assert_eq!(provider.sender.read_requests, 1);
    }

    #[test]
    fn modifies_and_reads_memory_end_to_end_asynchronously() {
        let mut provider = MemoryAccessServiceProvider::<TestParameters, LoopbackMemory>::new(&SERVICE_ACCESS_POINT_ADDRESSES, LoopbackMemory::new());
        let mut user = RecordingUser::default();
        let mask = [0xF0, 0x0F];
        let data = [0xAB, 0xCD];

        assert_eq!(block_on(AsyncSender::send(&mut provider, &write_request(&[0x11, 0x22]))), Ok(()));

        let read_modify_write_request = ReadModifyWriteRequest::<TestParameters> {
            memory_access_service_access_point_address: 0x01,
            destination_address: 0x10,
            transaction_identifier: 0x0304,
            memory_identifier: 0,
            start_memory_address: 2,
            size: 2,
            mask: Mask::new(&mask),
            priority: None,
            channel: Some(3),
            data: Data::new(&data),
            acknowledge: None,
            authorization: Some(0xCAFE),
            verification: None,
        };

        assert_eq!(block_on(AsyncSender::send(&mut provider, &read_modify_write_request)), Ok(()));

        let read_request = read_request(0x01, 2, 2);

        assert_eq!(block_on(AsyncSender::send(&mut provider, &read_request)), Ok(()));
        assert_eq!(block_on(provider.deliver_read_indication_async(&provider.sender.read_indication(&read_request), &mut user)), Ok(()));
        assert_eq!(&user.data[..user.length], &[0xA1, 0x2D]);
        assert_eq!(block_on(provider.deliver_memory_access_result_indication_async(&memory_access_result_indication(0x01, 0x0304), &mut user)), Ok(()));
        assert_eq!(user.result_metadata, Some(RESULT_METADATA_SUCCESS));
    }

    #[test]
    fn rejects_unmanaged_memory_access_service_access_point_address() {
        let provider = MemoryAccessServiceProvider::<TestParameters, LoopbackMemory>::new(&SERVICE_ACCESS_POINT_ADDRESSES, LoopbackMemory::new());
        let mut user = RecordingUser::default();

        assert_eq!(provider.deliver_read_indication_sync(&provider.sender.read_indication(&read_request(0x02, 0, 1)), &mut user), Err(MemoryAccessServiceProviderError::UnmanagedServiceAccessPointAddress));
        assert_eq!(provider.deliver_memory_access_result_indication_sync(&memory_access_result_indication(0x02, 0), &mut user), Err(MemoryAccessServiceProviderError::UnmanagedServiceAccessPointAddress));
        assert_eq!(user.transaction_identifier, None);
    }
}
