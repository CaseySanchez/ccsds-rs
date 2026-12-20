use crate::function::licklider_transmission_protocol_authentication::AuthenticationCryptography;
use crate::function::licklider_transmission_protocol_authentication::AuthenticationStatus;
use crate::function::licklider_transmission_protocol_authentication::LickliderTransmissionProtocolAuthenticationError;
use crate::function::management_information_base::ManagementInformationBase;
use crate::function::management_information_base::RemoteEngineConfigurationInformation;
use crate::protocol_data_unit::segment::extension::EXTENSION_TAG_LENGTH;
use crate::protocol_data_unit::segment::extension::EXTENSION_TAG_LTP_AUTHENTICATION_EXTENSION;
use crate::protocol_data_unit::segment::extension::authentication_extension::CIPHERSUITE_LENGTH;
use crate::protocol_data_unit::segment::extension::authentication_extension::Ciphersuite;
use crate::protocol_data_unit::segment::extension::authentication_extension::NULL_CIPHERSUITE_HMAC_KEY;
use crate::protocol_data_unit::segment::extension::authentication_extension::authentication_extension::AuthenticationExtension;
use crate::protocol_data_unit::segment::extension::extension::Extension;
use crate::protocol_data_unit::segment::extension::extensions::Extensions;
use crate::protocol_data_unit::segment::segment::Segment;
use crate::protocol_data_unit::segment::segment_header::segment_header::SegmentHeader;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// RFC 5327 - 2.1 LTP Authentication
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LickliderTransmissionProtocolAuthentication;

impl LickliderTransmissionProtocolAuthentication {
    /// RFC 5327 - 2.1 LTP Authentication
    pub fn new() -> Self {
        Self
    }

    /// RFC 5327 - 2.1 LTP Authentication
    pub fn overhead<Mib: ManagementInformationBase, Cryptography: AuthenticationCryptography>(&self, management_information_base: &Mib, cryptography: &Cryptography, remote_engine_identifier: u64) -> usize {
        match management_information_base.remote_engine_configuration_information(remote_engine_identifier) {
            Some(remote_engine_configuration_information) if remote_engine_configuration_information.use_authentication_when_sending => match Self::sending_ciphersuite(&remote_engine_configuration_information, cryptography) {
                Some((_, _, authentication_value_length)) => Self::header_extension_length() + Self::trailer_extension_length(authentication_value_length),
                None => 0,
            },
            _ => 0,
        }
    }

    /// RFC 5327 - 2.1 LTP Authentication
    pub fn authenticate<Mib: ManagementInformationBase, Cryptography: AuthenticationCryptography>(
        &self,
        management_information_base: &Mib,
        cryptography: &mut Cryptography,
        remote_engine_identifier: u64,
        segment: &[u8],
        buffer: &mut [u8],
    ) -> Result<Option<usize>, LickliderTransmissionProtocolAuthenticationError<Cryptography::Error>> {
        let remote_engine_configuration_information = match management_information_base.remote_engine_configuration_information(remote_engine_identifier) {
            Some(remote_engine_configuration_information) if remote_engine_configuration_information.use_authentication_when_sending => remote_engine_configuration_information,
            _ => return Ok(None),
        };

        let (ciphersuite, key, authentication_value_length) = match Self::sending_ciphersuite(&remote_engine_configuration_information, cryptography) {
            Some(sending_ciphersuite) => sending_ciphersuite,
            None => return Err(LickliderTransmissionProtocolAuthenticationError::NoAuthenticationKey),
        };

        let (segment_header, trailer_extension_count, segment_header_length) = match SegmentHeader::decode(segment) {
            Ok(decoded) => decoded,
            Err(error) => return Err(LickliderTransmissionProtocolAuthenticationError::SegmentHeaderError(error)),
        };

        if segment_header.header_extensions.extension_count() != 0 || trailer_extension_count != 0 {
            return Err(LickliderTransmissionProtocolAuthenticationError::ExtensionsPresent);
        }

        let mut authentication_extension = [0u8; CIPHERSUITE_LENGTH];

        if AuthenticationExtension::new(ciphersuite, None).encode(&mut authentication_extension).is_err() {
            return Err(LickliderTransmissionProtocolAuthenticationError::InvalidLength);
        }

        let header_extensions = [Extension::new(EXTENSION_TAG_LTP_AUTHENTICATION_EXTENSION, &authentication_extension)];
        let authenticated_segment_header = SegmentHeader::new(segment_header.segment_type_code, segment_header.session_identifier, Extensions::Decoded(&header_extensions));
        let authentication_value_length_field = SelfDelimitingNumericValue::new(authentication_value_length as u64);

        let segment_header_start = 0;

        let segment_header_end = match authenticated_segment_header.encode(1, &mut buffer[segment_header_start..]) {
            Ok(encoded_length) => segment_header_start + encoded_length,
            Err(error) => return Err(LickliderTransmissionProtocolAuthenticationError::SegmentHeaderError(error)),
        };

        let segment_content_start = segment_header_end;
        let segment_content_end = segment_content_start + (segment.len() - segment_header_length);
        let extension_tag_start = segment_content_end;
        let extension_tag_end = extension_tag_start + EXTENSION_TAG_LENGTH;
        let length_start = extension_tag_end;
        let length_end = length_start + authentication_value_length_field.encoded_length();
        let authentication_value_start = length_end;
        let authentication_value_end = authentication_value_start + authentication_value_length;

        if buffer.len() < authentication_value_end {
            return Err(LickliderTransmissionProtocolAuthenticationError::InvalidLength);
        }

        let source_segment_content_start = segment_header_length;
        let source_segment_content_end = segment.len();

        buffer[segment_content_start..segment_content_end].copy_from_slice(&segment[source_segment_content_start..source_segment_content_end]);
        buffer[extension_tag_start] = EXTENSION_TAG_LTP_AUTHENTICATION_EXTENSION;

        if let Err(error) = authentication_value_length_field.encode(&mut buffer[length_start..length_end]) {
            return Err(LickliderTransmissionProtocolAuthenticationError::SelfDelimitingNumericValueError(error));
        }

        let (input, authentication_value) = buffer[..authentication_value_end].split_at_mut(authentication_value_start);

        if let Err(error) = cryptography.generate(ciphersuite, key, input, authentication_value) {
            return Err(LickliderTransmissionProtocolAuthenticationError::CryptographyError(error));
        }

        Ok(Some(authentication_value_end))
    }

