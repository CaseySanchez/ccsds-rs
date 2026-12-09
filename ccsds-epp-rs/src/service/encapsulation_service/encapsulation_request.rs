pub use crate::service::encapsulation_service::EncapsulationServiceError;
pub use crate::service_data_unit::data_unit::data_unit::DataUnit;

use crate::protocol_data_unit::encapsulation_packet::packet_header::USER_DEFINED_FIELD_MAXIMUM;
use crate::service::encapsulation_service::validate_encapsulation_protocol_identifier;

/// CCSDS 133.1-B-3 - 3.3.2 ENCAPSULATION.request
pub struct EncapsulationRequest<'a, SpaceDataLinkProtocolChannel> {
    pub data_unit: DataUnit<'a>,
    pub space_data_link_protocol_channel: SpaceDataLinkProtocolChannel,
    pub encapsulation_protocol_identifier: u8,
    pub encapsulation_protocol_identifier_extension: Option<u8>,
    pub user_defined_field: Option<u8>,
}

impl<'a, SpaceDataLinkProtocolChannel> EncapsulationRequest<'a, SpaceDataLinkProtocolChannel> {
    /// CCSDS 133.1-B-3 - 3.3.2.2 Semantics
    pub fn new(data_unit: DataUnit<'a>, space_data_link_protocol_channel: SpaceDataLinkProtocolChannel, encapsulation_protocol_identifier: u8, encapsulation_protocol_identifier_extension: Option<u8>, user_defined_field: Option<u8>) -> Result<Self, EncapsulationServiceError> {
        if let Err(encapsulation_service_error) = validate_encapsulation_protocol_identifier(encapsulation_protocol_identifier, encapsulation_protocol_identifier_extension) {
            return Err(encapsulation_service_error);
        }

        if let Some(user_defined_field) = user_defined_field
            && user_defined_field > USER_DEFINED_FIELD_MAXIMUM
        {
            return Err(EncapsulationServiceError::InvalidUserDefinedField);
        }

        Ok(Self {
            data_unit,
            space_data_link_protocol_channel,
            encapsulation_protocol_identifier,
            encapsulation_protocol_identifier_extension,
            user_defined_field,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::service::encapsulation_service::EncapsulationServiceError;
    use crate::service::encapsulation_service::encapsulation_request::EncapsulationRequest;
    use crate::service_data_unit::data_unit::data_unit::DataUnit;

    fn data_unit(buffer: &[u8]) -> DataUnit<'_> {
        match DataUnit::new(buffer) {
            Ok(data_unit) => data_unit,
            Err(data_unit_error) => panic!("invalid data unit: {:?}", data_unit_error),
        }
    }

    #[test]
    fn accepts_valid_parameters() {
        let buffer = [0xDE, 0xAD];

        assert!(EncapsulationRequest::new(data_unit(&buffer), 0u16, 0b010, None, None).is_ok());
        assert!(EncapsulationRequest::new(data_unit(&buffer), 0u16, 0b110, Some(0b0011), Some(0b1111)).is_ok());
    }

    #[test]
    fn rejects_invalid_parameters() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(EncapsulationRequest::new(data_unit(&buffer), 0u16, 0b1000, None, None).err(), Some(EncapsulationServiceError::InvalidEncapsulationProtocolIdentifier));
        assert_eq!(EncapsulationRequest::new(data_unit(&buffer), 0u16, 0b010, None, Some(0b10000)).err(), Some(EncapsulationServiceError::InvalidUserDefinedField));
    }
}
