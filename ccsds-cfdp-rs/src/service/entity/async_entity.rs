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
use ccsds_io_rs::select::Selected4;
use ccsds_io_rs::select::select4;

pub use crate::service::entity::AsyncEntityError;
pub use crate::service::entity::EntityInput;
pub use crate::service::entity::entity::Entity;

use crate::function::management_information_base::ManagementInformationBase;
use crate::function::transaction::FaultLogEntry;
use crate::function::virtual_filestore::VirtualFilestoreRequest;
use crate::function::virtual_filestore::VirtualFilestoreResult;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::ResponseRequired;
use crate::service::cfdp_service::Indication;
use crate::service::cfdp_service::TransactionIdentifier;
use crate::service::cfdp_service::cancel_request::CancelRequest;
use crate::service::cfdp_service::put_request::PutRequest;
use crate::service::cfdp_service::report_request::ReportRequest;
use crate::service::cfdp_service::resume_request::ResumeRequest;
use crate::service::cfdp_service::suspend_request::SuspendRequest;
use crate::service::entity::Clock;
use crate::service::entity::EntityError;
use crate::service::entity::EntityOutput;
use crate::service::entity::entity::EntityOutputs;
use crate::service::unitdata_transfer_service::unitdata_indication::UnitdataIndication;
use crate::service::unitdata_transfer_service::unitdata_request::UnitdataRequest;

