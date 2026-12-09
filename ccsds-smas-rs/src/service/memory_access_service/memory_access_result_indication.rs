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
