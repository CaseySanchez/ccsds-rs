pub use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ExtendedProceduresTagError;
pub use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ProcedureType;
pub use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ServiceGroup;

use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::EXTENDED_PROCEDURES_TAG_LENGTH;
use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::PROCEDURE_IDENTIFICATION_MAXIMUM;

/// CCSDS 355.1-B-1 - 5.3.2.2.1.2 Extended Procedures Tag
pub struct ExtendedProceduresTagMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> ExtendedProceduresTagMut<'a> {
    /// CCSDS 355.1-B-1 - 5.3.2.2.1.2 Extended Procedures Tag
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, ExtendedProceduresTagError> {
        if buffer.len() != EXTENDED_PROCEDURES_TAG_LENGTH {
            return Err(ExtendedProceduresTagError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2.1.2 Extended Procedures Tag
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2.1.2 Extended Procedures Tag
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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

    /// CCSDS 355.1-B-1 - 5.3.2.2.2.1 Procedure Type Flag
    pub fn set_procedure_type(&mut self, procedure_type: ProcedureType) {
        let procedure_type = u8::from(procedure_type);

        self.buffer[0] = (self.buffer[0] & 0b0111_1111) | (procedure_type << 7);
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2.2.2 User Flag
    pub fn set_user_flag(&mut self, user_flag: bool) {
        let user_flag = u8::from(user_flag);

        self.buffer[0] = (self.buffer[0] & 0b1011_1111) | (user_flag << 6);
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2.2.3 Service Group Field
    pub fn set_service_group(&mut self, service_group: ServiceGroup) {
        let service_group = u8::from(service_group);

        self.buffer[0] = (self.buffer[0] & 0b1100_1111) | (service_group << 4);
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2.2.4 Procedure Identification Field
    pub fn set_procedure_identification(&mut self, procedure_identification: u8) -> Result<(), ExtendedProceduresTagError> {
        if procedure_identification > PROCEDURE_IDENTIFICATION_MAXIMUM {
            return Err(ExtendedProceduresTagError::InvalidProcedureIdentification);
        }

        self.buffer[0] = (self.buffer[0] & 0b1111_0000) | procedure_identification;

        Ok(())
    }

    /// CCSDS 355.1-B-1 - 5.3.2.2.1.2 Extended Procedures Tag
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::EXTENDED_PROCEDURES_TAG_LENGTH;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ExtendedProceduresTagError;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ProcedureType;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::ServiceGroup;
    use crate::protocol_data_unit::extended_procedures_protocol_data_unit::extended_procedures_protocol_data_unit_header::extended_procedures_tag::extended_procedures_tag_mut::ExtendedProceduresTagMut;

    #[test]
    fn writes_each_field() {
        let mut buffer = [0u8; 1];

        match ExtendedProceduresTagMut::new(&mut buffer) {
            Ok(mut extended_procedures_tag) => {
                extended_procedures_tag.set_procedure_type(ProcedureType::Reply);
                extended_procedures_tag.set_user_flag(true);
                extended_procedures_tag.set_service_group(ServiceGroup::SecurityAssociationManagementRecipientToInitiator);
                assert_eq!(extended_procedures_tag.set_procedure_identification(0b1011), Ok(()));
                assert_eq!(extended_procedures_tag.set_procedure_identification(0b1_0000), Err(ExtendedProceduresTagError::InvalidProcedureIdentification));
                assert_eq!(extended_procedures_tag.procedure_type(), ProcedureType::Reply);
                assert!(extended_procedures_tag.user_flag());
                assert_eq!(extended_procedures_tag.service_group(), ServiceGroup::SecurityAssociationManagementRecipientToInitiator);
                assert_eq!(extended_procedures_tag.procedure_identification(), 0b1011);
            },
            Err(extended_procedures_tag_error) => panic!("invalid extended procedures tag: {:?}", extended_procedures_tag_error),
        }

        assert_eq!(buffer, [0b1110_1011]);
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(ExtendedProceduresTagMut::new(&mut [0u8; 2]).err(), Some(ExtendedProceduresTagError::InvalidLength));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; EXTENDED_PROCEDURES_TAG_LENGTH];

        let mut extended_procedures_tag = match ExtendedProceduresTagMut::new(&mut buffer) {
            Ok(extended_procedures_tag) => extended_procedures_tag,
            Err(extended_procedures_tag_error) => panic!("invalid extended procedures tag: {:?}", extended_procedures_tag_error),
        };

        assert_eq!(extended_procedures_tag.buffer(), &[0u8; EXTENDED_PROCEDURES_TAG_LENGTH]);

        extended_procedures_tag.buffer_mut().fill(0xFF);

        assert_eq!(extended_procedures_tag.buffer(), &[0xFF; EXTENDED_PROCEDURES_TAG_LENGTH]);
        assert_eq!(buffer, [0xFF; EXTENDED_PROCEDURES_TAG_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_extended_procedures_tag_mut() {
        let mut buffer = [0u8; EXTENDED_PROCEDURES_TAG_LENGTH];

        let octets = match ExtendedProceduresTagMut::new(&mut buffer) {
            Ok(extended_procedures_tag) => extended_procedures_tag.into_buffer_mut(),
            Err(extended_procedures_tag_error) => panic!("invalid extended procedures tag: {:?}", extended_procedures_tag_error),
        };

        octets.copy_from_slice(&[0b1110_1011]);

        assert_eq!(buffer, [0b1110_1011]);
    }
}