/// CCSDS 727.0-B-5 - 4.6 Copy File Procedures
enum Event<'b, Address> {
    EntityInput(EntityInput<'b>),
    UnitdataIndication(UnitdataIndication<'b, Address>),
    VirtualFilestoreResult(VirtualFilestoreResult<'b>),
    Expiration,
}

/// CCSDS 727.0-B-5 - 4.6 Copy File Procedures
pub struct AsyncEntity<'s, Mib, EntityClock, Lower, VirtualFilestore, User> {
    entity: Entity<'s, Mib, EntityClock>,
    lower: Lower,
    virtual_filestore: VirtualFilestore,
    user: User,
}

impl<'s, Mib, EntityClock, Lower, VirtualFilestore, User> AsyncEntity<'s, Mib, EntityClock, Lower, VirtualFilestore, User>
where
    Mib: ManagementInformationBase,
    EntityClock: Clock + Alarm<Instant = Duration>,
    Lower: for<'a> Deliver<UnitdataRequest<'a, Mib::Address>> + for<'b> Receive<Item<'b> = UnitdataIndication<'b, Mib::Address>>,
    VirtualFilestore: for<'a> Deliver<VirtualFilestoreRequest<'a>> + for<'b> Receive<Item<'b> = VirtualFilestoreResult<'b>>,
    User: for<'a> Deliver<Indication<'a>> + Deliver<FaultLogEntry>,
{
    /// CCSDS 727.0-B-5 - 4.6 Copy File Procedures
    pub fn new(entity: Entity<'s, Mib, EntityClock>, lower: Lower, virtual_filestore: VirtualFilestore, user: User) -> Self {
        Self {
            entity,
            lower,
            virtual_filestore,
            user,
        }
    }

    pub fn entity(&self) -> &Entity<'s, Mib, EntityClock> {
        &self.entity
    }

    pub fn entity_mut(&mut self) -> &mut Entity<'s, Mib, EntityClock> {
        &mut self.entity
    }

    pub fn lower(&self) -> &Lower {
        &self.lower
    }

    pub fn lower_mut(&mut self) -> &mut Lower {
        &mut self.lower
    }

    pub fn virtual_filestore(&self) -> &VirtualFilestore {
        &self.virtual_filestore
    }

    pub fn virtual_filestore_mut(&mut self) -> &mut VirtualFilestore {
        &mut self.virtual_filestore
    }

    pub fn user(&self) -> &User {
        &self.user
    }

    pub fn user_mut(&mut self) -> &mut User {
        &mut self.user
    }

    /// CCSDS 727.0-B-5 - 4.3 Put Procedures
    pub async fn put_request(&mut self, put_request: PutRequest<'_>) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        let entity_outputs = self.entity.put_request(put_request);

        Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 727.0-B-5 - 3.4.2 Cancel.request
    pub async fn cancel_request(&mut self, cancel_request: CancelRequest) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        let entity_outputs = self.entity.cancel_request(cancel_request);

        Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// Abandons a transaction at the request of the user, without issuing any PDU for it.
    pub async fn abandon(&mut self, transaction_identifier: TransactionIdentifier) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        let entity_outputs = self.entity.abandon(transaction_identifier);

        Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 727.0-B-5 - 3.4.3 Suspend.request
    pub async fn suspend_request(&mut self, suspend_request: SuspendRequest) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        let entity_outputs = self.entity.suspend_request(suspend_request);

        Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 727.0-B-5 - 4.6.7 Resume Procedures
    pub async fn resume_request(&mut self, resume_request: ResumeRequest) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        let entity_outputs = self.entity.resume_request(resume_request);

        Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 727.0-B-5 - 4.6.8 Report Procedures
    pub async fn report_request(&mut self, report_request: ReportRequest) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        let entity_outputs = self.entity.report_request(report_request);

        Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 727.0-B-5 - 4.6.4.5 Incremental Lost Segment Detection Procedures at the Sending Entity
    pub async fn prompt(&mut self, transaction_identifier: TransactionIdentifier, response_required: ResponseRequired) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        let entity_outputs = self.entity.prompt(transaction_identifier, response_required);

        Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 727.0-B-5 - 4.6.4.4.4 Asynchronous
    pub async fn issue_negative_acknowledgment(&mut self, transaction_identifier: TransactionIdentifier) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        let entity_outputs = self.entity.issue_negative_acknowledgment(transaction_identifier);

        Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 727.0-B-5 - 4.12.2.3 Transmission Opportunity Procedures
    pub async fn start_transmission(&mut self, remote_entity_identifier: u64) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        let entity_outputs = self.entity.start_transmission(remote_entity_identifier);

        Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 727.0-B-5 - 4.12.2.1 Transmission Opportunity Procedures
    pub async fn stop_transmission(&mut self, remote_entity_identifier: u64) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        let entity_outputs = self.entity.stop_transmission(remote_entity_identifier);

        Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 727.0-B-5 - 4.12.2.8 Reception Opportunity Procedures
    pub async fn start_reception(&mut self, remote_entity_identifier: u64) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        let entity_outputs = self.entity.start_reception(remote_entity_identifier);

        Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 727.0-B-5 - 4.12.2.6 Reception Opportunity Procedures
    pub async fn stop_reception(&mut self, remote_entity_identifier: u64) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        let entity_outputs = self.entity.stop_reception(remote_entity_identifier);

        Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
    pub async fn expire_timers(&mut self) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        let entity_outputs = self.entity.expire_timers();

        Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 727.0-B-5 - 4.5.4 PDU Forwarding Procedures
    pub async fn unitdata_indication(&mut self, buffer: &mut [u8]) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        let unitdata_indication = match self.lower.receive(buffer).await {
            Ok(unitdata_indication) => unitdata_indication,
            Err(lower_error) => return Err(AsyncEntityError::LowerError(lower_error)),
        };

        let entity_outputs = self.entity.unitdata_indication(unitdata_indication);

        Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 727.0-B-5 - 2.2.4 Filestore
    pub async fn virtual_filestore_result(&mut self, buffer: &mut [u8]) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        let virtual_filestore_result = match self.virtual_filestore.receive(buffer).await {
            Ok(virtual_filestore_result) => virtual_filestore_result,
            Err(virtual_filestore_error) => return Err(AsyncEntityError::VirtualFilestoreError(virtual_filestore_error)),
        };

        let entity_outputs = self.entity.virtual_filestore_result(virtual_filestore_result);

        Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut ReturnProviderErrors).await
    }

    /// CCSDS 727.0-B-5 - 4.6 Copy File Procedures
    pub async fn input(&mut self, entity_input: EntityInput<'_>) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        self.apply(entity_input, &mut ReturnProviderErrors).await
    }

    /// CCSDS 727.0-B-5 - 4.6 Copy File Procedures
    pub async fn run<Inputs>(&mut self, inputs: &mut Inputs, input_buffer: &mut [u8], unitdata_buffer: &mut [u8], virtual_filestore_buffer: &mut [u8]) -> AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error, Inputs::Error>
    where
        Inputs: for<'b> Receive<Item<'b> = EntityInput<'b>>,
        User: Deliver<EntityError>,
    {
        let mut failed_expiration = FailedExpiration::new();

        loop {
            let next_expiration = self.entity.next_expiration();
            let awaited_expiration = failed_expiration.awaited(next_expiration);
            let mut deliver_provider_errors = DeliverProviderErrors::new();

            let event = {
                let entity_input = pin!(inputs.receive(&mut *input_buffer));
                let unitdata_indication = pin!(self.lower.receive(&mut *unitdata_buffer));
                let virtual_filestore_result = pin!(self.virtual_filestore.receive(&mut *virtual_filestore_buffer));
                let expiration = pin!(Self::wait_until(&mut self.entity.clock, awaited_expiration));

                match select4(entity_input, unitdata_indication, virtual_filestore_result, expiration).await {
                    Selected4::First(Ok(entity_input)) => Event::EntityInput(entity_input),
                    Selected4::First(Err(input_error)) => return AsyncEntityError::InputError(input_error),
                    Selected4::Second(Ok(unitdata_indication)) => Event::UnitdataIndication(unitdata_indication),
                    Selected4::Second(Err(lower_error)) => return AsyncEntityError::LowerError(lower_error),
                    Selected4::Third(Ok(virtual_filestore_result)) => Event::VirtualFilestoreResult(virtual_filestore_result),
                    Selected4::Third(Err(virtual_filestore_error)) => return AsyncEntityError::VirtualFilestoreError(virtual_filestore_error),
                    Selected4::Fourth(()) => Event::Expiration,
                }
            };

            let is_expiration = matches!(event, Event::Expiration);

            let result = match event {
                Event::EntityInput(entity_input) => self.apply(entity_input, &mut deliver_provider_errors).await,
                Event::UnitdataIndication(unitdata_indication) => {
                    let entity_outputs = self.entity.unitdata_indication(unitdata_indication);

                    Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut deliver_provider_errors).await
                },
                Event::VirtualFilestoreResult(virtual_filestore_result) => {
                    let entity_outputs = self.entity.virtual_filestore_result(virtual_filestore_result);

                    Self::deliver(entity_outputs, &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut deliver_provider_errors).await
                },
                Event::Expiration => Self::deliver(self.entity.expire_timers(), &mut self.lower, &mut self.virtual_filestore, &mut self.user, &mut deliver_provider_errors).await,
            };

            if let Err(async_entity_error) = result {
                return match async_entity_error {
                    AsyncEntityError::EntityError(entity_error) => AsyncEntityError::EntityError(entity_error),
                    AsyncEntityError::LowerError(lower_error) => AsyncEntityError::LowerError(lower_error),
                    AsyncEntityError::VirtualFilestoreError(virtual_filestore_error) => AsyncEntityError::VirtualFilestoreError(virtual_filestore_error),
                    AsyncEntityError::UserError(user_error) => AsyncEntityError::UserError(user_error),
                };
            }

            if !is_expiration {
                failed_expiration.reset();
            } else if deliver_provider_errors.count() > 0 {
                failed_expiration.record(next_expiration);
            }
        }
    }

    /// CCSDS 727.0-B-5 - 4.6 Copy File Procedures
    async fn apply<Handler: HandleProviderError<EntityError, User>>(&mut self, entity_input: EntityInput<'_>, provider_error_handler: &mut Handler) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        match entity_input {
            EntityInput::PutRequest(put_request) => Self::deliver(self.entity.put_request(put_request), &mut self.lower, &mut self.virtual_filestore, &mut self.user, provider_error_handler).await,
            EntityInput::CancelRequest(cancel_request) => Self::deliver(self.entity.cancel_request(cancel_request), &mut self.lower, &mut self.virtual_filestore, &mut self.user, provider_error_handler).await,
            EntityInput::Abandon(transaction_identifier) => Self::deliver(self.entity.abandon(transaction_identifier), &mut self.lower, &mut self.virtual_filestore, &mut self.user, provider_error_handler).await,
            EntityInput::SuspendRequest(suspend_request) => Self::deliver(self.entity.suspend_request(suspend_request), &mut self.lower, &mut self.virtual_filestore, &mut self.user, provider_error_handler).await,
            EntityInput::ResumeRequest(resume_request) => Self::deliver(self.entity.resume_request(resume_request), &mut self.lower, &mut self.virtual_filestore, &mut self.user, provider_error_handler).await,
            EntityInput::ReportRequest(report_request) => Self::deliver(self.entity.report_request(report_request), &mut self.lower, &mut self.virtual_filestore, &mut self.user, provider_error_handler).await,
            EntityInput::Prompt { transaction_identifier, response_required } => Self::deliver(self.entity.prompt(transaction_identifier, response_required), &mut self.lower, &mut self.virtual_filestore, &mut self.user, provider_error_handler).await,
            EntityInput::IssueNegativeAcknowledgment(transaction_identifier) => Self::deliver(self.entity.issue_negative_acknowledgment(transaction_identifier), &mut self.lower, &mut self.virtual_filestore, &mut self.user, provider_error_handler).await,
            EntityInput::StartTransmission(remote_entity_identifier) => Self::deliver(self.entity.start_transmission(remote_entity_identifier), &mut self.lower, &mut self.virtual_filestore, &mut self.user, provider_error_handler).await,
            EntityInput::StopTransmission(remote_entity_identifier) => Self::deliver(self.entity.stop_transmission(remote_entity_identifier), &mut self.lower, &mut self.virtual_filestore, &mut self.user, provider_error_handler).await,
            EntityInput::StartReception(remote_entity_identifier) => Self::deliver(self.entity.start_reception(remote_entity_identifier), &mut self.lower, &mut self.virtual_filestore, &mut self.user, provider_error_handler).await,
            EntityInput::StopReception(remote_entity_identifier) => Self::deliver(self.entity.stop_reception(remote_entity_identifier), &mut self.lower, &mut self.virtual_filestore, &mut self.user, provider_error_handler).await,
        }
    }

    /// CCSDS 727.0-B-5 - 4.6 Copy File Procedures
    async fn wait_until(clock: &mut EntityClock, next_expiration: Option<Duration>) {
        match next_expiration {
            Some(next_expiration) => clock.wait_until(next_expiration).await,
            None => pending().await,
        }
    }

    /// CCSDS 727.0-B-5 - 4.6 Copy File Procedures
    async fn deliver<Handler: HandleProviderError<EntityError, User>>(mut entity_outputs: EntityOutputs<'_, 's, '_, Mib, EntityClock>, lower: &mut Lower, virtual_filestore: &mut VirtualFilestore, user: &mut User, provider_error_handler: &mut Handler) -> Result<(), AsyncEntityError<Lower::Error, VirtualFilestore::Error, User::Error>> {
        loop {
            let entity_output = match entity_outputs.poll() {
                Ok(Some(entity_output)) => entity_output,
                Ok(None) => return Ok(()),
                Err(entity_error) => match provider_error_handler.handle(entity_error, user).await {
                    Ok(Polling::Continue) => continue,
                    Ok(Polling::Stop) => return Ok(()),
                    Err(unhandled_error) => return Err(AsyncEntityError::from(unhandled_error)),
                },
            };

            match entity_output {
                EntityOutput::UnitdataRequest(unitdata_request) => {
                    if let Err(lower_error) = lower.deliver(unitdata_request).await {
                        return Err(AsyncEntityError::LowerError(lower_error));
                    }
                },
                EntityOutput::Indication(indication) => {
                    if let Err(user_error) = user.deliver(indication).await {
                        return Err(AsyncEntityError::UserError(user_error));
                    }
                },
                EntityOutput::VirtualFilestoreRequest(virtual_filestore_request) => {
                    if let Err(virtual_filestore_error) = virtual_filestore.deliver(virtual_filestore_request).await {
                        return Err(AsyncEntityError::VirtualFilestoreError(virtual_filestore_error));
                    }
                },
                EntityOutput::FaultLogEntry(fault_log_entry) => {
                    if let Err(user_error) = user.deliver(fault_log_entry).await {
                        return Err(AsyncEntityError::UserError(user_error));
                    }
                },
            }
        }
    }
}

