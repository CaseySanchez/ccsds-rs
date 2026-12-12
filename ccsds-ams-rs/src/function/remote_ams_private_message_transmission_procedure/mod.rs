pub mod remote_ams_private_message_transmission_procedure;

use crate::function::ApplicationAmsMessageConstructionError;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::EnvelopeHeaderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteAmsPrivateMessageTransmissionProcedureError<ManagementInformationBaseError> {
    InvalidLength,
    InvalidLengthOfContent,
    EnvelopeHeaderError(EnvelopeHeaderError),
    ApplicationAmsMessageConstructionError(ApplicationAmsMessageConstructionError<ManagementInformationBaseError>),
}
