pub use crate::function::RemoteAmsOutbox;
pub use crate::function::RemoteAmsProcedureError;
pub use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::RemoteAmsGatewayState;
pub use crate::protocol_data_unit::remote_ams_protocol_data_unit::remote_ams_protocol_data_unit::RemoteAmsProtocolDataUnit;

use crate::function::RemoteAmsRequest;
use crate::function::forward_to_neighbors;
use crate::function::has_applicable_invitation;
use crate::function::is_satisfied;
use crate::function::management_information_base::RemoteAmsGatewayManagementInformationBase;
use crate::function::remote_ams_gateway_state::NetworkConfiguration;
use crate::function::remote_ams_gateway_state::remote_ams_gateway_state::neighbor_bit;
use crate::protocol_data_unit::application_ams_message::application_ams_message::ApplicationAmsMessage;
use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;
use crate::service::asynchronous_message_service::CONTINUUM_NUMBER_ALL_CONTINUA;
use crate::service::asynchronous_message_service::ROLE_NUMBER_ALL_ROLES;

/// CCSDS 735.1-B-1 - 4.4.10 Forwarding from Neighbors
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NeighborForwardingProcedure;

/// CCSDS 735.1-B-1 - 5.3.4 Encapsulated AAMS Messages
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct EncapsulatedMessageSource {
    subject_number: i16,
    continuum_number: u16,
    unit_number: u16,
    role_number: u8,
}

impl NeighborForwardingProcedure {
    /// CCSDS 735.1-B-1 - 4.4.10 Forwarding from Neighbors
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 735.1-B-1 - 4.4.10 Forwarding from Neighbors
    pub fn forward<ManagementInformationBase: RemoteAmsGatewayManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, remote_ams_gateway_state: &RemoteAmsGatewayState<'_, ManagementInformationBase::Neighbor>, neighbor: &ManagementInformationBase::Neighbor, remote_ams_protocol_data_unit: &RemoteAmsProtocolDataUnit<'_>, outbox: &mut RemoteAmsOutbox<'_, ManagementInformationBase::Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBase::Error>> {
        let neighbor_index = match remote_ams_gateway_state.known_neighbor_index(neighbor) {
            Some(neighbor_index) => neighbor_index,
            None => return Ok(()),
        };

        let envelope_header = remote_ams_protocol_data_unit.envelope_header();

        let content = match remote_ams_protocol_data_unit.content() {
            Ok(content) => content,
            Err(_) => return Ok(()),
        };

        let encapsulated_message_source = match ApplicationAmsMessage::new(content) {
            Ok(application_ams_message) => {
                let application_ams_message_header = application_ams_message.application_ams_message_header();

                EncapsulatedMessageSource {
                    subject_number: application_ams_message_header.message_subject_number(),
                    continuum_number: application_ams_message_header.source_continuum_number(),
                    unit_number: application_ams_message_header.source_unit_number(),
                    role_number: envelope_header.source_identifier_number(),
                }
            },
            Err(_) => return Ok(()),
        };

        let local_continuum_number = management_information_base.local_continuum_number();
        let network_configuration = management_information_base.network_configuration();
        let source_bit = neighbor_bit(neighbor_index);