    /// RFC 5327 - 2.1 LTP Authentication
    pub fn verify<Mib: ManagementInformationBase, Cryptography: AuthenticationCryptography>(&self, management_information_base: &Mib, cryptography: &mut Cryptography, remote_engine_identifier: Option<u64>, segment: &Segment<'_>, buffer: &[u8]) -> AuthenticationStatus {
        let remote_engine_configuration_information = remote_engine_identifier.and_then(|remote_engine_identifier| management_information_base.remote_engine_configuration_information(remote_engine_identifier));
        let trailer_extensions_start = buffer.len().saturating_sub(segment.trailer_extensions.encoded_length());
        let mut authentication_extension_present = false;

        for header_extension in segment.segment_header.header_extensions.iter() {
            if header_extension.extension_tag != EXTENSION_TAG_LTP_AUTHENTICATION_EXTENSION {
                continue;
            }

            let ciphersuite = match AuthenticationExtension::decode(header_extension.value) {
                Ok(authentication_extension) => authentication_extension.ciphersuite,
                Err(_) => continue,
            };

            authentication_extension_present = true;

            let mut trailer_extension_end = trailer_extensions_start;

            for trailer_extension in segment.trailer_extensions.iter() {
                let trailer_extension_start = trailer_extension_end;

                trailer_extension_end = trailer_extension_start + trailer_extension.encoded_length();

                if trailer_extension.extension_tag != EXTENSION_TAG_LTP_AUTHENTICATION_EXTENSION {
                    continue;
                }

                let authentication_value_start = trailer_extension_end - trailer_extension.value.len();
                let input = &buffer[..authentication_value_start];

                let verified = match ciphersuite {
                    Ciphersuite::Null => cryptography.verify(ciphersuite, &NULL_CIPHERSUITE_HMAC_KEY, input, trailer_extension.value),
                    _ => remote_engine_configuration_information.as_ref().is_some_and(|remote_engine_configuration_information| {
                        remote_engine_configuration_information
                            .receiving_authentication_keys
                            .iter()
                            .filter(|authentication_key| authentication_key.ciphersuite == ciphersuite)
                            .any(|authentication_key| cryptography.verify(ciphersuite, authentication_key.key, input, trailer_extension.value))
                    }),
                };

                if verified {
                    return AuthenticationStatus::Authenticated;
                }
            }
        }

        if authentication_extension_present {
            AuthenticationStatus::Rejected
        } else {
            AuthenticationStatus::Unauthenticated
        }
    }

