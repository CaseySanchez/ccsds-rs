pub use crate::function::Destination;
pub use crate::service::asynchronous_message_service::FaultExpression;
pub use crate::service::asynchronous_message_service::announce_request::AnnounceRequest;

use crate::function::applicable_assertion;
use crate::function::domain_includes;
use crate::function::management_information_base::ModuleManagementInformationBase;
use crate::function::module_state::module_state::ModuleState;
use crate::service::asynchronous_message_service::CONTINUUM_NUMBER_ALL_CONTINUA;

/// CCSDS 735.1-B-1 - 4.3.7 Announce
pub struct Announcement<Destinations> {
    pub destinations: Destinations,
    pub remote_ams: bool,
}

/// CCSDS 735.1-B-1 - 4.3.7 Announce
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AnnounceProcedure;

impl AnnounceProcedure {
    /// CCSDS 735.1-B-1 - 4.3.7 Announce
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 735.1-B-1 - 4.3.7 Announce
    pub fn announce<'s, ManagementInformationBase: ModuleManagementInformationBase, Address, ApplicationData: AsRef<[u8]>>(&self, management_information_base: &'s ManagementInformationBase, module_state: &'s ModuleState<'_, Address>, announce_request: &AnnounceRequest<ApplicationData>) -> Result<Announcement<impl Iterator<Item = Destination> + 's>, FaultExpression> {
        let continuum_number = announce_request.continuum_number;
        let unit_number = announce_request.unit_number;
        let role_number = announce_request.role_number;
        let subject_number = announce_request.subject_number;
        let priority = announce_request.priority;
        let flow_label = announce_request.flow_label;

        if !management_information_base.is_authorized_sender(subject_number, Some(module_state.role_number)) {
            return Err(FaultExpression::NotAuthorizedSender);
        }

        let local_continuum_number = management_information_base.local_continuum_number();
        let local = continuum_number == local_continuum_number || continuum_number == CONTINUUM_NUMBER_ALL_CONTINUA;
        let remote_ams = continuum_number != local_continuum_number;

        let destinations = module_state.noted_modules.iter().enumerate().filter_map(move |(noted_module_index, entry)| {
            let noted_module = match entry {
                Some(noted_module) if local => noted_module,
                _ => return None,
            };

            if !domain_includes(management_information_base, continuum_number, unit_number, role_number, local_continuum_number, noted_module.unit_number, noted_module.role_number) {
                return None;
            }

            if !management_information_base.is_authorized_receiver(subject_number, Some(noted_module.role_number)) {
                return None;
            }

            applicable_assertion(management_information_base, module_state.noted_invitations, noted_module.unit_number, noted_module.module_number, subject_number, true, module_state.unit_number, module_state.role_number).map(|noted_invitation| Destination {
                noted_module_index,
                delivery_vector_number: noted_invitation.delivery_vector_number,
                priority: priority.unwrap_or(noted_invitation.priority),
                flow_label: flow_label.unwrap_or(noted_invitation.flow_label),
            })
        });

        Ok(Announcement { destinations, remote_ams })
    }
}

#[cfg(test)]
mod test {
    use crate::function::Destination;
    use crate::function::announce_procedure::announce_procedure::AnnounceProcedure;
    use crate::function::module_state::module_state::ModuleState;
    use crate::function::test::LOCAL_CONTINUUM_NUMBER;
    use crate::function::test::RESTRICTED_SUBJECT_NUMBER;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::noted_assertion;
    use crate::function::test::noted_module;
    use crate::service::asynchronous_message_service::FaultExpression;
    use crate::service::asynchronous_message_service::announce_request::AnnounceRequest;

    #[test]
    fn announces_to_inviting_modules_in_domain() {
        let mut noted_modules = [Some(noted_module(0, 2, 3)), Some(noted_module(0, 3, 4)), Some(noted_module(0, 4, 3))];
        let mut noted_invitations = [Some(noted_assertion(2, 0)), Some(noted_assertion(3, 0))];
        let module_state = ModuleState::new(0, 1, 3, &mut noted_modules, &mut [], &mut noted_invitations, &mut []);

        let announce_request = AnnounceRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 3, 5, None, None, 0, None::<&[u8]>, None).unwrap();
        let mut announcement = AnnounceProcedure::new().announce(&TestManagementInformationBase, &module_state, &announce_request).unwrap();

        assert!(!announcement.remote_ams);
        assert_eq!(announcement.destinations.next(), Some(Destination { noted_module_index: 0, delivery_vector_number: 1, priority: 4, flow_label: 6 }));
        assert_eq!(announcement.destinations.next(), None);

        let announce_request = AnnounceRequest::new(0, 0, 0, 5, None, None, 0, None::<&[u8]>, None).unwrap();
        let announcement = AnnounceProcedure::new().announce(&TestManagementInformationBase, &module_state, &announce_request).unwrap();

        assert!(announcement.remote_ams);
        assert_eq!(announcement.destinations.count(), 2);

        let announce_request = AnnounceRequest::new(2, 0, 0, 5, None, None, 0, None::<&[u8]>, None).unwrap();
        let announcement = AnnounceProcedure::new().announce(&TestManagementInformationBase, &module_state, &announce_request).unwrap();

        assert!(announcement.remote_ams);
        assert_eq!(announcement.destinations.count(), 0);
    }

    #[test]
    fn enforces_authorization() {
        let module_state = ModuleState::<u32>::new(0, 1, 3, &mut [], &mut [], &mut [], &mut []);
        let announce_request = AnnounceRequest::new(LOCAL_CONTINUUM_NUMBER, 0, 0, RESTRICTED_SUBJECT_NUMBER, None, None, 0, None::<&[u8]>, None).unwrap();

        assert!(matches!(AnnounceProcedure::new().announce(&TestManagementInformationBase, &module_state, &announce_request), Err(FaultExpression::NotAuthorizedSender)));
    }
}
