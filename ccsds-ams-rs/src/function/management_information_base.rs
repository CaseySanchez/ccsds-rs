use core::time::Duration;

use crate::function::remote_ams_gateway_state::KnownNeighbor;
use crate::function::remote_ams_gateway_state::NetworkConfiguration;
use crate::service::asynchronous_message_service::DeliveryPointSpecification;
use crate::service::asynchronous_message_service::ServiceMode;

/// CCSDS 735.1-B-1 - 8.1 Module MIB
pub trait CommonManagementInformationBase {
    type Address: Clone + PartialEq;
    type Error;

    /// CCSDS 735.1-B-1 - 8.1 Module MIB
    fn local_continuum_number(&self) -> u16;

    /// CCSDS 735.1-B-1 - 1.3.4.3 Terms Defined in This Recommended Standard
    fn configuration_server_response_interval(&self) -> Duration;

    /// CCSDS 735.1-B-1 - 1.3.4.3 Terms Defined in This Recommended Standard
    fn registrar_response_interval(&self) -> Duration;

    /// CCSDS 735.1-B-1 - 1.3.4.3 Terms Defined in This Recommended Standard
    fn registrar_heartbeat_interval(&self) -> Duration;

    /// CCSDS 735.1-B-1 - 1.3.4.3 Terms Defined in This Recommended Standard
    fn missing_heartbeat_limit(&self) -> u32;

    /// CCSDS 735.1-B-1 - 1.3.4.3 Terms Defined in This Recommended Standard
    fn module_heartbeat_interval(&self) -> Duration {
        // $N4 = 2 \cdot N3$
        self.registrar_heartbeat_interval().saturating_mul(2)
    }

    /// CCSDS 735.1-B-1 - 1.3.4.3 Terms Defined in This Recommended Standard
    fn module_loss_imputation_interval(&self) -> Duration {
        // $N5 = N6 \cdot N4$
        self.module_heartbeat_interval().saturating_mul(self.missing_heartbeat_limit())
    }

    /// CCSDS 735.1-B-1 - 8.1 Module MIB
    fn configuration_server_addresses(&self) -> &[Self::Address];

    /// CCSDS 735.1-B-1 - 5.1.5.2 MAMS Endpoint Name
    fn meta_ams_address(&self, meta_ams_endpoint_name: &[u8]) -> Option<Self::Address>;

    /// CCSDS 735.1-B-1 - 5.1.4 Meta-AMS Digital Signatures
    fn digital_signature(&self, buffer: &mut [u8]) -> Result<usize, Self::Error>;

    /// CCSDS 735.1-B-1 - 4.1 General
    fn is_authentic(&self, senders_venture_number: u8, senders_unit_number: u16, senders_role_number: u8, digital_signature: &[u8]) -> bool;
}

/// CCSDS 735.1-B-1 - 8.1 Module MIB
pub trait ModuleManagementInformationBase: CommonManagementInformationBase {
    /// CCSDS 735.1-B-1 - 1.3.4.3 Terms Defined in This Recommended Standard
    fn unit_contains(&self, containing_unit_number: u16, contained_unit_number: u16) -> bool;

    /// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
    fn is_authorized_sender(&self, subject_number: i16, role_number: Option<u8>) -> bool;

    /// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
    fn is_authorized_receiver(&self, subject_number: i16, role_number: Option<u8>) -> bool;

    /// CCSDS 735.1-B-1 - 4.3.1 Message Transmission
    fn encode_application_data(&self, subject_number: i16, application_data: &[u8], buffer: &mut [u8]) -> Result<usize, Self::Error>;

    /// CCSDS 735.1-B-1 - 4.3.8 Receive
    fn decode_application_data(&self, subject_number: i16, application_data: &[u8], buffer: &mut [u8]) -> Result<usize, Self::Error>;

    /// CCSDS 735.1-B-1 - 3.1.2 Service Primitive Parameters
    fn venture_number(&self, application_name: &[u8], authority_name: &[u8]) -> Option<u8>;

    /// CCSDS 735.1-B-1 - 8.1 Module MIB
    fn primary_transport_service_name(&self) -> &[u8];

    /// CCSDS 735.1-B-1 - 8.1 Module MIB
    fn default_meta_ams_delivery_point_specification(&self) -> &[u8];

    /// CCSDS 735.1-B-1 - 8.1 Module MIB
    fn default_delivery_specification(&self) -> &[DeliveryPointSpecification<'_>];

    /// CCSDS 735.1-B-1 - A2 Endpoint Representations
    fn endpoint_name(&self, transport_service_name: &[u8], transport_service_endpoint_specification: &[u8], buffer: &mut [u8]) -> Result<usize, Self::Error>;

    /// CCSDS 735.1-B-1 - 8.1 Module MIB
    fn transport_service_mode(&self, transport_service_name: &[u8]) -> Option<ServiceMode>;

    /// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
    fn delivery_vector_number(&self, service_mode: ServiceMode) -> u8;

    /// CCSDS 735.1-B-1 - 5.1.5.7 Delivery Vector
    fn service_mode(&self, delivery_vector_number: u8) -> Option<ServiceMode>;

    /// CCSDS 735.1-B-1 - 4.2.5 Module Registration
    fn delivery_point_address(&self, transport_service_name: &[u8], endpoint_name: &[u8]) -> Option<Self::Address>;
}

/// CCSDS 735.1-B-1 - 8.2 Registrar MIB
pub trait RegistrarManagementInformationBase: CommonManagementInformationBase {
    /// CCSDS 735.1-B-1 - 8.2 Registrar MIB
    fn resynchronization_interval(&self) -> Duration;
}

/// CCSDS 735.1-B-1 - 8.3 Configuration Server MIB
pub trait ConfigurationServerManagementInformationBase: CommonManagementInformationBase {
    /// CCSDS 735.1-B-1 - 8.3 Configuration Server MIB
    fn is_known_cell(&self, venture_number: u8, unit_number: u16) -> bool;

    /// CCSDS 735.1-B-1 - 8.3 Configuration Server MIB
    fn number_of_cells(&self, venture_number: u8) -> usize;
}

/// CCSDS 735.1-B-1 - 4.4 Remote AMS Gateway Procedures
pub trait RemoteAmsGatewayManagementInformationBase: ModuleManagementInformationBase {
    type Neighbor: Clone + PartialEq;

    /// CCSDS 735.1-B-1 - 4.4.2.1 Initial Declaration
    fn known_neighbors(&self) -> &[KnownNeighbor<Self::Neighbor>];

    /// CCSDS 735.1-B-1 - 4.4.1 Overview
    fn network_configuration(&self) -> NetworkConfiguration;
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::management_information_base::CommonManagementInformationBase;
    use crate::function::test::TestManagementInformationBase;

    #[test]
    fn derives_module_heartbeat_interval() {
        assert_eq!(TestManagementInformationBase.registrar_heartbeat_interval(), Duration::from_secs(10));
        assert_eq!(TestManagementInformationBase.module_heartbeat_interval(), Duration::from_secs(20));
    }

    #[test]
    fn derives_module_loss_imputation_interval() {
        assert_eq!(TestManagementInformationBase.missing_heartbeat_limit(), 3);
        assert_eq!(TestManagementInformationBase.module_loss_imputation_interval(), Duration::from_secs(60));
    }
}
