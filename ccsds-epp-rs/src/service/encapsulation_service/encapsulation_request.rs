pub use crate::service::encapsulation_service::EncapsulationServiceError;

use crate::protocol_data_unit::encapsulation_packet::packet_header::USER_DEFINED_FIELD_MAXIMUM;
use crate::service::encapsulation_service::validate_encapsulation_protocol_identifier;
use crate::service_data_unit::data_unit::data_unit::DataUnit;

/// CCSDS 133.1-B-3 - 3.3.2 ENCAPSULATION.request
pub struct EncapsulationRequest<DataUnitBuffer, SpaceDataLinkProtocolChannel> {
    pub data_unit: DataUnitBuffer,
    pub space_data_link_protocol_channel: SpaceDataLinkProtocolChannel,
    pub encapsulation_protocol_identifier: u8,
    pub encapsulation_protocol_identifier_extension: Option<u8>,
    pub user_defined_field: Option<u8>,
}

impl<DataUnitBuffer: AsRef<[u8]>, SpaceDataLinkProtocolChannel> EncapsulationRequest<DataUnitBuffer, SpaceDataLinkProtocolChannel> {
    /// CCSDS 133.1-B-3 - 3.3.2.2 Semantics
    pub fn new(data_unit: DataUnitBuffer, space_data_link_protocol_channel: SpaceDataLinkProtocolChannel, encapsulation_protocol_identifier: u8, encapsulation_protocol_identifier_extension: Option<u8>, user_defined_field: Option<u8>) -> Result<Self, EncapsulationServiceError> {
        if let Err(data_unit_error) = DataUnit::new(data_unit.as_ref()) {
            return Err(EncapsulationServiceError::DataUnitError(data_unit_error));
        }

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

    #[test]
    fn accepts_valid_parameters() {
        let buffer = [0xDE, 0xAD];

        assert!(EncapsulationRequest::new(&buffer, 0u16, 0b010, None, None).is_ok());
        assert!(EncapsulationRequest::new(&buffer, 0u16, 0b110, Some(0b0011), Some(0b1111)).is_ok());
    }

    #[test]
    fn rejects_invalid_parameters() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(EncapsulationRequest::new(&buffer, 0u16, 0b1000, None, None).err(), Some(EncapsulationServiceError::InvalidEncapsulationProtocolIdentifier));
        assert_eq!(EncapsulationRequest::new(&buffer, 0u16, 0b010, None, Some(0b10000)).err(), Some(EncapsulationServiceError::InvalidUserDefinedField));
    }
}
