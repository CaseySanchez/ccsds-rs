pub use crate::function::RemoteAmsOutbox;
pub use crate::function::RemoteAmsProcedureError;
pub use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::RemoteAmsGatewayState;
pub use crate::service::asynchronous_message_service::message_indication::MessageIndication;

use crate::function::forward_to_neighbors;
use crate::function::management_information_base::RemoteAmsGatewayManagementInformationBase;
use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::neighbor_bit;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::remote_ams_protocol_data_unit::RemoteAmsProtocolDataUnit;
use crate::service::asynchronous_message_service::CONTINUUM_NUMBER_ALL_CONTINUA;

/// CCSDS 735.1-B-1 - 4.4.8 Forwarding of Private and Announced Messages via RAMS
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PrivateAndAnnouncedMessageForwardingProcedure;

impl PrivateAndAnnouncedMessageForwardingProcedure {
    /// CCSDS 735.1-B-1 - 4.4.8 Forwarding of Private and Announced Messages via RAMS
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 735.1-B-1 - 4.4.8 Forwarding of Private and Announced Messages via RAMS
    pub fn forward<ManagementInformationBase: RemoteAmsGatewayManagementInformationBase, ApplicationData: AsRef<[u8]>>(&self, management_information_base: &ManagementInformationBase, remote_ams_gateway_state: &RemoteAmsGatewayState<'_, ManagementInformationBase::Neighbor>, message_indication: &MessageIndication<ApplicationData>, outbox: &mut RemoteAmsOutbox<'_, ManagementInformationBase::Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBase::Error>> {
        let application_data = match &message_indication.application_data {
            Some(application_data) => application_data.as_ref(),
            None => return Ok(()),
        };

        let remote_ams_protocol_data_unit = match RemoteAmsProtocolDataUnit::new(application_data) {
            Ok(remote_ams_protocol_data_unit) => remote_ams_protocol_data_unit,
            Err(_) => return Ok(()),
        };

        if remote_ams_protocol_data_unit.validate().is_err() {
            return Ok(());
        }

        let envelope_header = remote_ams_protocol_data_unit.envelope_header();
        let control_code = envelope_header.control_code();

        if !matches!(control_code, ControlCode::SendOnReception | ControlCode::AnnounceOnReception) {
            return Ok(());
        }

        let source_role_number = remote_ams_gateway_state.role_number(message_indication.unit_number_of_source, message_indication.module_number_of_source);

        if !management_information_base.is_authorized_sender(envelope_header.subject_number(), source_role_number) {
            return Ok(());
        }

        let neighbor_set = if envelope_header.continuum_number() == CONTINUUM_NUMBER_ALL_CONTINUA {
            if control_code == ControlCode::SendOnReception {
                return Ok(());
            }

            remote_ams_gateway_state.declared_neighbors()
        } else {
            match remote_ams_gateway_state.conduit(envelope_header.continuum_number()) {
                Some(neighbor_index) => neighbor_bit(neighbor_index),
                None => 0,
            }
        };

        forward_to_neighbors(remote_ams_gateway_state, neighbor_set, application_data, outbox)
    }
}

#[cfg(test)]
mod test {
    use crate::function::Envelope;
    use crate::function::private_and_announced_message_forwarding_procedure::private_and_announced_message_forwarding_procedure::PrivateAndAnnouncedMessageForwardingProcedure;
    use crate::function::remote_ams_gateway_state::NotedModuleRole;
    use crate::function::test::FIRST_NEIGHBOR;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::MESH;
    use crate::function::test::RESTRICTED_SUBJECT_NUMBER;
    use crate::function::test::RemoteAmsPools;
    use crate::function::test::SECOND_NEIGHBOR;
    use crate::function::test::TestRemoteAmsProtocolDataUnit;
    use crate::function::test::declare_neighbor;
    use crate::function::test::insert_known_neighbors;
    use crate::function::test::remote_transmission_count;
    use crate::function::test::remote_transmitted;
    use crate::function::test::test_application_ams_message;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
    use crate::service::asynchronous_message_service::message_indication::MessageIndication;

    fn envelope(control_code: ControlCode, continuum_number: u16, subject_number: i16) -> TestRemoteAmsProtocolDataUnit {
        let mut application_ams_message = [0u8; 64];
        let application_ams_message_length = test_application_ams_message(LOCAL_CONTINUUM_NUMBER, 0, 2, subject_number, &mut application_ams_message);
        let envelope = Envelope { control_code, continuum_number, unit_number: 0, source_identifier_number: 3, destination_identifier_number: 4, subject_number };

        TestRemoteAmsProtocolDataUnit::new(&envelope, &application_ams_message[..application_ams_message_length])
    }

    fn message_indication(application_data: &[u8]) -> MessageIndication<&[u8]> {
        MessageIndication::new(LOCAL_CONTINUUM_NUMBER, 0, 2, -2, 8, 0, u16::try_from(application_data.len()).unwrap(), Some(application_data), None).unwrap()
    }

    #[test]
    fn forwards_private_and_announced_messages() {
        let procedure = PrivateAndAnnouncedMessageForwardingProcedure::new();
        let mut remote_ams_pools = RemoteAmsPools::new();
        let (mut remote_ams_gateway_state, mut outbox) = remote_ams_pools.parts();
        let send = envelope(ControlCode::SendOnReception, 2, 5);
        let announcement = envelope(ControlCode::AnnounceOnReception, 0, 5);
        let send_to_all_continua = envelope(ControlCode::SendOnReception, 0, 5);
        let unauthorized = envelope(ControlCode::AnnounceOnReception, 0, RESTRICTED_SUBJECT_NUMBER);
        let publication = envelope(ControlCode::PublishOnReception, 0, 5);

        insert_known_neighbors(&mut remote_ams_gateway_state);
        declare_neighbor(&mut remote_ams_gateway_state, 0, 2);
        declare_neighbor(&mut remote_ams_gateway_state, 1, 3);
        remote_ams_gateway_state.note_module(NotedModuleRole { unit_number: 0, module_number: 2, role_number: 3 }).unwrap();

        assert_eq!(procedure.forward(&MESH, &remote_ams_gateway_state, &message_indication(&send.buffer[..send.length]), &mut outbox), Ok(()));
        assert_eq!(remote_transmission_count(&outbox), 1);

        let (address, remote_ams_protocol_data_unit) = remote_transmitted(&outbox, 0);

        assert_eq!(address, FIRST_NEIGHBOR);
        assert_eq!(remote_ams_protocol_data_unit.buffer(), &send.buffer[..send.length]);

        outbox.clear();

        assert_eq!(procedure.forward(&MESH, &remote_ams_gateway_state, &message_indication(&announcement.buffer[..announcement.length]), &mut outbox), Ok(()));
        assert_eq!(remote_transmission_count(&outbox), 2);
        assert_eq!(remote_transmitted(&outbox, 1).0, SECOND_NEIGHBOR);

        outbox.clear();

        for discarded in [&send_to_all_continua, &unauthorized, &publication] {
            assert_eq!(procedure.forward(&MESH, &remote_ams_gateway_state, &message_indication(&discarded.buffer[..discarded.length]), &mut outbox), Ok(()));
        }

        assert_eq!(procedure.forward(&MESH, &remote_ams_gateway_state, &message_indication(&[0xFF; 3]), &mut outbox), Ok(()));
        assert_eq!(remote_transmission_count(&outbox), 0);
    }
}
