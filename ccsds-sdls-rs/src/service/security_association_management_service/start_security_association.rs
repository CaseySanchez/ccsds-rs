use crate::service::DataFieldReader;
use crate::service::DataFieldWriter;
use crate::service::ExtendedProceduresDataFieldError;
use crate::service::security_association_management_service::SECURITY_ASSOCIATION_CONTEXT_LENGTH;
use crate::service::security_association_management_service::SecurityAssociationContext;
use crate::service::security_association_management_service::SpaceDataLinkSecurityParameters;
use crate::service::security_association_management_service::decode_security_parameter_index;
use crate::service::security_association_management_service::encode_security_parameter_index;

/// CCSDS 355.1-B-1 - 5.5.1.2.2 Start SA PDU
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StartSecurityAssociation<'a, Parameters: SpaceDataLinkSecurityParameters> {
    pub security_parameter_index: u16,
    pub security_association_contexts: &'a [SecurityAssociationContext<Parameters>],
}

impl<'a, Parameters: SpaceDataLinkSecurityParameters> StartSecurityAssociation<'a, Parameters> {
    /// CCSDS 355.1-B-1 - 5.5.1.2.2.2 Start SA PDU
    pub fn decode(data_field: &[u8], security_association_contexts: &'a mut [SecurityAssociationContext<Parameters>]) -> Result<Self, ExtendedProceduresDataFieldError> {
        let mut data_field_reader = DataFieldReader::new(data_field);

        let security_parameter_index = match decode_security_parameter_index(&mut data_field_reader) {
            Ok(security_parameter_index) => security_parameter_index,
            Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
        };

        let remaining_length = data_field_reader.remaining_length();

        if remaining_length == 0 || !remaining_length.is_multiple_of(SECURITY_ASSOCIATION_CONTEXT_LENGTH) {
            return Err(ExtendedProceduresDataFieldError::InvalidLength);
        }

        let number_of_security_association_contexts = remaining_length / SECURITY_ASSOCIATION_CONTEXT_LENGTH;

        let security_association_contexts = match security_association_contexts.get_mut(..number_of_security_association_contexts) {
            Some(security_association_contexts) => security_association_contexts,
            None => return Err(ExtendedProceduresDataFieldError::InsufficientBufferLength),
        };

        for security_association_context in security_association_contexts.iter_mut() {
            let encoded_security_association_context = match data_field_reader.take_unsigned(SECURITY_ASSOCIATION_CONTEXT_LENGTH) {
                Ok(encoded_security_association_context) => encoded_security_association_context,
                Err(extended_procedures_data_field_error) => return Err(extended_procedures_data_field_error),
            };

            let encoded_security_association_context = match u32::try_from(encoded_security_association_context) {
                Ok(encoded_security_association_context) => encoded_security_association_context,
                Err(_) => unreachable!(),
            };

            *security_association_context = match Parameters::decode_security_association_context(encoded_security_association_context) {
                Some(decoded_security_association_context) => decoded_security_association_context,
                None => return Err(ExtendedProceduresDataFieldError::InvalidSecurityAssociationContext),
            };
        }

        Ok(Self { security_parameter_index, security_association_contexts })
    }

    /// CCSDS 355.1-B-1 - 5.5.1.2.2.2 Start SA PDU
    pub fn encode(&self, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        if self.security_association_contexts.is_empty() {
            return Err(ExtendedProceduresDataFieldError::InvalidLength);
        }

        let mut data_field_writer = DataFieldWriter::new(data_field);

        if let Err(extended_procedures_data_field_error) = encode_security_parameter_index(self.security_parameter_index, &mut data_field_writer) {
            return Err(extended_procedures_data_field_error);
        }

        for security_association_context in self.security_association_contexts.iter() {
            let encoded_security_association_context = Parameters::encode_security_association_context(security_association_context);

            if let Err(extended_procedures_data_field_error) = data_field_writer.put(&encoded_security_association_context.to_be_bytes()) {
                return Err(extended_procedures_data_field_error);
            }
        }

        Ok(data_field_writer.position())
    }
}

#[cfg(test)]
mod test {
    use crate::service::ExtendedProceduresDataFieldError;
    use crate::service::security_association_management_service::SecurityAssociationContext;
    use crate::service::security_association_management_service::start_security_association::StartSecurityAssociation;
    use crate::service::security_association_management_service::test::TestParameters;

    #[test]
    fn encodes_and_decodes_start_security_association() {
        let mut data_field = [0u8; 10];
        let mut security_association_contexts = [SecurityAssociationContext::GlobalVirtualChannelIdentifier(0); 2];
        let security_association_contexts_to_start = [SecurityAssociationContext::<TestParameters>::GlobalVirtualChannelIdentifier(7), SecurityAssociationContext::GlobalMultiplexerAccessPointIdentifier((7, 3))];
        let start_security_association = StartSecurityAssociation { security_parameter_index: 1, security_association_contexts: &security_association_contexts_to_start };

        assert_eq!(start_security_association.encode(&mut data_field), Ok(10));
        assert_eq!(data_field, [0, 1, 0, 0, 0, 7, 0x80, 0, 7, 3]);
        assert_eq!(StartSecurityAssociation::<TestParameters>::decode(&data_field, &mut security_association_contexts), Ok(start_security_association));
    }

    #[test]
    fn rejects_invalid_data_fields() {
        let mut security_association_contexts = [SecurityAssociationContext::<TestParameters>::GlobalVirtualChannelIdentifier(0); 1];

        assert_eq!(StartSecurityAssociation::<TestParameters>::decode(&[0, 1], &mut security_association_contexts).err(), Some(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(StartSecurityAssociation::<TestParameters>::decode(&[0, 1, 0, 0, 7], &mut security_association_contexts).err(), Some(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(StartSecurityAssociation::<TestParameters>::decode(&[0, 1, 0, 0, 0, 7, 0, 0, 0, 8], &mut security_association_contexts).err(), Some(ExtendedProceduresDataFieldError::InsufficientBufferLength));
        assert_eq!(StartSecurityAssociation::<TestParameters> { security_parameter_index: 1, security_association_contexts: &[] }.encode(&mut [0u8; 6]), Err(ExtendedProceduresDataFieldError::InvalidLength));
    }
}