        match envelope_header.control_code() {
            ControlCode::PublishOnReception => {
                if network_configuration == NetworkConfiguration::Tree {
                    let mut neighbor_set = 0u64;

                    for petition in remote_ams_gateway_state.petitions.iter().flatten() {
                        if is_satisfied(management_information_base, &petition.subscription_specification, encapsulated_message_source.subject_number, encapsulated_message_source.continuum_number, encapsulated_message_source.unit_number, encapsulated_message_source.role_number) {
                            neighbor_set |= petition.destination_gateway_set;
                        }
                    }

                    if let Err(remote_ams_procedure_error) = forward_to_neighbors(remote_ams_gateway_state, neighbor_set & !source_bit, remote_ams_protocol_data_unit.buffer(), outbox) {
                        return Err(remote_ams_procedure_error);
                    }
                }

                let mut content_range = None;

                for index in 0..remote_ams_gateway_state.destination_modules.len() {
                    let destination_module = match &remote_ams_gateway_state.destination_modules[index] {
                        Some(destination_module) if is_satisfied(management_information_base, &destination_module.subscription_specification, encapsulated_message_source.subject_number, encapsulated_message_source.continuum_number, encapsulated_message_source.unit_number, encapsulated_message_source.role_number) => *destination_module,
                        _ => continue,
                    };

                    let already_requested = remote_ams_gateway_state.destination_modules[..index].iter().flatten().any(|earlier| earlier.unit_number == destination_module.unit_number && earlier.module_number == destination_module.module_number && is_satisfied(management_information_base, &earlier.subscription_specification, encapsulated_message_source.subject_number, encapsulated_message_source.continuum_number, encapsulated_message_source.unit_number, encapsulated_message_source.role_number));

                    if already_requested {
                        continue;
                    }

                    if let Err(remote_ams_procedure_error) = request_send(destination_module.unit_number, destination_module.module_number, content, &mut content_range, outbox) {
                        return Err(remote_ams_procedure_error);
                    }
                }

                Ok(())
            },
            ControlCode::SendOnReception => {
                if envelope_header.continuum_number() != local_continuum_number {
                    return forward_to_conduit(remote_ams_gateway_state, envelope_header.continuum_number(), remote_ams_protocol_data_unit.buffer(), outbox);
                }

                let unit_number = envelope_header.unit_number();
                let module_number = envelope_header.destination_identifier_number();

                if !has_applicable_invitation(management_information_base, remote_ams_gateway_state, unit_number, module_number, encapsulated_message_source.subject_number, encapsulated_message_source.continuum_number, encapsulated_message_source.unit_number, encapsulated_message_source.role_number) {
                    return Ok(());
                }

                request_send(unit_number, module_number, content, &mut None, outbox)
            },
            ControlCode::AnnounceOnReception => {
                let continuum_number = envelope_header.continuum_number();

                if network_configuration == NetworkConfiguration::Tree
                    && continuum_number == CONTINUUM_NUMBER_ALL_CONTINUA
                    && let Err(remote_ams_procedure_error) = forward_to_neighbors(remote_ams_gateway_state, remote_ams_gateway_state.declared_neighbors() & !source_bit, remote_ams_protocol_data_unit.buffer(), outbox)
                {
                    return Err(remote_ams_procedure_error);
                }

                if continuum_number != CONTINUUM_NUMBER_ALL_CONTINUA && continuum_number != local_continuum_number {
                    return forward_to_conduit(remote_ams_gateway_state, continuum_number, remote_ams_protocol_data_unit.buffer(), outbox);
                }

                let unit_number = envelope_header.unit_number();
                let role_number = envelope_header.destination_identifier_number();
                let mut content_range = None;

                for noted_module in remote_ams_gateway_state.noted_modules.iter().flatten() {
                    let in_domain = management_information_base.unit_contains(unit_number, noted_module.unit_number) && (role_number == ROLE_NUMBER_ALL_ROLES || role_number == noted_module.role_number);

                    if !in_domain || !has_applicable_invitation(management_information_base, remote_ams_gateway_state, noted_module.unit_number, noted_module.module_number, encapsulated_message_source.subject_number, encapsulated_message_source.continuum_number, encapsulated_message_source.unit_number, encapsulated_message_source.role_number) {
                        continue;
                    }

                    if let Err(remote_ams_procedure_error) = request_send(noted_module.unit_number, noted_module.module_number, content, &mut content_range, outbox) {
                        return Err(remote_ams_procedure_error);
                    }
                }

                Ok(())
            },
            _ => Ok(()),
        }
    }
}

