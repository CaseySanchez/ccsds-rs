pub use crate::service::encapsulation_service::EncapsulationServiceError;
pub use crate::service_data_unit::data_unit::data_unit::DataUnit;

use crate::service::encapsulation_service::validate_encapsulation_protocol_identifier;

/// CCSDS 133.1-B-3 - 3.3.3 ENCAPSULATION.indication
pub struct EncapsulationIndication<'a, SpaceDataLinkProtocolChannel> {
    pub data_unit: DataUnit<'a>,
    pub space_data_link_protocol_channel: SpaceDataLinkProtocolChannel,
    pub encapsulation_protocol_identifier: u8,
    pub encapsulation_protocol_identifier_extension: Option<u8>,
}

impl<'a, SpaceDataLinkProtocolChannel> EncapsulationIndication<'a, SpaceDataLinkProtocolChannel> {
    /// CCSDS 133.1-B-3 - 3.3.3.2 Semantics
    pub fn new(data_unit: DataUnit<'a>, space_data_link_protocol_channel: SpaceDataLinkProtocolChannel, encapsulation_protocol_identifier: u8, encapsulation_protocol_identifier_extension: Option<u8>) -> Result<Self, EncapsulationServiceError> {
        if let Err(encapsulation_service_error) = validate_encapsulation_protocol_identifier(encapsulation_protocol_identifier, encapsulation_protocol_identifier_extension) {
            return Err(encapsulation_service_error);
        }

        Ok(Self {
            data_unit,
            space_data_link_protocol_channel,
            encapsulation_protocol_identifier,
            encapsulation_protocol_identifier_extension,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::service::encapsulation_service::EncapsulationServiceError;
    use crate::service::encapsulation_service::encapsulation_indication::EncapsulationIndication;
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

        assert!(EncapsulationIndication::new(data_unit(&buffer), 0u16, 0b110, Some(0b0011)).is_ok());
    }

    #[test]
    fn rejects_invalid_parameters() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(EncapsulationIndication::new(data_unit(&buffer), 0u16, 0b110, None).err(), Some(EncapsulationServiceError::MissingEncapsulationProtocolIdentifierExtension));
    }
}
