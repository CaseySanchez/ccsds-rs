pub use crate::service::memory_access_service::MemoryAccessServiceParameters;

/// CCSDS 852.0-M-1 - 3.2.4 WRITE.request
pub struct WriteRequest<Parameters: MemoryAccessServiceParameters, Data> {
    pub memory_access_service_access_point_address: Parameters::MemoryAccessServiceAccessPointAddress,
    pub destination_address: Parameters::DestinationAddress,
    pub transaction_identifier: Parameters::TransactionIdentifier,
    pub memory_identifier: Parameters::MemoryIdentifier,
    pub start_memory_address: Parameters::MemoryAddress,
    pub size: Parameters::Size,
    pub priority: Option<Parameters::Priority>,
    pub channel: Option<Parameters::Channel>,
    pub data: Data,
    pub acknowledge: Option<bool>,
    pub authorization: Option<Parameters::Authorization>,
    pub verification: Option<bool>,
}

#[cfg(test)]
mod test {
    use crate::service::memory_access_service::test::TestParameters;
    use crate::service::memory_access_service::primitive::write_request::WriteRequest;

    #[test]
    fn carries_parameters() {
        let write_request = WriteRequest::<TestParameters, [u8; 2]> {
            memory_access_service_access_point_address: 0x01,
            destination_address: 0x10,
            transaction_identifier: 0x0102,
            memory_identifier: 0,
            start_memory_address: 0x1000,
            size: 2,
            priority: Some(1),
            channel: None,
            data: [0xDE, 0xAD],
            acknowledge: Some(true),
            authorization: None,
            verification: None,
        };

        assert_eq!(write_request.memory_access_service_access_point_address, 0x01);
        assert_eq!(write_request.destination_address, 0x10);
        assert_eq!(write_request.transaction_identifier, 0x0102);
        assert_eq!(write_request.memory_identifier, 0);
        assert_eq!(write_request.start_memory_address, 0x1000);
        assert_eq!(write_request.size, 2);
        assert_eq!(write_request.priority, Some(1));
        assert_eq!(write_request.channel, None);
        assert_eq!(write_request.data, [0xDE, 0xAD]);
        assert_eq!(write_request.acknowledge, Some(true));
        assert_eq!(write_request.authorization, None);
        assert_eq!(write_request.verification, None);
    }
}
