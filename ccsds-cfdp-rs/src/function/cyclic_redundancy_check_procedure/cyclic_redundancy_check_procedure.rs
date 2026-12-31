use ccsds_tc_rs::protocol_data_unit::tc_transfer_frame::frame_error_control_field::frame_error_control_field_mut::FrameErrorControlFieldMut;

use crate::protocol_data_unit::cfdp_protocol_data_unit::CYCLIC_REDUNDANCY_CHECK_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::CfdpProtocolDataUnitError;
use crate::protocol_data_unit::cfdp_protocol_data_unit::cfdp_protocol_data_unit::CfdpProtocolDataUnit;
use crate::protocol_data_unit::cfdp_protocol_data_unit::cfdp_protocol_data_unit_mut::CfdpProtocolDataUnitMut;

/// CCSDS 727.0-B-5 - 4.1 CRC Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CyclicRedundancyCheckProcedure;

impl CyclicRedundancyCheckProcedure {
    /// CCSDS 727.0-B-5 - 4.1.1 CRC Procedures at the PDU Transmitting Entity
    pub fn insert(&self, protocol_data_unit: &mut [u8]) -> Result<(), CfdpProtocolDataUnitError> {
        let cyclic_redundancy_check = Self::calculate(protocol_data_unit);

        match CfdpProtocolDataUnitMut::new(protocol_data_unit) {
            Ok(mut cfdp_protocol_data_unit) => cfdp_protocol_data_unit.set_cyclic_redundancy_check(cyclic_redundancy_check),
            Err(cfdp_protocol_data_unit_error) => Err(cfdp_protocol_data_unit_error),
        }
    }

    /// CCSDS 727.0-B-5 - 4.1.2 CRC Procedures at the PDU Receiving Entity
    pub fn validate(&self, cfdp_protocol_data_unit: &CfdpProtocolDataUnit<'_>) -> bool {
        match cfdp_protocol_data_unit.cyclic_redundancy_check() {
            Some(cyclic_redundancy_check) => cyclic_redundancy_check == Self::calculate(cfdp_protocol_data_unit.buffer()),
            None => true,
        }
    }

    /// CCSDS 727.0-B-5 - 4.1.3 CRC Validation Procedure
    fn calculate(protocol_data_unit: &[u8]) -> u16 {
        let mut cyclic_redundancy_check = [0u8; CYCLIC_REDUNDANCY_CHECK_LENGTH];
        let cyclic_redundancy_check_start = protocol_data_unit.len().saturating_sub(CYCLIC_REDUNDANCY_CHECK_LENGTH);

        match FrameErrorControlFieldMut::new(&mut cyclic_redundancy_check) {
            Ok(mut frame_error_control_field) => {
                frame_error_control_field.frame_error_control_field_encoding_procedure(&protocol_data_unit[..cyclic_redundancy_check_start]);

                frame_error_control_field.frame_error_control_field()
            },
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::cyclic_redundancy_check_procedure::cyclic_redundancy_check_procedure::CyclicRedundancyCheckProcedure;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::CfdpProtocolDataUnitError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::cfdp_protocol_data_unit::CfdpProtocolDataUnit;

    #[test]
    fn inserts_and_validates_cyclic_redundancy_check() {
        let mut protocol_data_unit = [0x22, 0, 4, 0, 1, 2, 3, 0x09, 0x80, 0, 0];

        assert_eq!(CyclicRedundancyCheckProcedure.insert(&mut protocol_data_unit), Ok(()));
        assert!(CyclicRedundancyCheckProcedure.validate(&CfdpProtocolDataUnit::new(&protocol_data_unit).unwrap()));

        protocol_data_unit[8] ^= 1;

        assert!(!CyclicRedundancyCheckProcedure.validate(&CfdpProtocolDataUnit::new(&protocol_data_unit).unwrap()));
    }

    #[test]
    fn accepts_protocol_data_unit_without_cyclic_redundancy_check() {
        let mut protocol_data_unit = [0x20, 0, 2, 0, 1, 2, 3, 0x09, 0x80];

        assert!(CyclicRedundancyCheckProcedure.validate(&CfdpProtocolDataUnit::new(&protocol_data_unit).unwrap()));
        assert_eq!(CyclicRedundancyCheckProcedure.insert(&mut protocol_data_unit), Err(CfdpProtocolDataUnitError::AbsentCyclicRedundancyCheck));
    }
}