    fn sending_ciphersuite<'k, Address, Cryptography: AuthenticationCryptography>(remote_engine_configuration_information: &RemoteEngineConfigurationInformation<'k, Address>, cryptography: &Cryptography) -> Option<(Ciphersuite, &'k [u8], usize)> {
        for ciphersuite in remote_engine_configuration_information.allowable_authentication_ciphersuites.iter().copied() {
            let key = match ciphersuite {
                Ciphersuite::Null => Some(&NULL_CIPHERSUITE_HMAC_KEY[..]),
                _ => remote_engine_configuration_information.sending_authentication_keys.iter().find(|authentication_key| authentication_key.ciphersuite == ciphersuite).map(|authentication_key| authentication_key.key),
            };

            if let Some(key) = key
                && let Some(authentication_value_length) = cryptography.authentication_value_length(ciphersuite, key)
            {
                return Some((ciphersuite, key, authentication_value_length));
            }
        }

        None
    }

    fn header_extension_length() -> usize {
        Extension::new(EXTENSION_TAG_LTP_AUTHENTICATION_EXTENSION, &[0u8; CIPHERSUITE_LENGTH]).encoded_length()
    }

    fn trailer_extension_length(authentication_value_length: usize) -> usize {
        EXTENSION_TAG_LENGTH + SelfDelimitingNumericValue::new(authentication_value_length as u64).encoded_length() + authentication_value_length
    }
}

#[cfg(test)]
mod test {
    use crate::function::licklider_transmission_protocol_authentication::AuthenticationStatus;
    use crate::function::licklider_transmission_protocol_authentication::LickliderTransmissionProtocolAuthenticationError;
    use crate::function::licklider_transmission_protocol_authentication::licklider_transmission_protocol_authentication::LickliderTransmissionProtocolAuthentication;
    use crate::function::test::LOCAL_ENGINE_IDENTIFIER;
    use crate::function::test::REMOTE_ENGINE_IDENTIFIER;
    use crate::function::test::TestCryptography;
    use crate::function::test::TestManagementInformationBase;
    use crate::function::test::UNCONFIGURED_ENGINE_IDENTIFIER;
    use crate::protocol_data_unit::segment::extension::EXTENSION_TAG_LTP_AUTHENTICATION_EXTENSION;
    use crate::protocol_data_unit::segment::extension::authentication_extension::Ciphersuite;
    use crate::protocol_data_unit::segment::extension::authentication_extension::HMAC_SHA1_80_AUTHENTICATION_VALUE_LENGTH;
    use crate::protocol_data_unit::segment::extension::authentication_extension::authentication_extension::AuthenticationExtension;
    use crate::protocol_data_unit::segment::extension::extensions::Extensions;
    use crate::protocol_data_unit::segment::report_acknowledgment_segment::report_acknowledgment_segment::ReportAcknowledgmentSegment;
    use crate::protocol_data_unit::segment::segment::Segment;
    use crate::protocol_data_unit::segment::segment::SegmentContent;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
    use crate::protocol_data_unit::segment::segment_header::segment_header::SegmentHeader;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

    fn report_acknowledgment_segment(buffer: &mut [u8]) -> usize {
        let segment = Segment::new(
            SegmentHeader::new(SegmentTypeCode::ReportAcknowledgmentSegment, SessionIdentifier::new(REMOTE_ENGINE_IDENTIFIER, 1), Extensions::Decoded(&[])),
            SegmentContent::ReportAcknowledgmentSegment(ReportAcknowledgmentSegment::new(7)),
            Extensions::Decoded(&[]),
        );

        segment.encode(buffer).unwrap()
    }

    fn management_information_base(ciphersuites: &'static [Ciphersuite]) -> TestManagementInformationBase {
        let mut management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);

        management_information_base.use_authentication_when_sending = true;
        management_information_base.allowable_authentication_ciphersuites = ciphersuites;

