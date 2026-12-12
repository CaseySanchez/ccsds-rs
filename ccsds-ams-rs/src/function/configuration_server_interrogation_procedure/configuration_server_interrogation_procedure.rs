pub use crate::function::configuration_server_interrogation_procedure::Interrogation;

use core::time::Duration;

use crate::function::management_information_base::CommonManagementInformationBase;

/// CCSDS 735.1-B-1 - 4.2.2 Configuration Server Interrogation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ConfigurationServerInterrogationProcedure;

impl ConfigurationServerInterrogationProcedure {
    /// CCSDS 735.1-B-1 - 4.2.2 Configuration Server Interrogation
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 735.1-B-1 - 4.2.2 Configuration Server Interrogation
    pub fn interrogate<ManagementInformationBase: CommonManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, configuration_server_address: Option<&ManagementInformationBase::Address>, query_number: u32, now: Duration) -> Option<(Interrogation, ManagementInformationBase::Address)> {
        let configuration_server_addresses = management_information_base.configuration_server_addresses();

        let location_index = match configuration_server_address {
            Some(configuration_server_address) => configuration_server_addresses.iter().position(|address| address == configuration_server_address).unwrap_or(0),
            None => 0,
        };

        configuration_server_addresses.get(location_index).map(|address| {
            (
                Interrogation {
                    location_index,
                    deadline: now + management_information_base.configuration_server_response_interval(),
                    query_number,
                },
                address.clone(),
            )
        })
    }

    /// CCSDS 735.1-B-1 - 4.2.2 Configuration Server Interrogation
    pub fn iterate<ManagementInformationBase: CommonManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, interrogation: &mut Interrogation, now: Duration) -> Option<ManagementInformationBase::Address> {
        if now < interrogation.deadline {
            return None;
        }

        let configuration_server_addresses = management_information_base.configuration_server_addresses();

        if configuration_server_addresses.is_empty() {
            return None;
        }

        interrogation.location_index = (interrogation.location_index + 1) % configuration_server_addresses.len();
        interrogation.deadline = now + management_information_base.configuration_server_response_interval();

        configuration_server_addresses.get(interrogation.location_index).cloned()
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::configuration_server_interrogation_procedure::Interrogation;
    use crate::function::configuration_server_interrogation_procedure::configuration_server_interrogation_procedure::ConfigurationServerInterrogationProcedure;
    use crate::function::test::TestManagementInformationBase;

    #[test]
    fn begins_at_previously_noted_or_most_preferred_location() {
        let configuration_server_interrogation_procedure = ConfigurationServerInterrogationProcedure::new();

        assert_eq!(configuration_server_interrogation_procedure.interrogate(&TestManagementInformationBase, None, 7, Duration::ZERO), Some((Interrogation { location_index: 0, deadline: Duration::from_secs(5), query_number: 7 }, 10)));
        assert_eq!(configuration_server_interrogation_procedure.interrogate(&TestManagementInformationBase, Some(&11), 7, Duration::ZERO), Some((Interrogation { location_index: 1, deadline: Duration::from_secs(5), query_number: 7 }, 11)));
    }

    #[test]
    fn cycles_through_locations_after_response_interval() {
        let configuration_server_interrogation_procedure = ConfigurationServerInterrogationProcedure::new();
        let mut interrogation = Interrogation { location_index: 0, deadline: Duration::from_secs(5), query_number: 7 };

        assert_eq!(configuration_server_interrogation_procedure.iterate(&TestManagementInformationBase, &mut interrogation, Duration::from_secs(4)), None);
        assert_eq!(configuration_server_interrogation_procedure.iterate(&TestManagementInformationBase, &mut interrogation, Duration::from_secs(5)), Some(11));
        assert_eq!(configuration_server_interrogation_procedure.iterate(&TestManagementInformationBase, &mut interrogation, Duration::from_secs(10)), Some(10));
        assert_eq!(interrogation.deadline, Duration::from_secs(15));
    }
}
