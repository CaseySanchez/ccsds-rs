use core::time::Duration;

use crate::protocol_data_unit::segment::extension::authentication_extension::Ciphersuite;

/// CCSDS 734.1-B-1 - C2 Local Engine Configuration Information
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatingInterval {
    pub start: Duration,
    pub end: Duration,
}

/// CCSDS 734.1-B-1 - C3 Remote Engine Configuration Information
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthenticationKey<'a> {
    pub ciphersuite: Ciphersuite,
    pub key: &'a [u8],
}

/// CCSDS 734.1-B-1 - C2 Local Engine Configuration Information
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalEngineConfigurationInformation<'a> {
    pub local_engine_identifier: u64,
    pub checkpoint_retransmission_limit: u64,
    pub report_segment_retransmission_limit: u64,
    pub reception_problem_limit: u64,
    pub cancellation_segment_retransmission_limit: u64,
    pub retransmission_cycle_limit: u64,
    pub local_queuing_and_processing_delay: Duration,
    pub local_operating_schedule: &'a [OperatingInterval],
    pub service_data_aggregation_aggregation_size: usize,
    pub service_data_aggregation_aggregation_time: Duration,
    pub implements_green_part_data: bool,
}

/// CCSDS 734.1-B-1 - C3 Remote Engine Configuration Information
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoteEngineConfigurationInformation<'a, Address> {
    pub remote_engine_identifier: u64,
    pub underlying_communication_protocols_address: Address,
    pub maximum_segment_length: usize,
    pub one_way_light_time_outbound: Duration,
    pub one_way_light_time_inbound: Duration,
    pub remote_queuing_and_processing_delay: Duration,
    pub remote_operating_schedule: &'a [OperatingInterval],
    pub use_authentication_when_sending: bool,
    pub allowable_authentication_ciphersuites: &'a [Ciphersuite],
    pub sending_authentication_keys: &'a [AuthenticationKey<'a>],
    pub require_authentication_on_incoming_sessions: bool,
    pub receiving_authentication_keys: &'a [AuthenticationKey<'a>],
}

/// CCSDS 734.1-B-1 - C1 Basic Requirements
pub trait ManagementInformationBase {
    type Address: Copy;

    /// CCSDS 734.1-B-1 - C2 Local Engine Configuration Information
    fn local_engine_configuration_information(&self) -> LocalEngineConfigurationInformation<'_>;

    /// CCSDS 734.1-B-1 - C3 Remote Engine Configuration Information
    fn remote_engine_configuration_information(&self, remote_engine_identifier: u64) -> Option<RemoteEngineConfigurationInformation<'_, Self::Address>>;
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::management_information_base::AuthenticationKey;
    use crate::function::management_information_base::LocalEngineConfigurationInformation;
    use crate::function::management_information_base::ManagementInformationBase;
    use crate::function::management_information_base::OperatingInterval;
    use crate::function::management_information_base::RemoteEngineConfigurationInformation;
    use crate::protocol_data_unit::segment::extension::authentication_extension::Ciphersuite;
    use crate::protocol_data_unit::segment::extension::authentication_extension::NULL_CIPHERSUITE_HMAC_KEY;

    const OPERATING_SCHEDULE: [OperatingInterval; 1] = [OperatingInterval {
        start: Duration::from_secs(0),
        end: Duration::from_secs(3600),
    }];
    const CIPHERSUITES: [Ciphersuite; 1] = [Ciphersuite::Null];
    const KEYS: [AuthenticationKey; 1] = [AuthenticationKey {
        ciphersuite: Ciphersuite::Null,
        key: &NULL_CIPHERSUITE_HMAC_KEY,
    }];

    struct TestManagementInformationBase;

    impl ManagementInformationBase for TestManagementInformationBase {
        type Address = u16;

        fn local_engine_configuration_information(&self) -> LocalEngineConfigurationInformation<'_> {
            LocalEngineConfigurationInformation {
                local_engine_identifier: 0x4000,
                checkpoint_retransmission_limit: 3,
                report_segment_retransmission_limit: 3,
                reception_problem_limit: 3,
                cancellation_segment_retransmission_limit: 3,
                retransmission_cycle_limit: 3,
                local_queuing_and_processing_delay: Duration::from_secs(2),
                local_operating_schedule: &OPERATING_SCHEDULE,
                service_data_aggregation_aggregation_size: 1024,
                service_data_aggregation_aggregation_time: Duration::from_secs(1),
                implements_green_part_data: true,
            }
        }

        fn remote_engine_configuration_information(&self, remote_engine_identifier: u64) -> Option<RemoteEngineConfigurationInformation<'_, Self::Address>> {
            if remote_engine_identifier != 0x4001 {
                return None;
            }

            Some(RemoteEngineConfigurationInformation {
                remote_engine_identifier,
                underlying_communication_protocols_address: 1113,
                maximum_segment_length: 1024,
                one_way_light_time_outbound: Duration::from_secs(1),
                one_way_light_time_inbound: Duration::from_secs(1),
                remote_queuing_and_processing_delay: Duration::from_secs(2),
                remote_operating_schedule: &OPERATING_SCHEDULE,
                use_authentication_when_sending: true,
                allowable_authentication_ciphersuites: &CIPHERSUITES,
                sending_authentication_keys: &KEYS,
                require_authentication_on_incoming_sessions: true,
                receiving_authentication_keys: &KEYS,
            })
        }
    }

    #[test]
    fn provides_local_and_remote_engine_configuration_information() {
        let management_information_base = TestManagementInformationBase;

        assert_eq!(management_information_base.local_engine_configuration_information().local_engine_identifier, 0x4000);
        assert_eq!(management_information_base.remote_engine_configuration_information(0x4001).unwrap().underlying_communication_protocols_address, 1113);
        assert!(management_information_base.remote_engine_configuration_information(0x4002).is_none());
    }
}
