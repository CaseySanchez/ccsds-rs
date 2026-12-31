use core::future::pending;
use core::pin::pin;
use core::time::Duration;

use ccsds_io_rs::alarm::Alarm;
use ccsds_io_rs::deliver::Deliver;
use ccsds_io_rs::provider_error::DeliverProviderErrors;
use ccsds_io_rs::provider_error::FailedExpiration;
use ccsds_io_rs::provider_error::HandleProviderError;
use ccsds_io_rs::provider_error::Polling;
use ccsds_io_rs::provider_error::ReturnProviderErrors;
use ccsds_io_rs::receive::Receive;
use ccsds_io_rs::select::Selected2;
use ccsds_io_rs::select::select2;

pub use crate::service::configuration_server::AsyncConfigurationServerError;
pub use crate::service::configuration_server::configuration_server::ConfigurationServer;

use crate::function::MetaAmsIndication;
use crate::function::management_information_base::ConfigurationServerManagementInformationBase;
use crate::service::configuration_server::ConfigurationServerError;
use crate::service::configuration_server::configuration_server::ConfigurationServerOutput;
use crate::service::configuration_server::configuration_server::ConfigurationServerOutputs;
use crate::service::module::Clock;
use crate::service::transport_service::transport_indication::TransportIndication;
use crate::service::transport_service::transport_request::TransportRequest;

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
enum Event<'b, Address> {
    TransportIndication(TransportIndication<'b, Address>),
    Expiration,
}

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
pub struct AsyncConfigurationServer<'s, ManagementInformationBase, ConfigurationServerClock, Address, Lower, User> {
    configuration_server: ConfigurationServer<'s, ManagementInformationBase, ConfigurationServerClock, Address>,
    lower: Lower,
    user: User,
}

