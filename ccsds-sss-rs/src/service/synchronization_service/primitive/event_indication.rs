pub use crate::service::synchronization_service::SynchronizationServiceParameters;

/// CCSDS 853.0-M-1 - 3.2.5 EVENT.indication
pub struct EventIndication<Parameters: SynchronizationServiceParameters> {
    pub synchronization_service_access_point_address: Parameters::SynchronizationServiceAccessPointAddress,
    pub event_identifier: Parameters::EventIdentifier,
    pub event_time: Parameters::EventTime,
    pub event_data: Parameters::EventData,
}

#[cfg(test)]
mod test {
    use crate::service::synchronization_service::primitive::event_indication::EventIndication;
    use crate::service::synchronization_service::test::TestParameters;

    #[test]
    fn carries_parameters() {
        let event_indication = EventIndication::<TestParameters> {
            synchronization_service_access_point_address: 0x01,
            event_identifier: 7,
            event_time: 0x0102_0304,
            event_data: 0xCAFE,
        };

        assert_eq!(event_indication.synchronization_service_access_point_address, 0x01);
        assert_eq!(event_indication.event_identifier, 7);
        assert_eq!(event_indication.event_time, 0x0102_0304);
        assert_eq!(event_indication.event_data, 0xCAFE);
    }
}