        management_information_base
    }

    #[test]
    fn appends_the_authentication_extensions() {
        let management_information_base = management_information_base(&[Ciphersuite::HmacSha1_80]);
        let procedure = LickliderTransmissionProtocolAuthentication::new();
        let mut segment = [0u8; 16];
        let mut buffer = [0u8; 64];
        let segment_length = report_acknowledgment_segment(&mut segment);
        let authenticated_length = procedure.authenticate(&management_information_base, &mut TestCryptography, REMOTE_ENGINE_IDENTIFIER, &segment[..segment_length], &mut buffer).unwrap().unwrap();

        assert_eq!(authenticated_length, segment_length + procedure.overhead(&management_information_base, &TestCryptography, REMOTE_ENGINE_IDENTIFIER));
        assert_eq!(buffer[3], 0x11);
        assert_eq!(buffer[4..7], [EXTENSION_TAG_LTP_AUTHENTICATION_EXTENSION, 0x01, 0x00]);

        let (decoded, _) = Segment::decode(&buffer[..authenticated_length]).unwrap();
        let header_extension = decoded.segment_header.header_extensions.iter().next().unwrap();
        let trailer_extension = decoded.trailer_extensions.iter().next().unwrap();

        assert_eq!(AuthenticationExtension::decode(header_extension.value), Ok(AuthenticationExtension::new(Ciphersuite::HmacSha1_80, None)));
        assert_eq!(trailer_extension.extension_tag, EXTENSION_TAG_LTP_AUTHENTICATION_EXTENSION);
        assert_eq!(trailer_extension.value.len(), HMAC_SHA1_80_AUTHENTICATION_VALUE_LENGTH);
        assert_eq!(procedure.verify(&management_information_base, &mut TestCryptography, Some(REMOTE_ENGINE_IDENTIFIER), &decoded, &buffer[..authenticated_length]), AuthenticationStatus::Authenticated);
    }

    #[test]
    fn rejects_altered_segments() {
        let management_information_base = management_information_base(&[Ciphersuite::HmacSha1_80]);
        let procedure = LickliderTransmissionProtocolAuthentication::new();
        let mut segment = [0u8; 16];
        let mut buffer = [0u8; 64];
        let segment_length = report_acknowledgment_segment(&mut segment);
        let authenticated_length = procedure.authenticate(&management_information_base, &mut TestCryptography, REMOTE_ENGINE_IDENTIFIER, &segment[..segment_length], &mut buffer).unwrap().unwrap();

        buffer[authenticated_length - 1] ^= 0x01;

        let (decoded, _) = Segment::decode(&buffer[..authenticated_length]).unwrap();

        assert_eq!(procedure.verify(&management_information_base, &mut TestCryptography, Some(REMOTE_ENGINE_IDENTIFIER), &decoded, &buffer[..authenticated_length]), AuthenticationStatus::Rejected);
        assert_eq!(procedure.verify(&management_information_base, &mut TestCryptography, Some(UNCONFIGURED_ENGINE_IDENTIFIER), &decoded, &buffer[..authenticated_length]), AuthenticationStatus::Rejected);
    }

    #[test]
    fn verifies_the_null_ciphersuite_without_a_key() {
        let management_information_base = management_information_base(&[Ciphersuite::Null]);
        let procedure = LickliderTransmissionProtocolAuthentication::new();
        let mut segment = [0u8; 16];
        let mut buffer = [0u8; 64];
        let segment_length = report_acknowledgment_segment(&mut segment);
        let authenticated_length = procedure.authenticate(&management_information_base, &mut TestCryptography, REMOTE_ENGINE_IDENTIFIER, &segment[..segment_length], &mut buffer).unwrap().unwrap();
        let (decoded, _) = Segment::decode(&buffer[..authenticated_length]).unwrap();

        assert_eq!(procedure.verify(&management_information_base, &mut TestCryptography, None, &decoded, &buffer[..authenticated_length]), AuthenticationStatus::Authenticated);
    }

    #[test]
    fn reports_unauthenticated_segments() {
        let management_information_base = TestManagementInformationBase::new(LOCAL_ENGINE_IDENTIFIER);
        let procedure = LickliderTransmissionProtocolAuthentication::new();
        let mut segment = [0u8; 16];
        let mut buffer = [0u8; 64];
        let segment_length = report_acknowledgment_segment(&mut segment);
        let (decoded, _) = Segment::decode(&segment[..segment_length]).unwrap();

        assert_eq!(procedure.authenticate(&management_information_base, &mut TestCryptography, REMOTE_ENGINE_IDENTIFIER, &segment[..segment_length], &mut buffer), Ok(None));
        assert_eq!(procedure.overhead(&management_information_base, &TestCryptography, REMOTE_ENGINE_IDENTIFIER), 0);
        assert_eq!(procedure.verify(&management_information_base, &mut TestCryptography, Some(REMOTE_ENGINE_IDENTIFIER), &decoded, &segment[..segment_length]), AuthenticationStatus::Unauthenticated);
    }

    #[test]
    fn rejects_sending_without_an_authentication_key() {
        let management_information_base = management_information_base(&[Ciphersuite::RsaSha256]);
        let procedure = LickliderTransmissionProtocolAuthentication::new();
        let mut segment = [0u8; 16];
        let mut buffer = [0u8; 64];
        let segment_length = report_acknowledgment_segment(&mut segment);

        assert_eq!(procedure.authenticate(&management_information_base, &mut TestCryptography, REMOTE_ENGINE_IDENTIFIER, &segment[..segment_length], &mut buffer), Err(LickliderTransmissionProtocolAuthenticationError::NoAuthenticationKey));
    }
}
