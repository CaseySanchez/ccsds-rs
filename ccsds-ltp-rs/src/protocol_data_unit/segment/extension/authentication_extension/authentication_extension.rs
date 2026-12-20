use crate::protocol_data_unit::segment::extension::authentication_extension::AuthenticationExtensionError;
use crate::protocol_data_unit::segment::extension::authentication_extension::CIPHERSUITE_LENGTH;
use crate::protocol_data_unit::segment::extension::authentication_extension::Ciphersuite;

/// RFC 5327 - 2.1 LTP Authentication
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthenticationExtension<'a> {
    pub ciphersuite: Ciphersuite,
    pub key_identifier: Option<&'a [u8]>,
}

impl<'a> AuthenticationExtension<'a> {
    /// RFC 5327 - 2.1 LTP Authentication
    pub fn new(ciphersuite: Ciphersuite, key_identifier: Option<&'a [u8]>) -> Self {
        Self { ciphersuite, key_identifier }
    }

    /// RFC 5327 - 2.1 LTP Authentication
    pub fn decode(value: &'a [u8]) -> Result<Self, AuthenticationExtensionError> {
        let ciphersuite_start = 0;
        let ciphersuite_end = ciphersuite_start + CIPHERSUITE_LENGTH;

        if value.len() < ciphersuite_end {
            return Err(AuthenticationExtensionError::InvalidLength);
        }

        let mut ciphersuite = 0u8;

        ciphersuite |= value[ciphersuite_start];

        let key_identifier_start = ciphersuite_end;
        let key_identifier_end = value.len();

        let key_identifier = if key_identifier_start == key_identifier_end {
            None
        } else {
            Some(&value[key_identifier_start..key_identifier_end])
        };

        Ok(Self {
            ciphersuite: Ciphersuite::from(ciphersuite),
            key_identifier,
        })
    }

    /// RFC 5327 - 2.1 LTP Authentication
    pub fn encoded_length(&self) -> usize {
        match self.key_identifier {
            Some(key_identifier) => CIPHERSUITE_LENGTH + key_identifier.len(),
            None => CIPHERSUITE_LENGTH,
        }
    }

    /// RFC 5327 - 2.1 LTP Authentication
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, AuthenticationExtensionError> {
        let encoded_length = self.encoded_length();

        if buffer.len() < encoded_length {
            return Err(AuthenticationExtensionError::InvalidLength);
        }

        let ciphersuite_start = 0;
        let ciphersuite_end = ciphersuite_start + CIPHERSUITE_LENGTH;

        buffer[ciphersuite_start] = u8::from(self.ciphersuite);

        if let Some(key_identifier) = self.key_identifier {
            let key_identifier_start = ciphersuite_end;
            let key_identifier_end = key_identifier_start + key_identifier.len();

            buffer[key_identifier_start..key_identifier_end].copy_from_slice(key_identifier);
        }

        Ok(encoded_length)
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::segment::extension::authentication_extension::AuthenticationExtensionError;
    use crate::protocol_data_unit::segment::extension::authentication_extension::Ciphersuite;
    use crate::protocol_data_unit::segment::extension::authentication_extension::authentication_extension::AuthenticationExtension;

    #[test]
    fn decodes_the_example() {
        assert_eq!(AuthenticationExtension::decode(&[0x00, 0x24]), Ok(AuthenticationExtension::new(Ciphersuite::HmacSha1_80, Some(&[0x24]))));
    }

    #[test]
    fn decodes_an_absent_key_identifier() {
        assert_eq!(AuthenticationExtension::decode(&[0xFF]), Ok(AuthenticationExtension::new(Ciphersuite::Null, None)));
    }

    #[test]
    fn encodes_a_key_identifier() {
        let mut buffer = [0u8; 4];

        assert_eq!(AuthenticationExtension::new(Ciphersuite::RsaSha256, Some(&[0x01, 0x02])).encode(&mut buffer), Ok(3));
        assert_eq!(&buffer[..3], &[0x01, 0x01, 0x02]);
    }

    #[test]
    fn rejects_an_empty_value() {
        assert_eq!(AuthenticationExtension::decode(&[]), Err(AuthenticationExtensionError::InvalidLength));
    }

    #[test]
    fn rejects_a_short_buffer() {
        assert_eq!(AuthenticationExtension::new(Ciphersuite::Null, Some(&[0x01])).encode(&mut []), Err(AuthenticationExtensionError::InvalidLength));
    }

    #[test]
    fn maps_every_ciphersuite() {
        assert_eq!(Ciphersuite::from(0), Ciphersuite::HmacSha1_80);
        assert_eq!(Ciphersuite::from(1), Ciphersuite::RsaSha256);
        assert_eq!(Ciphersuite::from(2), Ciphersuite::Unassigned(2));
        assert_eq!(Ciphersuite::from(127), Ciphersuite::Unassigned(127));
        assert_eq!(Ciphersuite::from(128), Ciphersuite::Reserved(128));
        assert_eq!(Ciphersuite::from(191), Ciphersuite::Reserved(191));
        assert_eq!(Ciphersuite::from(192), Ciphersuite::PrivateOrExperimentalUse(192));
        assert_eq!(Ciphersuite::from(254), Ciphersuite::PrivateOrExperimentalUse(254));
        assert_eq!(Ciphersuite::from(255), Ciphersuite::Null);

        for value in 0..=u8::MAX {
            assert_eq!(u8::from(Ciphersuite::from(value)), value);
        }
    }
}
