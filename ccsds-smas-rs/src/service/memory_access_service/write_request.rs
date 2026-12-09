pub use crate::service::memory_access_service::MemoryAccessServiceParameters;
pub use crate::service_data_unit::data::data::Data;

/// CCSDS 852.0-M-1 - 3.2.4 WRITE.request
pub struct WriteRequest<'a, Parameters: MemoryAccessServiceParameters> {
    pub memory_access_service_access_point_address: Parameters::MemoryAccessServiceAccessPointAddress,
    pub destination_address: Parameters::DestinationAddress,
    pub transaction_identifier: Parameters::TransactionIdentifier,
    pub memory_identifier: Parameters::MemoryIdentifier,
    pub start_memory_address: Parameters::MemoryAddress,
    pub size: Parameters::Size,
    pub priority: Option<Parameters::Priority>,
    pub channel: Option<Parameters::Channel>,
    pub data: Data<'a>,
    pub acknowledge: Option<bool>,
    pub authorization: Option<Parameters::Authorization>,
    pub verification: Option<bool>,
}
