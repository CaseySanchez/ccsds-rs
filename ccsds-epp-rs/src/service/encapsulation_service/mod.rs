pub mod encapsulation_request;
pub mod encapsulation_indication;
pub mod encapsulation_service_provider;

use crate::function::encapsulation_function::EncapsulationFunctionError;
use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_MAXIMUM;
use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_USED;
use crate::protocol_data_unit::encapsulation_packet::packet_header::ENCAPSULATION_PROTOCOL_IDENTIFIER_MAXIMUM;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncapsulationServiceError {
    InvalidEncapsulationProtocolIdentifier,
    InvalidEncapsulationProtocolIdentifierExtension,
    MissingEncapsulationProtocolIdentifierExtension,
    UnexpectedEncapsulationProtocolIdentifierExtension,
    InvalidUserDefinedField,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncapsulationServiceProviderError<SenderError> {
    EncapsulationFunctionError(EncapsulationFunctionError),
    SenderError(SenderError),
}

/// CCSDS 133.1-B-3 - 3.2.3 EPI
pub(crate) fn validate_encapsulation_protocol_identifier(encapsulation_protocol_identifier: u8, encapsulation_protocol_identifier_extension: Option<u8>) -> Result<(), EncapsulationServiceError> {
    if encapsulation_protocol_identifier > ENCAPSULATION_PROTOCOL_IDENTIFIER_MAXIMUM {
        return Err(EncapsulationServiceError::InvalidEncapsulationProtocolIdentifier);
    }

    match (encapsulation_protocol_identifier == ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_USED, encapsulation_protocol_identifier_extension) {
        (true, None) => Err(EncapsulationServiceError::MissingEncapsulationProtocolIdentifierExtension),
        (false, Some(_)) => Err(EncapsulationServiceError::UnexpectedEncapsulationProtocolIdentifierExtension),
        (true, Some(encapsulation_protocol_identifier_extension)) if encapsulation_protocol_identifier_extension > ENCAPSULATION_PROTOCOL_IDENTIFIER_EXTENSION_MAXIMUM => Err(EncapsulationServiceError::InvalidEncapsulationProtocolIdentifierExtension),
        (true, Some(_)) => Ok(()),
        (false, None) => Ok(()),
    }
}

#[cfg(test)]
mod test {
    use crate::service::encapsulation_service::EncapsulationServiceError;
    use crate::service::encapsulation_service::validate_encapsulation_protocol_identifier;

    #[test]
    fn accepts_encapsulation_protocol_identifiers() {
        assert_eq!(validate_encapsulation_protocol_identifier(0b010, None), Ok(()));
        assert_eq!(validate_encapsulation_protocol_identifier(0b111, None), Ok(()));
        assert_eq!(validate_encapsulation_protocol_identifier(0b110, Some(0b1111)), Ok(()));
    }

    #[test]
    fn rejects_invalid_encapsulation_protocol_identifiers() {
        assert_eq!(validate_encapsulation_protocol_identifier(0b1000, None), Err(EncapsulationServiceError::InvalidEncapsulationProtocolIdentifier));
        assert_eq!(validate_encapsulation_protocol_identifier(0b110, None), Err(EncapsulationServiceError::MissingEncapsulationProtocolIdentifierExtension));
        assert_eq!(validate_encapsulation_protocol_identifier(0b010, Some(0b0001)), Err(EncapsulationServiceError::UnexpectedEncapsulationProtocolIdentifierExtension));
        assert_eq!(validate_encapsulation_protocol_identifier(0b110, Some(0b10000)), Err(EncapsulationServiceError::InvalidEncapsulationProtocolIdentifierExtension));
    }
}
