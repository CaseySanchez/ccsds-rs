pub use crate::function::RemoteAmsOutbox;
pub use crate::function::RemoteAmsProcedureError;
pub use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::RemoteAmsGatewayState;
pub use crate::service::asynchronous_message_service::message_indication::MessageIndication;

use crate::function::Envelope;
use crate::function::MessageParameters;
use crate::function::construct_application_ams_message;
use crate::function::is_satisfied;
use crate::function::management_information_base::RemoteAmsGatewayManagementInformationBase;
use crate::function::store_remote_ams_protocol_data_unit;
use crate::function::transmit_to_neighbors;
use crate::protocol_data_unit::application_ams_message::application_ams_message_header::MessageType;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
use crate::service::asynchronous_message_service::CONTINUUM_NUMBER_ALL_CONTINUA;
use crate::service::asynchronous_message_service::UNIT_NUMBER_ROOT_UNIT;

/// CCSDS 735.1-B-1 - 4.4.9 Forwarding of Published Messages via RAMS
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublishedMessageForwardingProcedure {
    pub checksum_flag: bool,
}

impl PublishedMessageForwardingProcedure {
    /// CCSDS 735.1-B-1 - 4.4.9 Forwarding of Published Messages via RAMS
    pub fn new(checksum_flag: bool) -> Self {
        Self { checksum_flag }
    }

    /// CCSDS 735.1-B-1 - 4.4.9 Forwarding of Published Messages via RAMS
    pub fn forward<ManagementInformationBase: RemoteAmsGatewayManagementInformationBase, ApplicationData: AsRef<[u8]>>(&self, management_information_base: &ManagementInformationBase, remote_ams_gateway_state: &RemoteAmsGatewayState<'_, ManagementInformationBase::Neighbor>, message_indication: &MessageIndication<ApplicationData>, outbox: &mut RemoteAmsOutbox<'_, ManagementInformationBase::Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBase::Error>> {
        let source_role_number = match remote_ams_gateway_state.role_number(message_indication.unit_number_of_source, message_indication.module_number_of_source) {
            Some(source_role_number) => source_role_number,
            None => return Ok(()),
        };

        let mut neighbor_set = 0u64;

        for petition in remote_ams_gateway_state.petitions.iter().flatten() {
            if is_satisfied(management_information_base, &petition.subscription_specification, message_indication.subject_number, message_indication.continuum_number_of_source, message_indication.unit_number_of_source, source_role_number) {
                neighbor_set |= petition.destination_gateway_set;
            }
        }

        if neighbor_set == 0 {
            return Ok(());
        }

        let context_number = message_indication.context.unwrap_or_default();

        let application_data = match &message_indication.application_data {
            Some(application_data) => application_data.as_ref(),
            None => &[],
        };

        let message_parameters = MessageParameters {
            message_type: MessageType::Unary,
            priority: message_indication.priority,
            flow_label: message_indication.flow_label,
            source_continuum_number: message_indication.continuum_number_of_source,
            source_unit_number: message_indication.unit_number_of_source,
            source_module_number: message_indication.module_number_of_source,
            context_number,
            subject_number: message_indication.subject_number,
            application_data,
        };

        let envelope = Envelope {
            control_code: ControlCode::PublishOnReception,
            continuum_number: CONTINUUM_NUMBER_ALL_CONTINUA,
            unit_number: UNIT_NUMBER_ROOT_UNIT,
            source_identifier_number: source_role_number,
            destination_identifier_number: 0,
            subject_number: message_indication.subject_number,
        };

        let content = |buffer: &mut [u8]| match construct_application_ams_message(management_information_base, &message_parameters, self.checksum_flag, buffer) {
            Ok(length) => Ok(length),
            Err(application_ams_message_construction_error) => Err(RemoteAmsProcedureError::ApplicationAmsMessageConstructionError(application_ams_message_construction_error)),
        };

        let (start, end) = match store_remote_ams_protocol_data_unit(&envelope, content, outbox) {
            Ok(range) => range,
            Err(remote_ams_procedure_error) => return Err(remote_ams_procedure_error),
        };

        transmit_to_neighbors(remote_ams_gateway_state, neighbor_set, start, end, outbox)
    }
}

#[cfg(test)]
mod test {
    use crate::function::published_message_forwarding_procedure::published_message_forwarding_procedure::PublishedMessageForwardingProcedure;
    use crate::function::remote_ams_gateway_state::NotedModuleRole;
    use crate::function::remote_ams_gateway_state::SubscriptionSpecification;
    use crate::function::test::FIRST_NEIGHBOR;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::MESH;
    use crate::function::test::RemoteAmsPools;
    use crate::function::test::insert_known_neighbors;
    use crate::function::test::remote_transmission_count;
    use crate::function::test::remote_transmitted;
    use crate::protocol_data_unit::application_ams_message::application_ams_message::ApplicationAmsMessage;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
    use crate::service::asynchronous_message_service::message_indication::MessageIndication;