#[cfg(test)]
mod test {
    use core::cell::Cell;
    use core::time::Duration;

    use ccsds_io_rs::test_support::block_on;

    use crate::function::ProcedureError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::CfdpProtocolDataUnitError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::prompt::ResponseRequired;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::TransmissionMode;
    use crate::service::async_test_support::Exhausted;
    use crate::service::async_test_support::Link;
    use crate::service::async_test_support::Rejected;
    use crate::service::async_test_support::TestInputs;
    use crate::service::async_test_support::async_entity;
    use crate::service::cfdp_service::TransactionIdentifier;
    use crate::service::cfdp_service::cancel_request::CancelRequest;
    use crate::service::cfdp_service::report_request::ReportRequest;
    use crate::service::cfdp_service::resume_request::ResumeRequest;
    use crate::service::cfdp_service::suspend_request::SuspendRequest;
    use crate::service::entity::AsyncEntityError;
    use crate::service::entity::EntityError;
    use crate::service::entity::EntityInput;
    use crate::service::test_support::file_request;

    const TRANSACTION_IDENTIFIER: TransactionIdentifier = TransactionIdentifier {
        source_entity_identifier: 1,
        transaction_sequence_number: 7,
    };

    #[test]
    fn expires_timers_while_running() {
        let (outgoing, incoming, finished) = (Link::new(), Link::new(), Cell::new(0));

        async_entity!(sender, 1, &outgoing, &incoming, &finished);

        let entity_inputs = [EntityInput::PutRequest(file_request(TransmissionMode::Acknowledged))];
        let mut inputs = TestInputs { entity_inputs: &entity_inputs, index: 0, finished: &finished, finished_at: 1 };

        assert_eq!(block_on(sender.run(&mut inputs, &mut [], &mut [0; 128], &mut [0; 128])), AsyncEntityError::InputError(Exhausted));
        assert_eq!(sender.user().condition_code, Some(ConditionCode::PositiveAcknowledgmentLimitReached));
        assert!(sender.user().fault_log_entries > 0);
        assert!(sender.entity().clock.now >= Duration::from_secs(20));
    }

