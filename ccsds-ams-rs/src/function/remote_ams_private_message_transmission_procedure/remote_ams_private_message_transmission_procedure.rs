pub use crate::function::MessageParameters;
pub use crate::function::remote_ams_private_message_transmission_procedure::RemoteAmsPrivateMessageTransmissionProcedureError;
pub use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
pub use crate::protocol_data_unit::remote_ams_protocol_data_unit::remote_ams_protocol_data_unit::RemoteAmsProtocolDataUnit;

use crate::function::construct_application_ams_message;
use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::pseudo_subject_number;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ENVELOPE_HEADER_LENGTH;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::FIRST_RESERVED;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::SECOND_RESERVED;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::VERSION_NUMBER_REMOTE_AMS;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::envelope_header_mut::EnvelopeHeaderMut;
use crate::service::asynchronous_message_service::CONTINUUM_NUMBER_ALL_CONTINUA;

/// CCSDS 735.1-B-1 - 4.3.3 Remote AMS Private Message Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnvelopeDestination {
    pub control_code: ControlCode,
    pub continuum_number: u16,
    pub unit_number: u16,
    pub destination_identifier_number: u8,
}

/// CCSDS 735.1-B-1 - 4.3.3 Remote AMS Private Message Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnvelopedMessage<'b> {
    pub subject_number: i16,
    pub remote_ams_protocol_data_unit: RemoteAmsProtocolDataUnit<'b>,
}

/// CCSDS 735.1-B-1 - 4.3.3 Remote AMS Private Message Transmission
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoteAmsPrivateMessageTransmissionProcedure {
    pub checksum_flag: bool,
}

impl RemoteAmsPrivateMessageTransmissionProcedure {
    /// CCSDS 735.1-B-1 - 4.3.3 Remote AMS Private Message Transmission
    pub fn new(checksum_flag: bool) -> Self {
        Self { checksum_flag }
    }