    #[test]
    fn forwards_published_messages() {
        let procedure = PublishedMessageForwardingProcedure::new(false);
        let mut remote_ams_pools = RemoteAmsPools::new();
        let (mut remote_ams_gateway_state, mut outbox) = remote_ams_pools.parts();
        let message_indication = MessageIndication::new(LOCAL_CONTINUUM_NUMBER, 0, 2, 5, 8, 0, 2, Some(&[0xAB, 0xCD]), None).unwrap();
        let unknown_source = MessageIndication::new(LOCAL_CONTINUUM_NUMBER, 0, 7, 5, 8, 0, 2, Some(&[0xAB, 0xCD]), None).unwrap();

        insert_known_neighbors(&mut remote_ams_gateway_state);
        remote_ams_gateway_state.note_module(NotedModuleRole { unit_number: 0, module_number: 2, role_number: 3 }).unwrap();

        let satisfied = remote_ams_gateway_state.insert_petition(SubscriptionSpecification { subject_number: 5, continuum_number: 0, unit_number: 0, role_number: 0 }).unwrap();
        let unsatisfied = remote_ams_gateway_state.insert_petition(SubscriptionSpecification { subject_number: 5, continuum_number: 0, unit_number: 0, role_number: 4 }).unwrap();

        remote_ams_gateway_state.petitions[satisfied].as_mut().unwrap().destination_gateway_set = 0b01;
        remote_ams_gateway_state.petitions[unsatisfied].as_mut().unwrap().destination_gateway_set = 0b10;

        assert_eq!(procedure.forward(&MESH, &remote_ams_gateway_state, &unknown_source, &mut outbox), Ok(()));
        assert_eq!(remote_transmission_count(&outbox), 0);
        assert_eq!(procedure.forward(&MESH, &remote_ams_gateway_state, &message_indication, &mut outbox), Ok(()));
        assert_eq!(remote_transmission_count(&outbox), 1);

        let (address, remote_ams_protocol_data_unit) = remote_transmitted(&outbox, 0);
        let envelope_header = remote_ams_protocol_data_unit.envelope_header();
        let application_ams_message = ApplicationAmsMessage::new(remote_ams_protocol_data_unit.content().unwrap()).unwrap();

        assert_eq!(address, FIRST_NEIGHBOR);
        assert_eq!(remote_ams_protocol_data_unit.validate(), Ok(()));
        assert_eq!(envelope_header.control_code(), ControlCode::PublishOnReception);
        assert_eq!(envelope_header.continuum_number(), 0);
        assert_eq!(envelope_header.source_identifier_number(), 3);
        assert_eq!(envelope_header.subject_number(), 5);
        assert_eq!(application_ams_message.application_ams_message_header().source_continuum_number(), LOCAL_CONTINUUM_NUMBER);
        assert_eq!(application_ams_message.application_ams_message_header().source_module_number(), 2);
        assert_eq!(application_ams_message.application_data(), Ok(&[0xAB, 0xCD][..]));
    }
}