    #[test]
    fn delivers_the_outputs_of_each_input() {
        let (outgoing, incoming, finished) = (Link::new(), Link::new(), Cell::new(0));

        async_entity!(sender, 1, &outgoing, &incoming, &finished);

        assert_eq!(block_on(sender.input(EntityInput::PutRequest(file_request(TransmissionMode::Acknowledged)))), Ok(()));
        assert_eq!(sender.user().indications, 1);
        assert_eq!(block_on(sender.virtual_filestore_result(&mut [0; 128])), Ok(()));
        assert_eq!(outgoing.count(), 1);
        assert_eq!(block_on(sender.input(EntityInput::StopTransmission(2))), Ok(()));
        assert_eq!(block_on(sender.virtual_filestore_result(&mut [0; 128])), Ok(()));

        let count = outgoing.count();

        assert_eq!(block_on(sender.input(EntityInput::Prompt { transaction_identifier: TRANSACTION_IDENTIFIER, response_required: ResponseRequired::KeepAlive })), Ok(()));
        assert_eq!(outgoing.count(), count);
        assert_eq!(block_on(sender.input(EntityInput::StartTransmission(2))), Ok(()));
        assert!(outgoing.count() > count);
        assert_eq!(block_on(sender.input(EntityInput::StopReception(2))), Ok(()));
        assert_eq!(block_on(sender.input(EntityInput::StartReception(2))), Ok(()));

        let indications = sender.user().indications;

        assert_eq!(block_on(sender.input(EntityInput::ReportRequest(ReportRequest::new(TRANSACTION_IDENTIFIER)))), Ok(()));
        assert_eq!(sender.user().indications, indications + 1);
        assert_eq!(block_on(sender.input(EntityInput::SuspendRequest(SuspendRequest::new(TRANSACTION_IDENTIFIER)))), Ok(()));
        assert_eq!(sender.user().indications, indications + 2);
        assert_eq!(block_on(sender.input(EntityInput::ResumeRequest(ResumeRequest::new(TRANSACTION_IDENTIFIER)))), Ok(()));
        assert_eq!(sender.user().indications, indications + 3);
        assert_eq!(block_on(sender.input(EntityInput::CancelRequest(CancelRequest::new(TRANSACTION_IDENTIFIER)))), Ok(()));
        assert!(sender.user().indications > indications + 3);
        assert_eq!(block_on(sender.expire_timers()), Ok(()));
    }

