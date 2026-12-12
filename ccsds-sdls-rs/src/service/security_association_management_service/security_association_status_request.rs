use crate::service::DataFieldReader;
use crate::service::DataFieldWriter;
use crate::service::ExtendedProceduresDataFieldError;
use crate::service::security_association_management_service::STATE_TRANSITION_DIRECTIVE_LENGTH;
use crate::service::security_association_management_service::decode_security_parameter_index;
use crate::service::security_association_management_service::encode_security_parameter_index;

/// CCSDS 355.1-B-1 - 5.5.1.10.2 SA Status Request PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecurityAssociationStatusRequest {
    pub security_parameter_index: u16,
}

impl SecurityAssociationStatusRequest {
    /// CCSDS 355.1-B-1 - 5.5.1.10.2 SA Status Request PDU
    pub fn decode(data_field: &[u8]) -> Result<Self, ExtendedProceduresDataFieldError> {
        let mut data_field_reader = DataFieldReader::new(data_field);

        let security_parameter_index = match decode_security_parameter_index(&mut data_field_reader) {
            Ok(security_parameter_index) => security_parameter_index,
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        if let Err(extended_procedures_data_field_error) = data_field_reader.finish() {
            return Err(extended_procedures_data_field_error);
        }

        Ok(Self { security_parameter_index })
    }

    /// CCSDS 355.1-B-1 - 5.5.1.10.2 SA Status Request PDU
    pub fn encode(&self, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        let mut data_field_writer = DataFieldWriter::new(data_field);

        if let Err(extended_procedures_data_field_error) = encode_security_parameter_index(self.security_parameter_index, &mut data_field_writer) {
            return Err(extended_procedures_data_field_error);
        }

        Ok(data_field_writer.position())
    }
}

/// CCSDS 355.1-B-1 - 5.5.1.10.3 SA Status Request Reply PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecurityAssociationStatusRequestReply {
    pub security_parameter_index: u16,
    pub state_transition_directive: u8,
}

impl SecurityAssociationStatusRequestReply {
    /// CCSDS 355.1-B-1 - 5.5.1.10.3.2 SA Status Request Reply PDU
    pub fn decode(data_field: &[u8]) -> Result<Self, ExtendedProceduresDataFieldError> {
        let mut data_field_reader = DataFieldReader::new(data_field);

        let security_parameter_index = match decode_security_parameter_index(&mut data_field_reader) {
            Ok(security_parameter_index) => security_parameter_index,
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        let state_transition_directive = match data_field_reader.take(STATE_TRANSITION_DIRECTIVE_LENGTH) {
            Ok(field) => field[0],
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        if let Err(extended_procedures_data_field_error) = data_field_reader.finish() {
            return Err(extended_procedures_data_field_error);
        }

        Ok(Self { security_parameter_index, state_transition_directive })
    }

    /// CCSDS 355.1-B-1 - 5.5.1.10.3.2 SA Status Request Reply PDU
    pub fn encode(&self, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        let mut data_field_writer = DataFieldWriter::new(data_field);

        if let Err(extended_procedures_data_field_error) = encode_security_parameter_index(self.security_parameter_index, &mut data_field_writer) {
            return Err(extended_procedures_data_field_error);
        }

        if let Err(extended_procedures_data_field_error) = data_field_writer.put(&[self.state_transition_directive]) {
            return Err(extended_procedures_data_field_error);
        }

        Ok(data_field_writer.position())
    }
}

#[cfg(test)]
mod test {
    use crate::service::ExtendedProceduresDataFieldError;
    use crate::service::security_association_management_service::security_association_status_request::SecurityAssociationStatusRequest;
    use crate::service::security_association_management_service::security_association_status_request::SecurityAssociationStatusRequestReply;

    #[test]
    fn encodes_and_decodes_security_association_status_request() {
        let mut data_field = [0u8; 2];

        assert_eq!(SecurityAssociationStatusRequest { security_parameter_index: 0x0102 }.encode(&mut data_field), Ok(2));
        assert_eq!(data_field, [0x01, 0x02]);
        assert_eq!(SecurityAssociationStatusRequest::decode(&data_field), Ok(SecurityAssociationStatusRequest { security_parameter_index: 0x0102 }));
        assert_eq!(SecurityAssociationStatusRequest::decode(&[0x01]), Err(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(SecurityAssociationStatusRequest::decode(&[0x01, 0x02, 0x03]), Err(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(SecurityAssociationStatusRequest { security_parameter_index: 1 }.encode(&mut [0u8; 1]), Err(ExtendedProceduresDataFieldError::InsufficientBufferLength));
    }

    #[test]
    fn encodes_and_decodes_security_association_status_request_reply() {
        let mut data_field = [0u8; 3];
        let reply = SecurityAssociationStatusRequestReply { security_parameter_index: 5, state_transition_directive: 0b1011 };

        assert_eq!(reply.encode(&mut data_field), Ok(3));
        assert_eq!(data_field, [0, 5, 0b1011]);
        assert_eq!(SecurityAssociationStatusRequestReply::decode(&data_field), Ok(reply));
        assert_eq!(SecurityAssociationStatusRequestReply::decode(&[0, 5]), Err(ExtendedProceduresDataFieldError::InvalidLength));
    }
}
