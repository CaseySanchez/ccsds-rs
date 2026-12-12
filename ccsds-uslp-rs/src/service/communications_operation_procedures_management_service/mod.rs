pub mod directive_request;
pub mod directive_notify_indication;
pub mod async_notify_indication;

use core::marker::PhantomData;

use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::ServiceType;
use crate::service::UslpSpaceDataLinkProtocolParameters;

/// CCSDS 232.1-B-2 - 3.2.2 FOP-1 Interface to Higher Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestIdentifier<DirectiveIdentifier, ServiceDataUnitIdentifier> {
    DirectiveIdentifier(DirectiveIdentifier),
    TransferFrameDataField {
        multiplexer_access_point_identifier: u8,
        service_data_unit_identifier: Option<ServiceDataUnitIdentifier>,
        service_type: ServiceType,
    },
}

/// CCSDS 732.1-B-3 - 3.12 COPs Management Service
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UslpCommunicationsOperationProcedureParameters<Parameters> {
    parameters: PhantomData<Parameters>,
}

impl<Parameters: UslpSpaceDataLinkProtocolParameters> ccsds_cop1_rs::service::CommunicationsOperationProcedureParameters for UslpCommunicationsOperationProcedureParameters<Parameters> {
    type GlobalVirtualChannelIdentifier = GlobalVirtualChannelIdentifier;
    type RequestIdentifier = RequestIdentifier<Parameters::DirectiveIdentifier, Parameters::ServiceDataUnitIdentifier>;
}