    #[test]
    fn abandons_a_transaction() {
        let (outgoing, incoming, finished) = (Link::new(), Link::new(), Cell::new(0));

        async_entity!(sender, 1, &outgoing, &incoming, &finished);

        assert_eq!(block_on(sender.put_request(file_request(TransmissionMode::Acknowledged))), Ok(()));

        let (count, indications) = (outgoing.count(), sender.user().indications);

        assert_eq!(block_on(sender.input(EntityInput::Abandon(TRANSACTION_IDENTIFIER))), Ok(()));
        assert_eq!(outgoing.count(), count);
        assert_eq!(sender.user().indications, indications + 1);
        assert_eq!(block_on(sender.abandon(TRANSACTION_IDENTIFIER)), Err(AsyncEntityError::EntityError(EntityError::ProcedureError(ProcedureError::UnknownTransaction))));
    }

    #[test]
    fn returns_entity_errors() {
        let (outgoing, incoming, finished) = (Link::new(), Link::new(), Cell::new(0));

        async_entity!(receiver, 2, &outgoing, &incoming, &finished);

        assert_eq!(block_on(receiver.input(EntityInput::IssueNegativeAcknowledgment(TRANSACTION_IDENTIFIER))), Err(AsyncEntityError::EntityError(EntityError::ProcedureError(ProcedureError::UnknownTransaction))));

        incoming.push(&[0]);

        assert_eq!(block_on(receiver.unitdata_indication(&mut [0; 128])), Err(AsyncEntityError::EntityError(EntityError::CfdpProtocolDataUnitError(CfdpProtocolDataUnitError::InvalidLength))));

        assert_eq!(receiver.user().entity_errors, 0);
    }

