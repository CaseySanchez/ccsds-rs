use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use crate::protocol_data_unit::bundle_processing_control_flags::Priority;
use crate::protocol_data_unit::bundle_processing_control_flags::bundle_processing_control_flags::BundleProcessingControlFlags;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use crate::protocol_data_unit::extended_class_of_service_block::ExtendedClassOfServiceBlockError;
use crate::protocol_data_unit::extended_class_of_service_block::extended_class_of_service_block::ExtendedClassOfServiceBlock;
use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;

pub mod bundle_delivery_indication;
pub mod cancel_request;
pub mod change_registration_state_request;
pub mod deregister_request;
pub mod local_bundle_identifier_indication;
pub mod poll_request;
pub mod register_request;
pub mod send_request;

/// CCSDS 734.2-B-1 - 4.3.5 Class-of-Service Parameter
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassOfService {
    Bulk,
    Normal,
    Expedited,
}

impl From<ClassOfService> for Priority {
    fn from(class_of_service: ClassOfService) -> Self {
        match class_of_service {
            ClassOfService::Bulk => Priority::Bulk,
            ClassOfService::Normal => Priority::Normal,
            ClassOfService::Expedited => Priority::Expedited,
        }
    }
}

/// CCSDS 734.2-B-1 - 4.3.6 Delivery Options Parameter
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DeliveryOptions {
    pub bundle_processing_control_flags: BundleProcessingControlFlags,
    pub extended_class_of_service: Option<ExtendedClassOfServiceBlock>,
}

/// CCSDS 734.2-B-1 - 4.3.10 Delivery Failure Action
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryFailureAction {
    Defer,
    Abandon,
}

/// CCSDS 734.2-B-1 - 4.3.11 Registration State
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationState {
    Active,
    Passive,
}

/// CCSDS 734.2-B-1 - 4.3.9 Local Bundle ID
pub type LocalBundleIdentifier = u64;

/// CCSDS 734.2-B-1 - 4.3.12 Header Information
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeaderInformation<'a> {
    pub source_endpoint_identifier: EndpointIdentifier<'a>,
    pub destination_endpoint_identifier: EndpointIdentifier<'a>,
    pub creation_timestamp: CreationTimestamp,
    pub remaining_time_to_live: u64,
    pub time_of_delivery: DelayTolerantNetworkingTime,
    pub application_data_unit_is_an_administrative_record: bool,
    pub acknowledgement_by_application_is_requested: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BundleProtocolServiceError {
    ExtendedClassOfServiceBlockError(ExtendedClassOfServiceBlockError),
}
