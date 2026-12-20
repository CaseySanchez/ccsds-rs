pub mod register_request;
pub mod unregister_request;
pub mod assert_invitation_request;
pub mod cancel_invitation_request;
pub mod assert_subscription_request;
pub mod cancel_subscription_request;
pub mod publish_request;
pub mod send_request;
pub mod query_request;
pub mod reply_request;
pub mod announce_request;
pub mod message_indication;
pub mod query_indication;
pub mod reply_indication;
pub mod fault_indication;
pub mod register_indication;
pub mod unregister_indication;
pub mod assert_invitation_indication;
pub mod cancel_invitation_indication;
pub mod assert_subscription_indication;
pub mod cancel_subscription_indication;
pub mod module_is_dead_indication;

use crate::protocol_data_unit::application_ams_message::application_ams_message_header::SOURCE_CONTINUUM_NUMBER_MAXIMUM;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::supplementary_data::RefusalReason;
use crate::service::asynchronous_message_service::assert_invitation_indication::AssertInvitationIndication;
use crate::service::asynchronous_message_service::assert_subscription_indication::AssertSubscriptionIndication;
use crate::service::asynchronous_message_service::cancel_invitation_indication::CancelInvitationIndication;
use crate::service::asynchronous_message_service::cancel_subscription_indication::CancelSubscriptionIndication;
use crate::service::asynchronous_message_service::fault_indication::FaultIndication;
use crate::service::asynchronous_message_service::message_indication::MessageIndication;
use crate::service::asynchronous_message_service::module_is_dead_indication::ModuleIsDeadIndication;
use crate::service::asynchronous_message_service::query_indication::QueryIndication;
use crate::service::asynchronous_message_service::register_indication::RegisterIndication;
use crate::service::asynchronous_message_service::reply_indication::ReplyIndication;
use crate::service::asynchronous_message_service::unregister_indication::UnregisterIndication;

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
pub const CONTINUUM_NUMBER_ALL_CONTINUA: u16 = 0;

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
pub const UNIT_NUMBER_ROOT_UNIT: u16 = 0;

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
pub const ROLE_NUMBER_ALL_ROLES: u8 = 0;

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
pub const ROLE_NUMBER_REMOTE_AMS: u8 = 1;

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
pub const MODULE_NUMBER_NONE: u8 = 0;

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
pub const SUBJECT_NUMBER_ALL_SUBJECTS: i16 = 0;

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
pub const PRIORITY_MINIMUM: u8 = 1;

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
pub const PRIORITY_MAXIMUM: u8 = 15;

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
pub const APPLICATION_DATA_LENGTH_MAXIMUM: u16 = 65000;

/// CCSDS 735.1-B-1 - 3.1.5.5 Additional Comments
pub const PRIORITY_DEFAULT: u8 = 8;

/// CCSDS 735.1-B-1 - 3.1.5.5 Additional Comments
pub const FLOW_LABEL_DEFAULT: u8 = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsynchronousMessageServiceError {
    InvalidContinuumNumber,
    InvalidPriority,
    InvalidApplicationDataLength,
    ApplicationDataLengthMismatch,
    InvalidDeliverySpecification,
}