    #[test]
    fn delivers_entity_errors_while_running() {
        let (outgoing, incoming, finished) = (Link::new(), Link::new(), Cell::new(0));

        async_entity!(receiver, 2, &outgoing, &incoming, &finished);

        let entity_inputs = [EntityInput::IssueNegativeAcknowledgment(TRANSACTION_IDENTIFIER), EntityInput::SuspendRequest(SuspendRequest::new(TRANSACTION_IDENTIFIER))];
        let mut inputs = TestInputs { entity_inputs: &entity_inputs, index: 0, finished: &finished, finished_at: 0 };

        assert_eq!(block_on(receiver.run(&mut inputs, &mut [], &mut [0; 128], &mut [])), AsyncEntityError::InputError(Exhausted));
        assert_eq!(receiver.user().entity_errors, 2);
    }

    #[test]
    fn delivers_the_errors_of_expirations_while_running() {
        let (outgoing, incoming, finished) = (Link::new(), Link::new(), Cell::new(0));

        async_entity!(sender, 1, &outgoing, &incoming, &finished);

        let mut inputs = TestInputs { entity_inputs: &[], index: 0, finished: &finished, finished_at: 1 };
        let mut unitdata_buffer = [0u8; 128];
        let mut virtual_filestore_buffer = [0u8; 128];

        assert_eq!(block_on(sender.put_request(file_request(TransmissionMode::Acknowledged))), Ok(()));

        while sender.entity().next_expiration().is_none() {
            assert_eq!(block_on(sender.virtual_filestore_result(&mut virtual_filestore_buffer)), Ok(()));
        }

        sender.entity_mut().entity_state.transmission_buffer = &mut [];

        assert_eq!(block_on(sender.run(&mut inputs, &mut [], &mut unitdata_buffer, &mut virtual_filestore_buffer)), AsyncEntityError::InputError(Exhausted));
        assert!(sender.user().entity_errors > 0);
        assert_eq!(sender.user().condition_code, Some(ConditionCode::PositiveAcknowledgmentLimitReached));
    }

