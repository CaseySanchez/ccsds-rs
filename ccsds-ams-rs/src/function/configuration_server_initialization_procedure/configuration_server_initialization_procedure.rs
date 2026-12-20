pub use crate::function::MetaAmsConfiguration;
pub use crate::function::MetaAmsProcedureError;
pub use crate::function::Outbox;

use core::time::Duration;

use crate::function::MetaAmsIndication;
use crate::function::configuration_server_header;
use crate::function::configuration_server_state::ConfigurationServerStatus;
use crate::function::configuration_server_state::configuration_server_state::ConfigurationServerState;
use crate::function::management_information_base::ConfigurationServerManagementInformationBase;
use crate::function::no_supplementary_data;
use crate::function::store_meta_ams_protocol_data_unit;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;

/// CCSDS 735.1-B-1 - 4.2.1 Configuration Server Initialization
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigurationServerInitializationProcedure<'c> {
    pub meta_ams_configuration: MetaAmsConfiguration<'c>,
}

impl<'c> ConfigurationServerInitializationProcedure<'c> {
    /// CCSDS 735.1-B-1 - 4.2.1 Configuration Server Initialization
    pub fn new(meta_ams_configuration: MetaAmsConfiguration<'c>) -> Self {
        Self { meta_ams_configuration }
    }

    /// CCSDS 735.1-B-1 - 4.2.1.1 Configuration Server Initialization
    pub fn next_expiration<ManagementInformationBase: ConfigurationServerManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, configuration_server_state: &ConfigurationServerState<'_, ManagementInformationBase::Address>) -> Option<Duration> {
        if configuration_server_state.status != ConfigurationServerStatus::Running {
            return None;
        }

