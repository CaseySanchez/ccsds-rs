use core::convert::Infallible;

use crate::service::bundle_protocol_service::BundleProtocolServiceError;
use crate::service::bundle_protocol_service::ClassOfService;

pub mod delay_tolerant_payload_conditioning_entity;

/// CCSDS 734.2-B-1 - E3.10.2 Acknowledgment
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcknowledgmentTransmissionParameters {
    pub lifetime: u64,
    pub class_of_service: ClassOfService,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DelayTolerantPayloadConditioningEntityError<UserError = Infallible, BundleProtocolError = Infallible> {
    UserError(UserError),
    BundleProtocolError(BundleProtocolError),
    BundleProtocolServiceError(BundleProtocolServiceError),
}