    #[test]
    fn returns_the_user_error_when_an_entity_error_is_rejected() {
        let (outgoing, incoming, finished) = (Link::new(), Link::new(), Cell::new(0));

        async_entity!(receiver, 2, &outgoing, &incoming, &finished);

        let mut inputs = TestInputs { entity_inputs: &[], index: 0, finished: &finished, finished_at: 1 };

        incoming.push(&[0]);
        receiver.user_mut().rejected = true;

        assert_eq!(block_on(receiver.run(&mut inputs, &mut [], &mut [0; 128], &mut [])), AsyncEntityError::UserError(Rejected));
    }

    #[test]
    fn returns_input_and_output_errors() {
        let (outgoing, incoming, finished) = (Link::new(), Link::new(), Cell::new(0));

        async_entity!(sender, 1, &outgoing, &incoming, &finished);

        let mut inputs = TestInputs { entity_inputs: &[], index: 0, finished: &finished, finished_at: 1 };

        sender.user_mut().rejected = true;

        assert_eq!(block_on(sender.put_request(file_request(TransmissionMode::Acknowledged))), Err(AsyncEntityError::UserError(Rejected)));

        sender.user_mut().rejected = false;
        sender.virtual_filestore_mut().rejected = true;

        assert_eq!(block_on(sender.put_request(file_request(TransmissionMode::Acknowledged))), Err(AsyncEntityError::VirtualFilestoreError(Rejected)));
        assert_eq!(block_on(sender.virtual_filestore_result(&mut [])), Err(AsyncEntityError::VirtualFilestoreError(Rejected)));
        assert_eq!(block_on(sender.run(&mut inputs, &mut [], &mut [], &mut [])), AsyncEntityError::VirtualFilestoreError(Rejected));

        sender.virtual_filestore_mut().rejected = false;
        sender.lower_mut().rejected = true;

        assert_eq!(block_on(sender.unitdata_indication(&mut [])), Err(AsyncEntityError::LowerError(Rejected)));
        assert_eq!(block_on(sender.run(&mut inputs, &mut [], &mut [], &mut [])), AsyncEntityError::LowerError(Rejected));
    }

    #[test]
    fn exposes_its_parts() {
        let (outgoing, incoming, finished) = (Link::new(), Link::new(), Cell::new(0));

        async_entity!(sender, 1, &outgoing, &incoming, &finished);

        sender.entity_mut().clock.now = Duration::from_secs(1);

        assert_eq!(sender.entity().clock.now, Duration::from_secs(1));
        assert!(!sender.lower().rejected);
        assert!(!sender.virtual_filestore().rejected);
        assert_eq!(sender.user().indications, 0);
    }
}
