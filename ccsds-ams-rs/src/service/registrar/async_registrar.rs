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

pub use crate::service::registrar::AsyncRegistrarError;
pub use crate::service::registrar::registrar::Registrar;

use crate::function::MetaAmsIndication;
use crate::function::management_information_base::RegistrarManagementInformationBase;
use crate::service::module::Clock;
use crate::service::registrar::RegistrarError;
use crate::service::registrar::registrar::RegistrarOutput;
use crate::service::registrar::registrar::RegistrarOutputs;
use crate::service::transport_service::transport_indication::TransportIndication;
use crate::service::transport_service::transport_request::TransportRequest;

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
enum Event<'b, Address> {
    TransportIndication(TransportIndication<'b, Address>),
    Expiration,
}

/// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
pub struct AsyncRegistrar<'s, ManagementInformationBase, RegistrarClock, Address, Lower, User> {
    registrar: Registrar<'s, ManagementInformationBase, RegistrarClock, Address>,
    lower: Lower,
    user: User,
}

impl<'s, ManagementInformationBase, RegistrarClock, Address, Lower, User> AsyncRegistrar<'s, ManagementInformationBase, RegistrarClock, Address, Lower, User>
where
    ManagementInformationBase: RegistrarManagementInformationBase<Address = Address>,
    RegistrarClock: Clock + Alarm<Instant = Duration>,
    Address: Clone + PartialEq,
    Lower: for<'a> Deliver<TransportRequest<'a, Address>> + for<'b> Receive<Item<'b> = TransportIndication<'b, Address>>,
    User: Deliver<MetaAmsIndication>,
{
    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub fn new(registrar: Registrar<'s, ManagementInformationBase, RegistrarClock, Address>, lower: Lower, user: User) -> Self {
        Self {
            registrar,
            lower,
            user,
        }
    }

    pub fn registrar(&self) -> &Registrar<'s, ManagementInformationBase, RegistrarClock, Address> {
        &self.registrar
    }

    pub fn registrar_mut(&mut self) -> &mut Registrar<'s, ManagementInformationBase, RegistrarClock, Address> {
        &mut self.registrar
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
    pub async fn transport_indication(&mut self, buffer: &mut [u8]) -> Result<(), AsyncRegistrarError<ManagementInformationBase::Error, Lower::Error, User::Error>> {
        let transport_indication = match self.lower.receive(buffer).await {
            Ok(transport_indication) => transport_indication,
            Err(lower_error) => return Err(AsyncRegistrarError::LowerError(lower_error)),
        };

        let registrar_outputs = self.registrar.transport_indication(transport_indication);

        Self::deliver(registrar_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub async fn expire_timers(&mut self) -> Result<(), AsyncRegistrarError<ManagementInformationBase::Error, Lower::Error, User::Error>> {
        let registrar_outputs = self.registrar.expire_timers();

        Self::deliver(registrar_outputs, &mut self.lower, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    pub async fn run(&mut self, transport_buffer: &mut [u8]) -> AsyncRegistrarError<ManagementInformationBase::Error, Lower::Error, User::Error>
    where
        User: Deliver<RegistrarError<ManagementInformationBase::Error>>,
    {
        let mut failed_expiration = FailedExpiration::new();

        loop {
            let next_expiration = self.registrar.next_expiration();
            let awaited_expiration = failed_expiration.awaited(next_expiration);
            let mut deliver_provider_errors = DeliverProviderErrors::new();

            let event = {
                let transport_indication = pin!(self.lower.receive(&mut *transport_buffer));
                let expiration = pin!(Self::wait_until(&mut self.registrar.clock, awaited_expiration));

                match select2(transport_indication, expiration).await {
                    Selected2::First(Ok(transport_indication)) => Event::TransportIndication(transport_indication),
                    Selected2::First(Err(lower_error)) => return AsyncRegistrarError::LowerError(lower_error),
                    Selected2::Second(()) => Event::Expiration,
                }
            };

            let is_expiration = matches!(event, Event::Expiration);

            let result = match event {
                Event::TransportIndication(transport_indication) => {
                    let registrar_outputs = self.registrar.transport_indication(transport_indication);

                    Self::deliver(registrar_outputs, &mut self.lower, &mut self.user, &mut deliver_provider_errors).await
                },
                Event::Expiration => Self::deliver(self.registrar.expire_timers(), &mut self.lower, &mut self.user, &mut deliver_provider_errors).await,
            };

            if let Err(async_registrar_error) = result {
                return async_registrar_error;
            }

            if !is_expiration {
                failed_expiration.reset();
            } else if deliver_provider_errors.count() > 0 {
                failed_expiration.record(next_expiration);
            }
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    async fn wait_until(clock: &mut RegistrarClock, next_expiration: Option<Duration>) {
        match next_expiration {
            Some(next_expiration) => clock.wait_until(next_expiration).await,
            None => pending().await,
        }
    }

    /// CCSDS 735.1-B-1 - 4.2 Meta-AMS Configuration Procedures
    async fn deliver<Handler: HandleProviderError<RegistrarError<ManagementInformationBase::Error>, User>>(mut registrar_outputs: RegistrarOutputs<'_, 's, Address, ManagementInformationBase::Error>, lower: &mut Lower, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), AsyncRegistrarError<ManagementInformationBase::Error, Lower::Error, User::Error>> {
        loop {
            let registrar_output = match registrar_outputs.poll() {
                Ok(Some(registrar_output)) => registrar_output,
                Ok(None) => return Ok(()),
                Err(registrar_error) => match provider_error_handler.handle(registrar_error, user).await {
                    Ok(Polling::Continue) => continue,
                    Ok(Polling::Stop) => return Ok(()),
                    Err(unhandled_error) => return Err(AsyncRegistrarError::from(unhandled_error)),
                },
            };

            let transmitted = match registrar_output {
                RegistrarOutput::TransportRequest(transport_request) => lower.deliver(transport_request).await.is_ok(),
                RegistrarOutput::MetaAmsIndication(meta_ams_indication) => {
                    if let Err(user_error) = user.deliver(meta_ams_indication).await {
                        return Err(AsyncRegistrarError::UserError(user_error));
                    }

                    true
                },
            };

            if !transmitted {
                let meta_ams_indication = registrar_outputs.transmission_failed();

                if let Err(user_error) = user.deliver(meta_ams_indication).await {
                    return Err(AsyncRegistrarError::UserError(user_error));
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
    use crate::function::registrar_state::NotedRegistrar;
    use crate::function::registrar_state::RegisteredModule;
    use crate::function::registrar_state::RegistrarStatus;
    use crate::function::registrar_state::registrar_state::RegistrarState;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestMessage;
    use crate::function::test::VENTURE_NUMBER;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
    use crate::service::registrar::AsyncRegistrarError;
    use crate::service::registrar::async_registrar::AsyncRegistrar;
    use crate::service::registrar::registrar::Registrar;
    use crate::service::test::CONFIGURATION_SERVER_ADDRESS;
    use crate::service::test::PROVIDER_ERRORS_CAPACITY;
    use crate::service::test::RecordingMetaAmsUser;
    use crate::service::test::REGISTRAR_ADDRESS;
    use crate::service::test::REGISTRAR_ENDPOINT_NAME;
    use crate::service::test::RegistrarPools;
    use crate::service::test::TestClock;
    use crate::service::test::TestIoError;
    use crate::service::test::TestTransport;
    use crate::service::test::meta_ams_configuration;

    type TestAsyncRegistrar<'s> = AsyncRegistrar<'s, TestManagementInformationBase, TestClock, u32, TestTransport, RecordingMetaAmsUser>;

    fn async_registrar(registrar_pools: &mut RegistrarPools) -> TestAsyncRegistrar<'_> {
        AsyncRegistrar::new(registrar_pools.registrar(0), TestTransport::new(REGISTRAR_ADDRESS), RecordingMetaAmsUser::default())
    }

    #[test]
    fn expires_timers() {
        let mut registrar_pools = RegistrarPools::new();
        let mut async_registrar = async_registrar(&mut registrar_pools);

        assert_eq!(block_on(async_registrar.expire_timers()), Ok(()));
        assert_eq!(async_registrar.lower().sent.count(), 1);
        assert_eq!(async_registrar.lower().sent.message(0).destination, CONFIGURATION_SERVER_ADDRESS);
        assert_eq!(async_registrar.lower().sent.message(0).meta_ams_protocol_data_unit_type(), MetaAmsProtocolDataUnitType::AnnounceRegistrar);
    }

    #[test]
    fn delivers_received_outputs() {
        let mut registrar_pools = RegistrarPools::new();
        let mut async_registrar = async_registrar(&mut registrar_pools);
        let registrar_noted = TestMessage::new(MetaAmsProtocolDataUnitType::RegistrarNoted, 0, 0, 0, 0, &[]);
        let mut buffer = [0u8; 256];

        assert_eq!(block_on(async_registrar.expire_timers()), Ok(()));

        async_registrar.registrar_mut().clock.now = Duration::from_secs(5);

        assert_eq!(block_on(async_registrar.expire_timers()), Ok(()));

        async_registrar.lower_mut().push(&registrar_noted.buffer[..registrar_noted.length], 11);

        assert_eq!(block_on(async_registrar.transport_indication(&mut buffer)), Ok(()));
        assert_eq!(async_registrar.registrar().registrar_state.status, RegistrarStatus::Running);
        assert_eq!(async_registrar.registrar().registrar_state.configuration_server_address, Some(11));

        async_registrar.lower_mut().receive_failing = true;

        assert_eq!(block_on(async_registrar.transport_indication(&mut buffer)), Err(AsyncRegistrarError::LowerError(TestIoError::Rejected)));
    }

    #[test]
    fn reports_failed_transmission() {
        let mut registrar_pools = RegistrarPools::new();
        let mut async_registrar = async_registrar(&mut registrar_pools);

        async_registrar.lower_mut().sent.failing = true;

        assert_eq!(block_on(async_registrar.expire_timers()), Ok(()));
        assert_eq!(async_registrar.user().indications[0], Some(MetaAmsIndication::FaultIndication(FaultIndication::new(FaultExpression::TransmissionFailed))));
    }

    #[test]
    fn passes_through_registrar_errors() {
        let mut registered_modules: [Option<RegisteredModule<u32>>; 1] = [None];
        let mut noted_registrars: [Option<NotedRegistrar<u32>>; 1] = [None];
        let mut outbox_buffer = [0u8; 4];
        let mut transmissions: [Option<Transmission<u32>>; 1] = [None];
        let mut indications: [Option<MetaAmsIndication>; 1] = [None];
        let registrar_state = RegistrarState::new(VENTURE_NUMBER, 0, REGISTRAR_ENDPOINT_NAME, &mut registered_modules, &mut noted_registrars, Duration::ZERO);
        let outbox = Outbox::new(&mut outbox_buffer, &mut transmissions, &mut indications);
        let registrar = Registrar::new(TestManagementInformationBase, TestClock { now: Duration::ZERO }, registrar_state, meta_ams_configuration(true), outbox);
        let mut async_registrar = AsyncRegistrar::new(registrar, TestTransport::new(REGISTRAR_ADDRESS), RecordingMetaAmsUser::default());

        assert!(matches!(block_on(async_registrar.expire_timers()), Err(AsyncRegistrarError::RegistrarError(_))));
    }

    #[test]
    fn passes_through_user_errors() {
        let mut registrar_pools = RegistrarPools::new();
        let mut async_registrar = async_registrar(&mut registrar_pools);

        async_registrar.lower_mut().sent.failing = true;
        async_registrar.user_mut().failing = true;

        assert_eq!(block_on(async_registrar.expire_timers()), Err(AsyncRegistrarError::UserError(TestIoError::Rejected)));
    }

    #[test]
    fn runs_until_lower_error() {
        let mut registrar_pools = RegistrarPools::new();
        let mut async_registrar = async_registrar(&mut registrar_pools);
        let registrar_noted = TestMessage::new(MetaAmsProtocolDataUnitType::RegistrarNoted, 0, 0, 0, 0, &[]);
        let mut buffer = [0u8; 256];

        async_registrar.lower_mut().pending_when_empty = false;
        async_registrar.lower_mut().push(&registrar_noted.buffer[..registrar_noted.length], 10);

        assert_eq!(block_on(async_registrar.run(&mut buffer)), AsyncRegistrarError::LowerError(TestIoError::Exhausted));
        assert_eq!(async_registrar.registrar().registrar_state.configuration_server_address, Some(10));
    }

    #[test]
    fn runs_expirations() {
        let mut registrar_pools = RegistrarPools::new();
        let mut async_registrar = async_registrar(&mut registrar_pools);
        let mut buffer = [0u8; 256];

        async_registrar.lower_mut().sent.failing = true;
        async_registrar.user_mut().failing = true;

        assert_eq!(block_on(async_registrar.run(&mut buffer)), AsyncRegistrarError::UserError(TestIoError::Rejected));
        assert_eq!(async_registrar.registrar().clock.now, Duration::ZERO);
    }

    #[test]
    fn delivers_the_error_of_each_expiration_while_running() {
        let mut registered_modules: [Option<RegisteredModule<u32>>; 1] = [None];
        let mut noted_registrars: [Option<NotedRegistrar<u32>>; 1] = [None];
        let mut outbox_buffer = [0u8; 4];
        let mut transmissions: [Option<Transmission<u32>>; 1] = [None];
        let mut indications: [Option<MetaAmsIndication>; 1] = [None];
        let registrar_state = RegistrarState::new(VENTURE_NUMBER, 0, REGISTRAR_ENDPOINT_NAME, &mut registered_modules, &mut noted_registrars, Duration::ZERO);
        let outbox = Outbox::new(&mut outbox_buffer, &mut transmissions, &mut indications);
        let registrar = Registrar::new(TestManagementInformationBase, TestClock { now: Duration::ZERO }, registrar_state, meta_ams_configuration(true), outbox);
        let mut async_registrar = AsyncRegistrar::new(registrar, TestTransport::new(REGISTRAR_ADDRESS), RecordingMetaAmsUser::default());
        let mut buffer = [0u8; 256];

        assert_eq!(block_on(async_registrar.run(&mut buffer)), AsyncRegistrarError::UserError(TestIoError::Rejected));
        assert_eq!(async_registrar.user().provider_errors, PROVIDER_ERRORS_CAPACITY);
        assert!(async_registrar.registrar().clock.now > Duration::ZERO);
    }

    #[test]
    fn exposes_accessors() {
        let mut registrar_pools = RegistrarPools::new();
        let mut async_registrar = async_registrar(&mut registrar_pools);

        async_registrar.registrar_mut().clock.now = Duration::from_secs(1);
        async_registrar.lower_mut().sent.failing = true;
        async_registrar.user_mut().failing = true;

        assert_eq!(async_registrar.registrar().clock.now, Duration::from_secs(1));
        assert!(async_registrar.lower().sent.failing);
        assert!(async_registrar.user().failing);
    }
}
