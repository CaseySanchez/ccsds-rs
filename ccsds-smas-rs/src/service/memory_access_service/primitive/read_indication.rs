pub use crate::service::memory_access_service::MemoryAccessServiceParameters;

/// CCSDS 852.0-M-1 - 3.2.3 READ.indication
pub struct ReadIndication<Parameters: MemoryAccessServiceParameters, Data> {
    pub memory_access_service_access_point_address: Parameters::MemoryAccessServiceAccessPointAddress,
    pub destination_address: Parameters::DestinationAddress,
    pub transaction_identifier: Parameters::TransactionIdentifier,
    pub memory_identifier: Parameters::MemoryIdentifier,
    pub start_memory_address: Parameters::MemoryAddress,
    pub size: Parameters::Size,
    pub priority: Option<Parameters::Priority>,
    pub channel: Option<Parameters::Channel>,
    pub data: Option<Data>,
    pub result_metadata: Parameters::ResultMetadata,
}

#[cfg(test)]
mod test {
    use crate::service::memory_access_service::primitive::read_indication::ReadIndication;
    use crate::service::memory_access_service::test::TestParameters;

    #[test]
    fn carries_parameters() {
        let read_indication = ReadIndication::<TestParameters, [u8; 2]> {
            memory_access_service_access_point_address: 0x01,
            destination_address: 0x10,
            transaction_identifier: 0x0102,
            memory_identifier: 0,
            start_memory_address: 0x1000,
            size: 2,
            priority: Some(1),
            channel: None,
            data: Some([0xDE, 0xAD]),
            result_metadata: 0,
        };

        assert_eq!(read_indication.memory_access_service_access_point_address, 0x01);
        assert_eq!(read_indication.destination_address, 0x10);
        assert_eq!(read_indication.transaction_identifier, 0x0102);
        assert_eq!(read_indication.memory_identifier, 0);
        assert_eq!(read_indication.start_memory_address, 0x1000);
        assert_eq!(read_indication.size, 2);
        assert_eq!(read_indication.priority, Some(1));
        assert_eq!(read_indication.channel, None);
        assert_eq!(read_indication.data, Some([0xDE, 0xAD]));
        assert_eq!(read_indication.result_metadata, 0);
    }
}
