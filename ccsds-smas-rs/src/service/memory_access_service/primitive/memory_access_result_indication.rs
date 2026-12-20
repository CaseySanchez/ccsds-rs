pub use crate::service::memory_access_service::MemoryAccessServiceParameters;

/// CCSDS 852.0-M-1 - 3.2.6 MEMORY_ACCESS_RESULT.indication
pub struct MemoryAccessResultIndication<Parameters: MemoryAccessServiceParameters> {
    pub memory_access_service_access_point_address: Parameters::MemoryAccessServiceAccessPointAddress,
    pub destination_address: Parameters::DestinationAddress,
    pub transaction_identifier: Parameters::TransactionIdentifier,
    pub memory_identifier: Parameters::MemoryIdentifier,
    pub start_memory_address: Parameters::MemoryAddress,
    pub size: Parameters::Size,
    pub result_metadata: Parameters::ResultMetadata,
}

#[cfg(test)]
mod test {
    use crate::service::memory_access_service::primitive::memory_access_result_indication::MemoryAccessResultIndication;
    use crate::service::memory_access_service::test::TestParameters;

    #[test]
    fn carries_parameters() {
        let memory_access_result_indication = MemoryAccessResultIndication::<TestParameters> {
            memory_access_service_access_point_address: 0x01,
            destination_address: 0x10,
            transaction_identifier: 0x0102,
            memory_identifier: 0,
            start_memory_address: 0x1000,
            size: 2,
            result_metadata: 0,
        };

        assert_eq!(memory_access_result_indication.memory_access_service_access_point_address, 0x01);
        assert_eq!(memory_access_result_indication.destination_address, 0x10);
        assert_eq!(memory_access_result_indication.transaction_identifier, 0x0102);
        assert_eq!(memory_access_result_indication.memory_identifier, 0);
        assert_eq!(memory_access_result_indication.start_memory_address, 0x1000);
        assert_eq!(memory_access_result_indication.size, 2);
        assert_eq!(memory_access_result_indication.result_metadata, 0);
    }
}