/// CCSDS 735.1-B-1 - 4.4.10 Forwarding from Neighbors
fn forward_to_conduit<Neighbor: Clone + PartialEq, ManagementInformationBaseError>(remote_ams_gateway_state: &RemoteAmsGatewayState<'_, Neighbor>, continuum_number: u16, remote_ams_protocol_data_unit: &[u8], outbox: &mut RemoteAmsOutbox<'_, Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBaseError>> {
    match remote_ams_gateway_state.conduit(continuum_number) {
        Some(neighbor_index) => forward_to_neighbors(remote_ams_gateway_state, neighbor_bit(neighbor_index), remote_ams_protocol_data_unit, outbox),
        None => Ok(()),
    }
}

/// CCSDS 735.1-B-1 - 4.4.10 Forwarding from Neighbors
fn request_send<Neighbor, ManagementInformationBaseError>(unit_number: u16, module_number: u8, content: &[u8], content_range: &mut Option<(usize, usize)>, outbox: &mut RemoteAmsOutbox<'_, Neighbor>) -> Result<(), RemoteAmsProcedureError<ManagementInformationBaseError>> {
    let (start, end) = match content_range {
        Some(range) => *range,
        None => match outbox.store(content) {
            Ok(range) => {
                *content_range = Some(range);

                range
            },
            Err(remote_ams_procedure_error) => return Err(remote_ams_procedure_error),
        },
    };

    outbox.request(RemoteAmsRequest::Send { unit_number, module_number, start, end })
}

#[cfg(test)]
mod test {
    use crate::function::Envelope;
    use crate::function::RemoteAmsOutbox;
    use crate::function::RemoteAmsRequest;
    use crate::function::neighbor_forwarding_procedure::neighbor_forwarding_procedure::NeighborForwardingProcedure;
    use crate::function::remote_ams_gateway_state::DestinationModule;
    use crate::function::remote_ams_gateway_state::NotedModuleRole;
    use crate::function::remote_ams_gateway_state::SubscriptionSpecification;
    use crate::function::test::FIRST_NEIGHBOR;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::MESH;
    use crate::function::test::RemoteAmsPools;
    use crate::function::test::SECOND_NEIGHBOR;
    use crate::function::test::TREE;
    use crate::function::test::TestRemoteAmsProtocolDataUnit;
    use crate::function::test::declare_neighbor;
    use crate::function::test::insert_known_neighbors;
    use crate::function::test::noted_assertion;
    use crate::function::test::remote_requests;
    use crate::function::test::remote_transmission_count;
    use crate::function::test::remote_transmitted;
    use crate::function::test::test_application_ams_message;
    use crate::protocol_data_unit::remote_ams_protocol_data_unit::envelope_header::ControlCode;

    fn envelope(control_code: ControlCode, continuum_number: u16, destination_identifier_number: u8) -> TestRemoteAmsProtocolDataUnit {
        let mut application_ams_message = [0u8; 64];
        let application_ams_message_length = test_application_ams_message(2, 0, 1, 5, &mut application_ams_message);
        let envelope = Envelope { control_code, continuum_number, unit_number: 0, source_identifier_number: 3, destination_identifier_number, subject_number: 5 };

        TestRemoteAmsProtocolDataUnit::new(&envelope, &application_ams_message[..application_ams_message_length])
    }

    fn sent_modules<'o>(outbox: &'o RemoteAmsOutbox<'_, u32>) -> impl Iterator<Item = (u16, u8, &'o [u8])> {
        remote_requests(outbox).filter_map(|request| match request {
            RemoteAmsRequest::Send { unit_number, module_number, start, end } => Some((*unit_number, *module_number, outbox.message(*start, *end))),
            _ => None,
        })
    }

    #[test]
    fn delivers_published_messages_from_neighbors() {
        let procedure = NeighborForwardingProcedure::new();
        let publication = envelope(ControlCode::PublishOnReception, 0, 0);
        let subject_specification = SubscriptionSpecification { subject_number: 5, continuum_number: 0, unit_number: 0, role_number: 0 };
        let all_subjects_specification = SubscriptionSpecification { subject_number: 0, ..subject_specification };

        for (management_information_base, transmission_count) in [(TREE, 1), (MESH, 0)] {
            let mut remote_ams_pools = RemoteAmsPools::new();
            let (mut remote_ams_gateway_state, mut outbox) = remote_ams_pools.parts();

            insert_known_neighbors(&mut remote_ams_gateway_state);

            let petition_index = remote_ams_gateway_state.insert_petition(subject_specification).unwrap();

            remote_ams_gateway_state.petitions[petition_index].as_mut().unwrap().destination_gateway_set = 0b11;
            remote_ams_gateway_state.insert_petition(all_subjects_specification).unwrap();
            remote_ams_gateway_state.insert_destination_module(DestinationModule { subscription_specification: subject_specification, unit_number: 0, module_number: 2 }).unwrap();
            remote_ams_gateway_state.insert_destination_module(DestinationModule { subscription_specification: all_subjects_specification, unit_number: 0, module_number: 2 }).unwrap();
            remote_ams_gateway_state.insert_destination_module(DestinationModule { subscription_specification: all_subjects_specification, unit_number: 0, module_number: 3 }).unwrap();

            assert_eq!(procedure.forward(&management_information_base, &remote_ams_gateway_state, &FIRST_NEIGHBOR, &publication.protocol_data_unit(), &mut outbox), Ok(()));
            assert_eq!(remote_transmission_count(&outbox), transmission_count);

            if transmission_count == 1 {
                assert_eq!(remote_transmitted(&outbox, 0).0, SECOND_NEIGHBOR);
            }

            let protocol_data_unit = publication.protocol_data_unit();
            let content = protocol_data_unit.content().unwrap();
            let mut sent = sent_modules(&outbox);

            assert_eq!(sent.next(), Some((0, 2, content)));
            assert_eq!(sent.next(), Some((0, 3, content)));
            assert_eq!(sent.next(), None);
        }
    }

    #[test]
    fn delivers_private_messages_from_neighbors() {
        let procedure = NeighborForwardingProcedure::new();
        let mut remote_ams_pools = RemoteAmsPools::new();
        let (mut remote_ams_gateway_state, mut outbox) = remote_ams_pools.parts();
        let send = envelope(ControlCode::SendOnReception, LOCAL_CONTINUUM_NUMBER, 2);
        let relayed_send = envelope(ControlCode::SendOnReception, 3, 2);

        insert_known_neighbors(&mut remote_ams_gateway_state);
        declare_neighbor(&mut remote_ams_gateway_state, 1, 3);

        assert_eq!(procedure.forward(&MESH, &remote_ams_gateway_state, &FIRST_NEIGHBOR, &send.protocol_data_unit(), &mut outbox), Ok(()));
        assert_eq!(sent_modules(&outbox).count(), 0);

        remote_ams_gateway_state.note_invitation(noted_assertion(2, 5)).unwrap();

        assert_eq!(procedure.forward(&MESH, &remote_ams_gateway_state, &FIRST_NEIGHBOR, &send.protocol_data_unit(), &mut outbox), Ok(()));
        assert_eq!(sent_modules(&outbox).next(), Some((0, 2, send.protocol_data_unit().content().unwrap())));
        assert_eq!(procedure.forward(&MESH, &remote_ams_gateway_state, &FIRST_NEIGHBOR, &relayed_send.protocol_data_unit(), &mut outbox), Ok(()));
        assert_eq!(remote_transmission_count(&outbox), 1);
        assert_eq!(remote_transmitted(&outbox, 0).0, SECOND_NEIGHBOR);
        assert_eq!(procedure.forward(&MESH, &remote_ams_gateway_state, &70, &send.protocol_data_unit(), &mut outbox), Ok(()));
        assert_eq!(sent_modules(&outbox).count(), 1);
    }

    #[test]
    fn delivers_announced_messages_from_neighbors() {
        let procedure = NeighborForwardingProcedure::new();
        let announcement = envelope(ControlCode::AnnounceOnReception, 0, 3);
        let relayed_announcement = envelope(ControlCode::AnnounceOnReception, 3, 3);

        for (management_information_base, transmission_count) in [(TREE, 1), (MESH, 0)] {
            let mut remote_ams_pools = RemoteAmsPools::new();
            let (mut remote_ams_gateway_state, mut outbox) = remote_ams_pools.parts();

            insert_known_neighbors(&mut remote_ams_gateway_state);
            declare_neighbor(&mut remote_ams_gateway_state, 0, 2);
            declare_neighbor(&mut remote_ams_gateway_state, 1, 3);
            remote_ams_gateway_state.note_module(NotedModuleRole { unit_number: 0, module_number: 2, role_number: 3 }).unwrap();
            remote_ams_gateway_state.note_module(NotedModuleRole { unit_number: 0, module_number: 3, role_number: 4 }).unwrap();
            remote_ams_gateway_state.note_module(NotedModuleRole { unit_number: 0, module_number: 4, role_number: 3 }).unwrap();
            remote_ams_gateway_state.note_invitation(noted_assertion(2, 5)).unwrap();
            remote_ams_gateway_state.note_invitation(noted_assertion(3, 5)).unwrap();

            assert_eq!(procedure.forward(&management_information_base, &remote_ams_gateway_state, &FIRST_NEIGHBOR, &announcement.protocol_data_unit(), &mut outbox), Ok(()));
            assert_eq!(remote_transmission_count(&outbox), transmission_count);

            let sent: [Option<(u16, u8)>; 2] = core::array::from_fn(|index| sent_modules(&outbox).nth(index).map(|(unit_number, module_number, _)| (unit_number, module_number)));

            assert_eq!(sent, [Some((0, 2)), None]);

            outbox.clear();

            assert_eq!(procedure.forward(&management_information_base, &remote_ams_gateway_state, &FIRST_NEIGHBOR, &relayed_announcement.protocol_data_unit(), &mut outbox), Ok(()));
            assert_eq!(remote_transmission_count(&outbox), 1);
            assert_eq!(remote_transmitted(&outbox, 0).0, SECOND_NEIGHBOR);
            assert_eq!(sent_modules(&outbox).count(), 0);
        }
    }
}