        match configuration_server_state.advertisement_sent {
            Some(advertisement_sent) => advertisement_sent.checked_add(management_information_base.module_loss_imputation_interval()),
            None => Some(Duration::ZERO),
        }
    }

    /// CCSDS 735.1-B-1 - 4.2.1.1 Configuration Server Initialization
    pub fn initialize<ManagementInformationBase: ConfigurationServerManagementInformationBase>(&self, management_information_base: &ManagementInformationBase, configuration_server_state: &mut ConfigurationServerState<'_, ManagementInformationBase::Address>, now: Duration, outbox: &mut Outbox<'_, ManagementInformationBase::Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBase::Error>> {
        if configuration_server_state.status != ConfigurationServerStatus::Running {
            return Ok(());
        }

        if let Some(advertisement_sent) = configuration_server_state.advertisement_sent
            && now.saturating_sub(advertisement_sent) < management_information_base.module_loss_imputation_interval()
        {
            return Ok(());
        }

        configuration_server_state.advertisement_sent = Some(now);

        let lower_ranking_addresses = match management_information_base.configuration_server_addresses().get(configuration_server_state.location_index + 1..) {
            Some(lower_ranking_addresses) => lower_ranking_addresses,
            None => return Ok(()),
        };

        if lower_ranking_addresses.is_empty() {
            return Ok(());
        }

        let meta_ams_header = configuration_server_header(MetaAmsProtocolDataUnitType::IAmRunning, 0);

        let (message_start, message_end) = match store_meta_ams_protocol_data_unit(management_information_base, &self.meta_ams_configuration, &meta_ams_header, now, no_supplementary_data, outbox) {
            Ok(range) => range,
            Err(meta_ams_procedure_error) => return Err(meta_ams_procedure_error),
        };

        for address in lower_ranking_addresses {
            if let Err(meta_ams_procedure_error) = outbox.transmit(address.clone(), message_start, message_end) {
                return Err(meta_ams_procedure_error);
            }
        }

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 4.2.1.2 Configuration Server Initialization
    pub fn cease<Address, ManagementInformationBaseError>(&self, configuration_server_state: &mut ConfigurationServerState<'_, Address>, outbox: &mut Outbox<'_, Address>) -> Result<(), MetaAmsProcedureError<ManagementInformationBaseError>> {
        if configuration_server_state.status == ConfigurationServerStatus::Stopped {
            return Ok(());
        }

        configuration_server_state.status = ConfigurationServerStatus::Stopped;

        outbox.indicate(MetaAmsIndication::CeaseOperations)
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::MetaAmsIndication;
    use crate::function::configuration_server_initialization_procedure::configuration_server_initialization_procedure::ConfigurationServerInitializationProcedure;
    use crate::function::configuration_server_state::ConfigurationServerStatus;
    use crate::function::configuration_server_state::configuration_server_state::ConfigurationServerState;
    use crate::function::test::TEST_META_AMS_CONFIGURATION;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::TestOutbox;
    use crate::function::test::indications;
    use crate::function::test::transmission_count;
    use crate::function::test::transmitted;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;

    #[test]
    fn sends_i_am_running_to_lower_ranking_locations_every_n5_seconds() {
        let procedure = ConfigurationServerInitializationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut configuration_server_state = ConfigurationServerState::<u32>::new(0, &mut [], Duration::ZERO);
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        assert_eq!(procedure.initialize(&TestManagementInformationBase, &mut configuration_server_state, Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 1);

        let (address, meta_ams_message) = transmitted(&outbox, 0);

        assert_eq!(address, 11);
        assert_eq!(meta_ams_message.meta_ams_header.meta_ams_protocol_data_unit_type, MetaAmsProtocolDataUnitType::IAmRunning);
        assert_eq!(meta_ams_message.meta_ams_header.senders_venture_number, 0);

        outbox.clear();

        assert_eq!(procedure.initialize(&TestManagementInformationBase, &mut configuration_server_state, Duration::from_secs(59), &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 0);
        assert_eq!(procedure.initialize(&TestManagementInformationBase, &mut configuration_server_state, Duration::from_secs(60), &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 1);
    }

    #[test]
    fn sends_nothing_from_least_preferred_location() {
        let procedure = ConfigurationServerInitializationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut configuration_server_state = ConfigurationServerState::<u32>::new(1, &mut [], Duration::ZERO);
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        assert_eq!(procedure.initialize(&TestManagementInformationBase, &mut configuration_server_state, Duration::ZERO, &mut outbox), Ok(()));
        assert_eq!(transmission_count(&outbox), 0);
    }

    #[test]
    fn ceases_operations_on_i_am_running() {
        let procedure = ConfigurationServerInitializationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut configuration_server_state = ConfigurationServerState::<u32>::new(1, &mut [], Duration::ZERO);
        let mut test_outbox = TestOutbox::new();
        let mut outbox = test_outbox.outbox();

        assert_eq!(procedure.cease::<u32, ()>(&mut configuration_server_state, &mut outbox), Ok(()));
        assert_eq!(procedure.cease::<u32, ()>(&mut configuration_server_state, &mut outbox), Ok(()));
        assert_eq!(configuration_server_state.status, ConfigurationServerStatus::Stopped);
        assert_eq!(indications(&outbox).count(), 1);
        assert_eq!(indications(&outbox).next(), Some(&MetaAmsIndication::CeaseOperations));
    }

    #[test]
    fn reports_advertisement_deadline() {
        let procedure = ConfigurationServerInitializationProcedure::new(TEST_META_AMS_CONFIGURATION);
        let mut noted_registrars = [None, None];
        let mut configuration_server_state = ConfigurationServerState::new(0, &mut noted_registrars, Duration::ZERO);

        assert_eq!(procedure.next_expiration(&TestManagementInformationBase, &configuration_server_state), Some(Duration::ZERO));

        configuration_server_state.advertisement_sent = Some(Duration::from_secs(4));

        assert_eq!(procedure.next_expiration(&TestManagementInformationBase, &configuration_server_state), Some(Duration::from_secs(64)));

        configuration_server_state.status = ConfigurationServerStatus::Stopped;

        assert_eq!(procedure.next_expiration(&TestManagementInformationBase, &configuration_server_state), None);
    }
}
