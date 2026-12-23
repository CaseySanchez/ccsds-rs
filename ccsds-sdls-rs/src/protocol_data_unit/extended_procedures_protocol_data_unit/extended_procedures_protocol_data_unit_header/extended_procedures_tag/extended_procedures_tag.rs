pub use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ExtendedProceduresTagError;
pub use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ProcedureType;
pub use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ServiceGroup;

use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::EXTENDED_PROCEDURES_TAG_LENGTH;

/// CCSDS 355.1-B-1 - 5.3.2.2.1.2 Extended Procedures Tag
pub struct ExtendedProceduresTag<'a> {
    buffer: &'a [u8],
}

impl<'a> ExtendedProceduresTag<'a> {
    /// CCSDS 355.1-B-1 - 5.3.2.2.1.2 Extended Procedures Tag
    pub fn new(buffer: &'a [u8]) -> Result<Self, ExtendedProceduresTagError> {
        if buffer.len() != EXTENDED_PROCEDURES_TAG_LENGTH {
            return Err(ExtendedProceduresTagError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2.1.2 Extended Procedures Tag
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2.2.1 Procedure Type Flag
    pub fn procedure_type(&self) -> ProcedureType {
        let mut procedure_type = 0u8;

        procedure_type |= (self.buffer[0] & 0b1000_0000) >> 7;

        match ProcedureType::try_from(procedure_type) {
            Ok(procedure_type) => procedure_type,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2.2.2 User Flag
    pub fn user_flag(&self) -> bool {
        let mut user_flag = 0u8;

        user_flag |= self.buffer[0] & 0b0100_0000;

        user_flag != 0
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2.2.3 Service Group Field
    pub fn service_group(&self) -> ServiceGroup {
        let mut service_group = 0u8;

        service_group |= (self.buffer[0] & 0b0011_0000) >> 4;

        match ServiceGroup::try_from(service_group) {
            Ok(service_group) => service_group,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2.2.4 Procedure Identification Field
    pub fn procedure_identification(&self) -> u8 {
        let mut procedure_identification = 0u8;

        procedure_identification |= self.buffer[0] & 0b0000_1111;

        procedure_identification
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2.1.2 Extended Procedures Tag
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::EXTENDED_PROCEDURES_TAG_LENGTH;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ExtendedProceduresTagError;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::KeyManagementProcedure;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ProcedureType;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::SecurityAssociationManagementProcedure;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::SecurityMonitoringAndControlProcedure;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ServiceGroup;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::extended_procedures_tag::ExtendedProceduresTag;

    #[test]
    fn reads_each_field() {
        let buffer = [0b0011_0111];

        match ExtendedProceduresTag::new(&buffer) {
            Ok(extended_procedures_tag) => {
                assert_eq!(extended_procedures_tag.procedure_type(), ProcedureType::Command);
                assert!(!extended_procedures_tag.user_flag());
                assert_eq!(extended_procedures_tag.service_group(), ServiceGroup::SecurityMonitoringAndControl);
                assert_eq!(extended_procedures_tag.procedure_identification(), 0b0111);
                assert_eq!(SecurityMonitoringAndControlProcedure::try_from(extended_procedures_tag.procedure_identification()), Ok(SecurityMonitoringAndControlProcedure::ResetAlarmFlag));
            },
            Err(extended_procedures_tag_error) => panic!("invalid extended procedures tag: {:?}", extended_procedures_tag_error),
        }
    }

    #[test]
    fn maps_procedure_identifications() {
        assert_eq!(KeyManagementProcedure::try_from(0b0110), Ok(KeyManagementProcedure::KeyDestruction));
        assert_eq!(KeyManagementProcedure::try_from(0b0101), Err(ExtendedProceduresTagError::UnassignedProcedureIdentification));
        assert_eq!(SecurityAssociationManagementProcedure::try_from(0b0000), Ok(SecurityAssociationManagementProcedure::ReadAntiReplaySequenceNumber));
        assert_eq!(SecurityAssociationManagementProcedure::try_from(0b0010), Err(ExtendedProceduresTagError::UnassignedProcedureIdentification));
        assert_eq!(SecurityMonitoringAndControlProcedure::try_from(0b0110), Err(ExtendedProceduresTagError::UnassignedProcedureIdentification));
        assert_eq!(u8::from(SecurityAssociationManagementProcedure::StartSecurityAssociation), 0b1011);
        assert_eq!(ProcedureType::try_from(2), Err(ExtendedProceduresTagError::InvalidProcedureType));
        assert_eq!(ServiceGroup::try_from(4), Err(ExtendedProceduresTagError::InvalidServiceGroup));
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(ExtendedProceduresTag::new(&[]).err(), Some(ExtendedProceduresTagError::InvalidLength));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; EXTENDED_PROCEDURES_TAG_LENGTH];

        let octets = match ExtendedProceduresTag::new(&buffer) {
            Ok(extended_procedures_tag) => extended_procedures_tag.buffer(),
            Err(extended_procedures_tag_error) => panic!("invalid extended procedures tag: {:?}", extended_procedures_tag_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_extended_procedures_tag() {
        let buffer = [0b0011_0111];

        let octets = match ExtendedProceduresTag::new(&buffer) {
            Ok(extended_procedures_tag) => extended_procedures_tag.into_buffer(),
            Err(extended_procedures_tag_error) => panic!("invalid extended procedures tag: {:?}", extended_procedures_tag_error),
        };

        assert_eq!(octets, &[0b0011_0111]);
    }
}