impl<'s, ManagementInformationBase, ConfigurationServerClock, Address, Lower, User> AsyncConfigurationServer<'s, ManagementInformationBase, ConfigurationServerClock, Address, Lower, User>
where
    ManagementInformationBase: ConfigurationServerManagementInformationBase<Address = Address>,
    ConfigurationServerClock: Clock + Alarm<Instant = Duration>,
    Address: Clone + PartialEq,
    Lower: for<'a> Deliver<TransportRequest<'a, Address>> + for<'b> Receive<Item<'b> = TransportIndication<'b, Address>>,
    User: Deliver<MetaAmsIndication>,
{
    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn new(configuration_server: ConfigurationServer<'s, ManagementInformationBase, ConfigurationServerClock, Address>, lower: Lower, user: User) -> Self {
        Self {
            configuration_server,
            lower,
            user,
        }
    }

    pub fn configuration_server(&self) -> &ConfigurationServer<'s, ManagementInformationBase, ConfigurationServerClock, Address> {
        &self.configuration_server
    }

    pub fn configuration_server_mut(&mut self) -> &mut ConfigurationServer<'s, ManagementInformationBase, ConfigurationServerClock, Address> {
        &mut self.configuration_server
    }

    pub fn lower(&self) -> &Lower {
        &self.lower
    }

    pub fn lower_mut(&mut self) -> &mut Lower {
        &mut self.lower
    }

    pub fn user(&self) -> &User {
        &self.user
    }

    pub fn user_mut(&mut self) -> &mut User {
        &mut self.user
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub async fn transport_indication(&mut self, buffer: &mut [u8]) -> Result<(), AsyncConfigurationServerError<ManagementInformationBase::Error, Lower::Error, User::Error>> {
        let transport_indication = match self.lower.receive(buffer).await {
            Ok(transport_indication) => transport_indication,
            Err(lower_error) => return Err(AsyncConfigurationServerError::LowerError(lower_error)),
        };

        let configuration_server_outputs = self.configuration_server.transport_indication(transport_indication);

        Self::deliver(configuration_server_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub async fn expire_timers(&mut self) -> Result<(), AsyncConfigurationServerError<ManagementInformationBase::Error, Lower::Error, User::Error>> {
        let configuration_server_outputs = self.configuration_server.expire_timers();

        Self::deliver(configuration_server_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub async fn run(&mut self, transport_buffer: &mut [u8]) -> AsyncConfigurationServerError<ManagementInformationBase::Error, Lower::Error, User::Error>
    where
        User: Deliver<ConfigurationServerError<ManagementInformationBase::Error>>,
    {
        let mut failed_expiration = FailedExpiration::new();

        loop {
            let next_expiration = self.configuration_server.next_expiration();
            let awaited_expiration = failed_expiration.awaited(next_expiration);
            let mut deliver_provider_errors = DeliverProviderErrors::new();

            let event = {
                let transport_indication = pin!(self.lower.receive(&mut *transport_buffer));
                let expiration = pin!(Self::wait_until(&mut self.configuration_server.clock, awaited_expiration));

                match select2(transport_indication, expiration).await {
                    Selected2::First(Ok(transport_indication)) => Event::TransportIndication(transport_indication),
                    Selected2::First(Err(lower_error)) => return AsyncConfigurationServerError::LowerError(lower_error),
                    Selected2::Second(()) => Event::Expiration,
                }
            };

            let is_expiration = matches!(event, Event::Expiration);

            let result = match event {
                Event::TransportIndication(transport_indication) => {
                    let configuration_server_outputs = self.configuration_server.transport_indication(transport_indication);

                    Self::deliver(configuration_server_outputs, &mut self.lower, &mut self.user, &mut deliver_provider_errors).await
                },
                Event::Expiration => Self::deliver(self.configuration_server.expire_timers(), &mut self.lower, &mut self.user, &mut deliver_provider_errors).await,
            };

            if let Err(async_configuration_server_error) = result {
                return async_configuration_server_error;
            }

            if !is_expiration {
                failed_expiration.reset();
            } else if deliver_provider_errors.count() > 0 {
                failed_expiration.record(next_expiration);
            }
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    async fn wait_until(clock: &mut ConfigurationServerClock, next_expiration: Option<Duration>) {
        match next_expiration {
            Some(next_expiration) => clock.wait_until(next_expiration).await,
            None => pending().await,
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    async fn deliver<Handler: HandleProviderError<ConfigurationServerError<ManagementInformationBase::Error>, User>>(mut configuration_server_outputs: ConfigurationServerOutputs<'_, 's, Address, ManagementInformationBase::Error>, lower: &mut Lower, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), AsyncConfigurationServerError<ManagementInformationBase::Error, Lower::Error, User::Error>> {
        loop {
            let configuration_server_output = match configuration_server_outputs.poll() {
                Ok(Some(configuration_server_output)) => configuration_server_output,
                Ok(None) => return Ok(()),
                Err(configuration_server_error) => match provider_error_handler.handle(configuration_server_error, user).await {
                    Ok(Polling::Continue) => continue,
                    Ok(Polling::Stop) => return Ok(()),
                    Err(unhandled_error) => return Err(AsyncConfigurationServerError::from(unhandled_error)),
                },
            };

            let transmitted = match configuration_server_output {
                ConfigurationServerOutput::TransportRequest(transport_request) => lower.deliver(transport_request).await.is_ok(),
                ConfigurationServerOutput::MetaAmsIndication(meta_ams_indication) => {
                    if let Err(user_error) = user.deliver(meta_ams_indication).await {
                        return Err(AsyncConfigurationServerError::UserError(user_error));
                    }

                    true
                },
            };

            if !transmitted {
                let meta_ams_indication = configuration_server_outputs.transmission_failed();

                if let Err(user_error) = user.deliver(meta_ams_indication).await {
                    return Err(AsyncConfigurationServerError::UserError(user_error));
                }
            }
        }
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use ccsds_io_rs::test_support::block_on;

    use crate::function::MetaAmsIndication;
    use crate::function::Outbox;
    use crate::function::Transmission;
    use crate::function::configuration_server_state::NotedCellRegistrar;
    use crate::function::configuration_server_state::configuration_server_state::ConfigurationServerState;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestMessage;
    use crate::function::test::VENTURE_NUMBER;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
    use crate::service::configuration_server::AsyncConfigurationServerError;
    use crate::service::configuration_server::async_configuration_server::AsyncConfigurationServer;
    use crate::service::configuration_server::configuration_server::ConfigurationServer;
    use crate::service::test::CONFIGURATION_SERVER_ADDRESS;
    use crate::service::test::ConfigurationServerPools;
    use crate::service::test::PROVIDER_ERRORS_CAPACITY;
    use crate::service::test::RecordingMetaAmsUser;
    use crate::service::test::TestClock;
    use crate::service::test::TestIoError;
    use crate::service::test::TestTransport;
    use crate::service::test::meta_ams_configuration;

    type TestAsyncConfigurationServer<'s> = AsyncConfigurationServer<'s, TestManagementInformationBase, TestClock, u32, TestTransport, RecordingMetaAmsUser>;

    fn async_configuration_server(configuration_server_pools: &mut ConfigurationServerPools) -> TestAsyncConfigurationServer<'_> {
        AsyncConfigurationServer::new(configuration_server_pools.configuration_server(), TestTransport::new(CONFIGURATION_SERVER_ADDRESS), RecordingMetaAmsUser::default())
    }

    #[test]
    fn expires_timers() {
        let mut configuration_server_pools = ConfigurationServerPools::new();
        let mut async_configuration_server = async_configuration_server(&mut configuration_server_pools);

        assert_eq!(block_on(async_configuration_server.expire_timers()), Ok(()));
        assert_eq!(async_configuration_server.lower().sent.count(), 1);
        assert_eq!(async_configuration_server.lower().sent.message(0).destination, 11);
        assert_eq!(async_configuration_server.lower().sent.message(0).meta_ams_protocol_data_unit_type(), MetaAmsProtocolDataUnitType::IAmRunning);
    }

    #[test]
    fn delivers_received_outputs() {
        let mut configuration_server_pools = ConfigurationServerPools::new();
        let mut async_configuration_server = async_configuration_server(&mut configuration_server_pools);
        let registrar_query = TestMessage::new(MetaAmsProtocolDataUnitType::RegistrarQuery, VENTURE_NUMBER, 0, 3, 9, b"host:21\0");
        let mut buffer = [0u8; 256];

        async_configuration_server.lower_mut().push(&registrar_query.buffer[..registrar_query.length], 21);

        assert_eq!(block_on(async_configuration_server.transport_indication(&mut buffer)), Ok(()));
        assert_eq!(async_configuration_server.lower().sent.message(0).destination, 21);
        assert_eq!(async_configuration_server.lower().sent.message(0).meta_ams_protocol_data_unit_type(), MetaAmsProtocolDataUnitType::RegistrarUnknown);

        async_configuration_server.lower_mut().receive_failing = true;

        assert_eq!(block_on(async_configuration_server.transport_indication(&mut buffer)), Err(AsyncConfigurationServerError::LowerError(TestIoError::Rejected)));
    }

    #[test]
    fn reports_failed_transmission() {
        let mut configuration_server_pools = ConfigurationServerPools::new();
        let mut async_configuration_server = async_configuration_server(&mut configuration_server_pools);

        async_configuration_server.lower_mut().sent.failing = true;

        assert_eq!(block_on(async_configuration_server.expire_timers()), Ok(()));
        assert_eq!(async_configuration_server.user().indications[0], Some(MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::TransmissionFailed))));
    }

    #[test]
    fn passes_through_configuration_server_errors() {
        let mut noted_registrars: [Option<NotedCellRegistrar<u32>>; 1] = [None];
        let mut outbox_buffer = [0u8; 4];
        let mut transmissions: [Option<Transmission<u32>>; 1] = [None];
        let mut indications: [Option<MetaAmsIndication>; 1] = [None];
        let configuration_server_state = ConfigurationServerState::new(0, &mut noted_registrars, Duration::ZERO);
        let outbox = Outbox::new(&mut outbox_buffer, &mut transmissions, &mut indications);
        let configuration_server = ConfigurationServer::new(TestManagementInformationBase, TestClock { now: Duration::ZERO }, configuration_server_state, meta_ams_configuration(true), outbox);
        let mut async_configuration_server = AsyncConfigurationServer::new(configuration_server, TestTransport::new(CONFIGURATION_SERVER_ADDRESS), RecordingMetaAmsUser::default());

        assert!(matches!(block_on(async_configuration_server.expire_timers()), Err(AsyncConfigurationServerError::ConfigurationServerError(_))));
    }

    #[test]
    fn passes_through_user_errors() {
        let mut configuration_server_pools = ConfigurationServerPools::new();
        let mut async_configuration_server = async_configuration_server(&mut configuration_server_pools);

        async_configuration_server.lower_mut().sent.failing = true;
        async_configuration_server.user_mut().failing = true;

        assert_eq!(block_on(async_configuration_server.expire_timers()), Err(AsyncConfigurationServerError::UserError(TestIoError::Rejected)));
    }

    #[test]
    fn runs_until_lower_error() {
        let mut configuration_server_pools = ConfigurationServerPools::new();
        let mut async_configuration_server = async_configuration_server(&mut configuration_server_pools);
        let registrar_query = TestMessage::new(MetaAmsProtocolDataUnitType::RegistrarQuery, VENTURE_NUMBER, 0, 3, 9, b"host:21\0");
        let mut buffer = [0u8; 256];

        async_configuration_server.lower_mut().pending_when_empty = false;
        async_configuration_server.lower_mut().push(&registrar_query.buffer[..registrar_query.length], 21);

        assert_eq!(block_on(async_configuration_server.run(&mut buffer)), AsyncConfigurationServerError::LowerError(TestIoError::Exhausted));
        assert_eq!(async_configuration_server.lower().sent.message(0).destination, 21);
    }

    #[test]
    fn runs_expirations() {
        let mut configuration_server_pools = ConfigurationServerPools::new();
        let mut async_configuration_server = async_configuration_server(&mut configuration_server_pools);
        let mut buffer = [0u8; 256];

        async_configuration_server.lower_mut().sent.failing = true;
        async_configuration_server.user_mut().failing = true;

        assert_eq!(block_on(async_configuration_server.run(&mut buffer)), AsyncConfigurationServerError::UserError(TestIoError::Rejected));
        assert_eq!(async_configuration_server.configuration_server().clock.now, Duration::ZERO);
    }

    #[test]
    fn delivers_the_error_of_each_expiration_while_running() {
        let mut noted_registrars: [Option<NotedCellRegistrar<u32>>; 1] = [None];
        let mut outbox_buffer = [0u8; 4];
        let mut transmissions: [Option<Transmission<u32>>; 1] = [None];
        let mut indications: [Option<MetaAmsIndication>; 1] = [None];
        let configuration_server_state = ConfigurationServerState::new(0, &mut noted_registrars, Duration::ZERO);
        let outbox = Outbox::new(&mut outbox_buffer, &mut transmissions, &mut indications);
        let configuration_server = ConfigurationServer::new(TestManagementInformationBase, TestClock { now: Duration::ZERO }, configuration_server_state, meta_ams_configuration(true), outbox);
        let mut async_configuration_server = AsyncConfigurationServer::new(configuration_server, TestTransport::new(CONFIGURATION_SERVER_ADDRESS), RecordingMetaAmsUser::default());
        let mut buffer = [0u8; 256];

        assert_eq!(block_on(async_configuration_server.run(&mut buffer)), AsyncConfigurationServerError::UserError(TestIoError::Rejected));
        assert_eq!(async_configuration_server.user().provider_errors, PROVIDER_ERRORS_CAPACITY);
        assert!(async_configuration_server.configuration_server().clock.now > Duration::ZERO);
    }

    #[test]
    fn exposes_accessors() {
        let mut configuration_server_pools = ConfigurationServerPools::new();
        let mut async_configuration_server = async_configuration_server(&mut configuration_server_pools);

        async_configuration_server.configuration_server_mut().clock.now = Duration::from_secs(1);
        async_configuration_server.lower_mut().sent.failing = true;
        async_configuration_server.user_mut().failing = true;

        assert_eq!(async_configuration_server.configuration_server().clock.now, Duration::from_secs(1));
        assert!(async_configuration_server.lower().sent.failing);
        assert!(async_configuration_server.user().failing);
    }
}
