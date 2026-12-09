pub use crate::service::memory_access_service::MemoryAccessServiceParameters;
pub use crate::service_data_unit::data::data::Data;

/// CCSDS 852.0-M-1 - 3.2.3 READ.indication
pub struct ReadIndication<'a, Parameters: MemoryAccessServiceParameters> {
    pub memory_access_service_access_point_address: Parameters::MemoryAccessServiceAccessPointAddress,
    pub destination_address: Parameters::DestinationAddress,
    pub transaction_identifier: Parameters::TransactionIdentifier,
    pub memory_identifier: Parameters::MemoryIdentifier,
    pub start_memory_address: Parameters::MemoryAddress,
    pub size: Parameters::Size,
    pub priority: Option<Parameters::Priority>,
    pub channel: Option<Parameters::Channel>,
    pub data: Option<Data<'a>>,
    pub result_metadata: Parameters::ResultMetadata,
}
