pub use crate::service::octet_string_service::DataLossIndicator;
pub use crate::service::octet_string_service::OctetStringServiceError;
pub use crate::service::octet_string_service::SecondaryHeaderIndicator;
pub use crate::service_data_unit::octet_string::octet_string::OctetString;

use crate::service::octet_string_service::validate_application_process_identifier;

/// CCSDS 133.0-B-2 - 3.4.3.3 OCTET_STRING.indication
pub struct OctetStringIndication<'a> {
    pub octet_string: OctetString<'a>,
    pub application_process_identifier: u16,
    pub secondary_header_indicator: SecondaryHeaderIndicator,
    pub data_loss_indicator: Option<DataLossIndicator>,
}

impl<'a> OctetStringIndication<'a> {
    /// CCSDS 133.0-B-2 - 3.4.3.3.2 Semantics
    pub fn new(octet_string: OctetString<'a>, application_process_identifier: u16, secondary_header_indicator: SecondaryHeaderIndicator, data_loss_indicator: Option<DataLossIndicator>) -> Result<Self, OctetStringServiceError> {
        if let Err(octet_string_service_error) = validate_application_process_identifier(application_process_identifier) {
            return Err(octet_string_service_error);
        }

        Ok(Self {
            octet_string,
            application_process_identifier,
            secondary_header_indicator,
            data_loss_indicator,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::service::octet_string_service::DataLossIndicator;
    use crate::service::octet_string_service::OctetStringServiceError;
    use crate::service::octet_string_service::SecondaryHeaderIndicator;
    use crate::service::octet_string_service::octet_string_indication::OctetStringIndication;
    use crate::service_data_unit::octet_string::octet_string::OctetString;

    fn octet_string(buffer: &[u8]) -> OctetString<'_> {
        match OctetString::new(buffer) {
            Ok(octet_string) => octet_string,
            Err(octet_string_error) => panic!("invalid octet string: {:?}", octet_string_error),
        }
    }

    #[test]
    fn accepts_valid_parameters() {
        let buffer = [0xDE, 0xAD];

        match OctetStringIndication::new(octet_string(&buffer), 0x123, SecondaryHeaderIndicator::Present, Some(DataLossIndicator::DataLost)) {
            Ok(octet_string_indication) => {
                assert_eq!(octet_string_indication.application_process_identifier, 0x123);
                assert_eq!(octet_string_indication.secondary_header_indicator, SecondaryHeaderIndicator::Present);
                assert_eq!(octet_string_indication.data_loss_indicator, Some(DataLossIndicator::DataLost));
            },
            Err(octet_string_service_error) => panic!("invalid octet string indication: {:?}", octet_string_service_error),
        }
    }

    #[test]
    fn rejects_invalid_application_process_identifier() {
        let buffer = [0xDE, 0xAD];

        assert_eq!(OctetStringIndication::new(octet_string(&buffer), 0x800, SecondaryHeaderIndicator::Absent, None).err(), Some(OctetStringServiceError::InvalidApplicationProcessIdentifier));
    }
}
