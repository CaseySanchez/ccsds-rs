use crate::service::DataFieldReader;
use crate::service::DataFieldWriter;
use crate::service::ExtendedProceduresDataFieldError;
use crate::service::security_association_management_service::decode_security_parameter_index;
use crate::service::security_association_management_service::encode_security_parameter_index;

/// CCSDS 355.1-B-1 - 5.5.1.3.2 Stop SA PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StopSecurityAssociation {
    pub security_parameter_index: u16,
}

impl StopSecurityAssociation {
    /// CCSDS 355.1-B-1 - 5.5.1.3.2 Stop SA PDU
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

    /// CCSDS 355.1-B-1 - 5.5.1.3.2 Stop SA PDU
    pub fn encode(&self, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        let mut data_field_writer = DataFieldWriter::new(data_field);

        if let Err(extended_procedures_data_field_error) = encode_security_parameter_index(self.security_parameter_index, &mut data_field_writer) {
            return Err(extended_procedures_data_field_error);
        }

        Ok(data_field_writer.position())
    }
}

#[cfg(test)]
mod test {
    use crate::service::ExtendedProceduresDataFieldError;
    use crate::service::security_association_management_service::stop_security_association::StopSecurityAssociation;

    #[test]
    fn encodes_and_decodes_stop_security_association() {
        let mut data_field = [0u8; 2];

        assert_eq!(StopSecurityAssociation { security_parameter_index: 0x0102 }.encode(&mut data_field), Ok(2));
        assert_eq!(data_field, [0x01, 0x02]);
        assert_eq!(StopSecurityAssociation::decode(&data_field), Ok(StopSecurityAssociation { security_parameter_index: 0x0102 }));
        assert_eq!(StopSecurityAssociation::decode(&[0x01]), Err(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(StopSecurityAssociation::decode(&[0x01, 0x02, 0x03]), Err(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(StopSecurityAssociation { security_parameter_index: 1 }.encode(&mut [0u8; 1]), Err(ExtendedProceduresDataFieldError::InsufficientBufferLength));
    }
}
