pub use crate::service::memory_access_service::MemoryAccessServiceParameters;

/// CCSDS 852.0-M-1 - 3.2.2 READ.request
pub struct ReadRequest<Parameters: MemoryAccessServiceParameters> {
    pub memory_access_service_access_point_address: Parameters::MemoryAccessServiceAccessPointAddress,
    pub destination_address: Parameters::DestinationAddress,
    pub transaction_identifier: Parameters::TransactionIdentifier,
    pub memory_identifier: Parameters::MemoryIdentifier,
    pub start_memory_address: Parameters::MemoryAddress,
    pub size: Parameters::Size,
    pub priority: Option<Parameters::Priority>,
    pub channel: Option<Parameters::Channel>,
    pub authorization: Option<Parameters::Authorization>,
}

#[cfg(test)]
mod test {
    use crate::service::memory_access_service::primitive::read_request::ReadRequest;
    use crate::service::memory_access_service::test::TestParameters;

    #[test]
    fn carries_parameters() {
        let read_request = ReadRequest::<TestParameters> {
            memory_access_service_access_point_address: 0x01,
            destination_address: 0x10,
            transaction_identifier: 0x0102,
            memory_identifier: 0,
            start_memory_address: 0x1000,
            size: 2,
            priority: Some(1),
            channel: None,
            authorization: Some(0xCAFE),
        };

        assert_eq!(read_request.memory_access_service_access_point_address, 0x01);
        assert_eq!(read_request.destination_address, 0x10);
        assert_eq!(read_request.transaction_identifier, 0x0102);
        assert_eq!(read_request.memory_identifier, 0);
        assert_eq!(read_request.start_memory_address, 0x1000);
        assert_eq!(read_request.size, 2);
        assert_eq!(read_request.priority, Some(1));
        assert_eq!(read_request.channel, None);
        assert_eq!(read_request.authorization, Some(0xCAFE));
    }
}