/// CCSDS 735.1-B-1 - 3.1.1 Summary of Primitives
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Indication<'a> {
    MessageIndication(MessageIndication<&'a [u8]>),
    QueryIndication(QueryIndication<&'a [u8]>),
    ReplyIndication(ReplyIndication<&'a [u8]>),
    FaultIndication(FaultIndication),
    RegisterIndication(RegisterIndication),
    UnregisterIndication(UnregisterIndication),
    AssertInvitationIndication(AssertInvitationIndication),
    CancelInvitationIndication(CancelInvitationIndication),
    AssertSubscriptionIndication(AssertSubscriptionIndication),
    CancelSubscriptionIndication(CancelSubscriptionIndication),
    ModuleIsDeadIndication(ModuleIsDeadIndication),
}

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sequence {
    TransmissionOrder,
    ArrivalOrder,
}

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Diligence {
    Assured,
    BestEffort,
}

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceMode {
    pub sequence: Sequence,
    pub diligence: Diligence,
}

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeliveryPointSpecification<'a> {
    pub transport_service_name: &'a [u8],
    pub transport_service_endpoint_specification: &'a [u8],
}

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultExpression {
    TransportRequestFailed,
    InvalidRoleNumber,
    RegistrarLocationFailed,
    RegistrationRejected(RefusalReason),
    RegistrationTimedOut,
    NotAuthorizedReceiver,
    AllSubjectsOutsideLocalContinuum,
    RedundantCancellation,
    NoBestFitDeliveryPoint,
    TransmissionFailed,
    NotAuthorizedSender,
    DestinationNotAuthorizedReceiver,
    NoInvitation,
    QueryTimedOut { context: u32 },
    ZeroContext,
    DuplicateContext,
    SourceNotAuthorizedSender,
}

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
pub(crate) fn validate_continuum_number(continuum_number: u16) -> Result<(), AsynchronousMessageServiceError> {
    if continuum_number > SOURCE_CONTINUUM_NUMBER_MAXIMUM {
        return Err(AsynchronousMessageServiceError::InvalidContinuumNumber);
    }

    Ok(())
}

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
pub(crate) fn validate_priority(priority: Option<u8>) -> Result<(), AsynchronousMessageServiceError> {
    if let Some(priority) = priority
        && !(PRIORITY_MINIMUM..=PRIORITY_MAXIMUM).contains(&priority)
    {
        return Err(AsynchronousMessageServiceError::InvalidPriority);
    }

    Ok(())
}

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
pub(crate) fn validate_application_data<ApplicationData: AsRef<[u8]>>(application_data_length: u16, application_data: Option<&ApplicationData>) -> Result<(), AsynchronousMessageServiceError> {
    if application_data_length > APPLICATION_DATA_LENGTH_MAXIMUM {
        return Err(AsynchronousMessageServiceError::InvalidApplicationDataLength);
    }

    let length = match application_data {
        Some(application_data) => application_data.as_ref().len(),
        None => 0,
    };

    if usize::from(application_data_length) != length {
        return Err(AsynchronousMessageServiceError::ApplicationDataLengthMismatch);
    }

    Ok(())
}

/// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
pub(crate) fn validate_delivery_specification(delivery_specification: Option<&[DeliveryPointSpecification<'_>]>) -> Result<(), AsynchronousMessageServiceError> {
    if let Some(delivery_specification) = delivery_specification
        && delivery_specification.is_empty()
    {
        return Err(AsynchronousMessageServiceError::InvalidDeliverySpecification);
    }

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::service::asynchronous_message_service::AsynchronousMessageServiceError;
    use crate::service::asynchronous_message_service::validate_application_data;
    use crate::service::asynchronous_message_service::validate_continuum_number;
    use crate::service::asynchronous_message_service::validate_priority;

    #[test]
    fn validates_continuum_number() {
        assert_eq!(validate_continuum_number(0x7FFF), Ok(()));
        assert_eq!(validate_continuum_number(0x8000), Err(AsynchronousMessageServiceError::InvalidContinuumNumber));
    }

    #[test]
    fn validates_priority() {
        assert_eq!(validate_priority(None), Ok(()));
        assert_eq!(validate_priority(Some(1)), Ok(()));
        assert_eq!(validate_priority(Some(15)), Ok(()));
        assert_eq!(validate_priority(Some(0)), Err(AsynchronousMessageServiceError::InvalidPriority));
        assert_eq!(validate_priority(Some(16)), Err(AsynchronousMessageServiceError::InvalidPriority));
    }

    #[test]
    fn validates_application_data() {
        assert_eq!(validate_application_data(0, None::<&[u8; 0]>), Ok(()));
        assert_eq!(validate_application_data(65000, Some(&[0u8; 65000])), Ok(()));
        assert_eq!(validate_application_data(65001, Some(&[0u8; 65001])), Err(AsynchronousMessageServiceError::InvalidApplicationDataLength));
        assert_eq!(validate_application_data(1, None::<&[u8; 0]>), Err(AsynchronousMessageServiceError::ApplicationDataLengthMismatch));
    }
}
