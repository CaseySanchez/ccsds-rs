pub use crate::service::synchronization_service::SynchronizationServiceParameters;

/// CCSDS 853.0-M-1 - 3.2.3 TIME.indication
pub struct TimeIndication<Parameters: SynchronizationServiceParameters> {
    pub synchronization_service_access_point_address: Parameters::SynchronizationServiceAccessPointAddress,
    pub time: Parameters::Time,
}

#[cfg(test)]
mod test {
    use crate::service::synchronization_service::test::TestParameters;
    use crate::service::synchronization_service::primitive::time_indication::TimeIndication;

    #[test]
    fn carries_parameters() {
        let time_indication = TimeIndication::<TestParameters> {
            synchronization_service_access_point_address: 0x01,
            time: 0x0102_0304,
        };

        assert_eq!(time_indication.synchronization_service_access_point_address, 0x01);
        assert_eq!(time_indication.time, 0x0102_0304);
    }
}