    /// CCSDS 735.1-B-1 - 4.3.3 Remote AMS Private Message Transmission
    pub fn envelop<'b, ManagementInformationBase: ModuleManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, message_parameters: &MessageParameters<'_>, envelope_destination: &EnvelopeDestination, source_identifier_number: u8, buffer: &'b mut [u8]) -> Result<EnvelopedMessage<'b>, RemoteAmsPrivateMessageTransmissionProcedureError<ManagementInformationBase::Error>> {
        let (envelope_header_field, content_field) = match buffer.split_at_mut_checked(ENVELOPE_HEADER_LENGTH) {
            Some(fields) => fields,
            None => return Err(RemoteAmsPrivateMessageTransmissionProcedureError::InvalidLength),
        };

        let length_of_content = match construct_application_ams_message(management_information_base, message_parameters, self.checksum_flag, content_field) {
            Ok(length_of_content) => length_of_content,
            Err(application_ams_message_construction_error) => return Err(RemoteAmsPrivateMessageTransmissionProcedureError::ApplicationAmsMessageConstructionError(application_ams_message_construction_error)),
        };

        let length_of_content = match u16::try_from(length_of_content) {
            Ok(length_of_content) => length_of_content,
            Err(_) => return Err(RemoteAmsPrivateMessageTransmissionProcedureError::InvalidLengthOfContent),
        };

        let mut envelope_header = match EnvelopeHeaderMut::new(envelope_header_field) {
            Ok(envelope_header) => envelope_header,
            Err(envelope_header_error) => return Err(RemoteAmsPrivateMessageTransmissionProcedureError::EnvelopeHeaderError(envelope_header_error)),
        };

        if let Err(envelope_header_error) = envelope_header.set_version_number(VERSION_NUMBER_REMOTE_AMS) {
            return Err(RemoteAmsPrivateMessageTransmissionProcedureError::EnvelopeHeaderError(envelope_header_error));
        }

        if let Err(envelope_header_error) = envelope_header.set_first_reserved(FIRST_RESERVED) {
            return Err(RemoteAmsPrivateMessageTransmissionProcedureError::EnvelopeHeaderError(envelope_header_error));
        }

        if let Err(envelope_header_error) = envelope_header.set_control_code(envelope_destination.control_code) {
            return Err(RemoteAmsPrivateMessageTransmissionProcedureError::EnvelopeHeaderError(envelope_header_error));
        }

        if let Err(envelope_header_error) = envelope_header.set_second_reserved(SECOND_RESERVED) {
            return Err(RemoteAmsPrivateMessageTransmissionProcedureError::EnvelopeHeaderError(envelope_header_error));
        }

        if let Err(envelope_header_error) = envelope_header.set_continuum_number(envelope_destination.continuum_number) {
            return Err(RemoteAmsPrivateMessageTransmissionProcedureError::EnvelopeHeaderError(envelope_header_error));
        }

        envelope_header.set_unit_number(envelope_destination.unit_number);
        envelope_header.set_source_identifier_number(source_identifier_number);
        envelope_header.set_destination_identifier_number(envelope_destination.destination_identifier_number);
        envelope_header.set_subject_number(message_parameters.subject_number);
        envelope_header.set_length_of_content(length_of_content);

        let published_continuum_number = if envelope_destination.continuum_number == CONTINUUM_NUMBER_ALL_CONTINUA { management_information_base.local_continuum_number() } else { envelope_destination.continuum_number };

        let remote_ams_protocol_data_unit_end = ENVELOPE_HEADER_LENGTH + usize::from(length_of_content);

        let remote_ams_protocol_data_unit = match RemoteAmsProtocolDataUnit::new(&buffer[..remote_ams_protocol_data_unit_end]) {
            Ok(remote_ams_protocol_data_unit) => remote_ams_protocol_data_unit,
            Err(_) => return Err(RemoteAmsPrivateMessageTransmissionProcedureError::InvalidLength),
        };

        Ok(EnvelopedMessage {
            subject_number: pseudo_subject_number(published_continuum_number),
            remote_ams_protocol_data_unit,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::function::MessageParameters;
    use crate::function::remote_ams_private_message_transmission_procedure::RemoteAmsPrivateMessageTransmissionProcedureError;
    use crate::function::remote_ams_private_message_transmission_procedure::remote_ams_private_message_transmission_procedure::EnvelopeDestination;
    use crate::function::remote_ams_private_message_transmission_procedure::remote_ams_private_message_transmission_procedure::RemoteAmsPrivateMessageTransmissionProcedure;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::TestManagementInformationBase;
    use crate::protocol_data_unit::application_ams_message::application_ams_message::ApplicationAmsMessage;
    use crate::protocol_data_unit::application_ams_message::application_ams_message_header::MessageType;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;

    const MESSAGE_PARAMETERS: MessageParameters<'static> = MessageParameters {
        message_type: MessageType::Query,
        priority: 8,
        flow_label: 0,
        source_continuum_number: LOCAL_CONTINUUM_NUMBER,
        source_unit_number: 0,
        source_module_number: 1,
        context_number: 7,
        subject_number: 5,
        application_data: &[0xAB, 0xCD],
    };

    #[test]
    fn envelops_message() {
        let envelope_destination = EnvelopeDestination { control_code: ControlCode::SendOnReception, continuum_number: 3, unit_number: 4, destination_identifier_number: 5 };
        let mut buffer = [0u8; 64];

        let enveloped_message = RemoteAmsPrivateMessageTransmissionProcedure::new(false).envelop(&TestManagementInformationBase, &MESSAGE_PARAMETERS, &envelope_destination, 6, &mut buffer).unwrap();
        let remote_ams_protocol_data_unit = enveloped_message.remote_ams_protocol_data_unit;
        let envelope_header = remote_ams_protocol_data_unit.envelope_header();
        let application_ams_message = ApplicationAmsMessage::new(remote_ams_protocol_data_unit.content().unwrap()).unwrap();

        assert_eq!(enveloped_message.subject_number, -3);
        assert_eq!(remote_ams_protocol_data_unit.validate(), Ok(()));
        assert_eq!(envelope_header.control_code(), ControlCode::SendOnReception);
        assert_eq!(envelope_header.continuum_number(), 3);
        assert_eq!(envelope_header.unit_number(), 4);
        assert_eq!(envelope_header.source_identifier_number(), 6);
        assert_eq!(envelope_header.destination_identifier_number(), 5);
        assert_eq!(envelope_header.subject_number(), 5);
        assert_eq!(application_ams_message.validate(), Ok(()));
        assert_eq!(application_ams_message.application_ams_message_header().context_number(), 7);
    }

    #[test]
    fn publishes_all_continua_on_local_pseudo_subject() {
        let envelope_destination = EnvelopeDestination { control_code: ControlCode::AnnounceOnReception, continuum_number: 0, unit_number: 0, destination_identifier_number: 0 };
        let mut buffer = [0u8; 64];

        let enveloped_message = RemoteAmsPrivateMessageTransmissionProcedure::new(true).envelop(&TestManagementInformationBase, &MESSAGE_PARAMETERS, &envelope_destination, 6, &mut buffer).unwrap();

        assert_eq!(enveloped_message.subject_number, -1);
        assert_eq!(enveloped_message.remote_ams_protocol_data_unit.validate(), Ok(()));
    }

    #[test]
    fn rejects_short_buffer() {
        let envelope_destination = EnvelopeDestination { control_code: ControlCode::SendOnReception, continuum_number: 3, unit_number: 4, destination_identifier_number: 5 };

        assert_eq!(RemoteAmsPrivateMessageTransmissionProcedure::new(false).envelop(&TestManagementInformationBase, &MESSAGE_PARAMETERS, &envelope_destination, 6, &mut [0u8; 11]).err(), Some(RemoteAmsPrivateMessageTransmissionProcedureError::InvalidLength));
    }
}
