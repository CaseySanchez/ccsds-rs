use crate::protocol_data_unit::segment::extension::EXTENSION_TAG_LENGTH;
use crate::protocol_data_unit::segment::extension::ExtensionError;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// RFC 5326 - 3.1.4 Extensions Field
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extension<'a> {
    pub extension_tag: u8,
    pub value: &'a [u8],
}

impl<'a> Extension<'a> {
    /// RFC 5326 - 3.1.4 Extensions Field
    pub fn new(extension_tag: u8, value: &'a [u8]) -> Self {
        Self { extension_tag, value }
    }

    /// RFC 5326 - 3.1.4 Extensions Field
    pub fn decode(buffer: &'a [u8]) -> Result<(Self, usize), ExtensionError> {
        let extension_tag_start = 0;
        let extension_tag_end = extension_tag_start + EXTENSION_TAG_LENGTH;

        if buffer.len() < extension_tag_end {
            return Err(ExtensionError::InvalidLength);
        }

        let mut extension_tag = 0u8;

        extension_tag |= buffer[extension_tag_start];

        let length_start = extension_tag_end;

        let (length, length_length) = match SelfDelimitingNumericValue::decode(&buffer[length_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(ExtensionError::SelfDelimitingNumericValueError(error)),
        };

        let length_end = length_start + length_length;
        let value_start = length_end;

        let value_end = match usize::try_from(length.value) {
            Ok(value_length) => match value_start.checked_add(value_length) {
                Some(value_end) => value_end,
                None => return Err(ExtensionError::InvalidLength),
            },
            Err(_) => return Err(ExtensionError::InvalidLength),
        };

        if buffer.len() < value_end {
            return Err(ExtensionError::InvalidLength);
        }

        Ok((
            Self {
                extension_tag,
                value: &buffer[value_start..value_end],
            },
            value_end,
        ))
    }

    /// RFC 5326 - 3.1.4 Extensions Field
    pub fn encoded_length(&self) -> usize {
        let value_length = self.value.len() as u64;
        let length = SelfDelimitingNumericValue::new(value_length);

        EXTENSION_TAG_LENGTH + length.encoded_length() + self.value.len()
    }

    /// RFC 5326 - 3.1.4 Extensions Field
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, ExtensionError> {
        let encoded_length = self.encoded_length();

        if buffer.len() < encoded_length {
            return Err(ExtensionError::InvalidLength);
        }

        let extension_tag_start = 0;
        let extension_tag_end = extension_tag_start + EXTENSION_TAG_LENGTH;

        buffer[extension_tag_start] = self.extension_tag;

        let value_length = self.value.len() as u64;
        let length_start = extension_tag_end;

        let length_length = match SelfDelimitingNumericValue::new(value_length).encode(&mut buffer[length_start..]) {
            Ok(length_length) => length_length,
            Err(error) => return Err(ExtensionError::SelfDelimitingNumericValueError(error)),
        };

        let length_end = length_start + length_length;
        let value_start = length_end;
        let value_end = value_start + self.value.len();

        buffer[value_start..value_end].copy_from_slice(self.value);

        Ok(value_end)
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::segment::extension::EXTENSION_TAG_LTP_AUTHENTICATION_EXTENSION;
    use crate::protocol_data_unit::segment::extension::ExtensionError;
    use crate::protocol_data_unit::segment::extension::extension::Extension;
    use crate::protocol_data_unit::self_delimiting_numeric_value::SelfDelimitingNumericValueError;

    #[test]
    fn encodes_and_decodes_an_extension() {
        let mut buffer = [0u8; 8];
        let extension = Extension::new(EXTENSION_TAG_LTP_AUTHENTICATION_EXTENSION, &[0x00, 0x24]);

        assert_eq!(extension.encoded_length(), 4);
        assert_eq!(extension.encode(&mut buffer), Ok(4));
        assert_eq!(&buffer[..4], &[0x00, 0x02, 0x00, 0x24]);
        assert_eq!(Extension::decode(&buffer), Ok((extension, 4)));
    }

    #[test]
    fn rejects_a_truncated_extension() {
        assert_eq!(Extension::decode(&[]), Err(ExtensionError::InvalidLength));
        assert_eq!(Extension::decode(&[0x00]), Err(ExtensionError::SelfDelimitingNumericValueError(SelfDelimitingNumericValueError::InvalidLength)));
        assert_eq!(Extension::decode(&[0x00, 0x02, 0x00]), Err(ExtensionError::InvalidLength));
    }

    #[test]
    fn rejects_a_short_buffer() {
        let mut buffer = [0u8; 3];

        assert_eq!(Extension::new(0xC0, &[1, 2]).encode(&mut buffer), Err(ExtensionError::InvalidLength));
    }
}
