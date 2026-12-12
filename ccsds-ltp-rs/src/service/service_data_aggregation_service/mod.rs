pub mod service_data_aggregation_indication;
pub mod service_data_aggregation_transmission_request;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceDataAggregationServiceError {
    InvalidLengthOfTheRedPartOfTheData,
}
