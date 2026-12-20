pub use crate::service::synchronization_service::SynchronizationServiceParameters;

/// CCSDS 853.0-M-1 - 3.2.2 TIME.request
pub struct TimeRequest<Parameters: SynchronizationServiceParameters> {
    pub synchronization_service_access_point_address: Parameters::SynchronizationServiceAccessPointAddress,
}

#[cfg(test)]
mod test {
    use crate::service::synchronization_service::test::TestParameters;
    use crate::service::synchronization_service::primitive::time_request::TimeRequest;

    #[test]
    fn carries_parameters() {
        let time_request = TimeRequest::<TestParameters> {
            synchronization_service_access_point_address: 0x01,
        };

        assert_eq!(time_request.synchronization_service_access_point_address, 0x01);
    }
}
