use crate::function::management_information_base::ManagementInformationBase;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::Direction;

/// CCSDS 727.0-B-5 - 4.5 PDU Forwarding Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProtocolDataUnitForwardingProcedure;

impl ProtocolDataUnitForwardingProcedure {
    /// CCSDS 727.0-B-5 - 4.5.2 PDU Forwarding Procedures
    pub fn unitdata_transfer_address<Mib: ManagementInformationBase>(&self, management_information_base: &Mib, entity_identifier: u64) -> Option<Mib::Address> {
        management_information_base.remote_entity_configuration_information(entity_identifier).map(|remote_entity_configuration_information| remote_entity_configuration_information.unitdata_transfer_address)
    }

    /// CCSDS 727.0-B-5 - 4.5.4 PDU Forwarding Procedures
    pub fn is_accepted(&self, local_entity_identifier: u64, direction: Direction, source_entity_identifier: u64, destination_entity_identifier: u64) -> bool {
        match direction {
            Direction::TowardFileReceiver => destination_entity_identifier == local_entity_identifier,
            Direction::TowardFileSender => source_entity_identifier == local_entity_identifier,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::test_support::TestManagementInformationBase;
    use crate::function::protocol_data_unit_forwarding_procedure::protocol_data_unit_forwarding_procedure::ProtocolDataUnitForwardingProcedure;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::Direction;

    #[test]
    fn accepts_protocol_data_units_addressed_to_local_entity() {
        assert!(ProtocolDataUnitForwardingProcedure.is_accepted(2, Direction::TowardFileReceiver, 1, 2));
        assert!(!ProtocolDataUnitForwardingProcedure.is_accepted(2, Direction::TowardFileReceiver, 2, 1));
        assert!(ProtocolDataUnitForwardingProcedure.is_accepted(1, Direction::TowardFileSender, 1, 2));
        assert!(!ProtocolDataUnitForwardingProcedure.is_accepted(2, Direction::TowardFileSender, 1, 2));
    }

    #[test]
    fn obtains_address_from_management_information_base() {
        let management_information_base = TestManagementInformationBase::new(1);

        assert_eq!(ProtocolDataUnitForwardingProcedure.unitdata_transfer_address(&management_information_base, 2), Some(1002));
        assert_eq!(ProtocolDataUnitForwardingProcedure.unitdata_transfer_address(&management_information_base, 9), None);
    }
}
