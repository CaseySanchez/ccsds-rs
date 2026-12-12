use crate::protocol_data_unit::segment::extension::ExtensionError;
use crate::protocol_data_unit::segment::extension::extension::Extension;

/// RFC 5326 - 3.1.4 Extensions Field
#[derive(Debug, Clone, Copy)]
pub enum Extensions<'a> {
    Encoded { extension_count: u8, buffer: &'a [u8] },
    Decoded(&'a [Extension<'a>]),
}

impl<'a> Extensions<'a> {
    /// RFC 5326 - 3.1.4 Extensions Field
    pub fn decode(extension_count: u8, buffer: &'a [u8]) -> Result<(Self, usize), ExtensionError> {
        let mut extensions_end = 0;

        for _ in 0..extension_count {
            let extension_start = extensions_end;

            match Extension::decode(&buffer[extension_start..]) {
                Ok((_, extension_length)) => extensions_end = extension_start + extension_length,
                Err(error) => return Err(error),
            }
        }

        Ok((
            Extensions::Encoded {
                extension_count,
                buffer: &buffer[..extensions_end],
            },
            extensions_end,
        ))
    }

    /// RFC 5326 - 3.1.4 Extensions Field
    pub fn extension_count(&self) -> usize {
        match self {
            Extensions::Encoded { extension_count, .. } => *extension_count as usize,
            Extensions::Decoded(extensions) => extensions.len(),
        }
    }

    /// RFC 5326 - 3.1.4 Extensions Field
    pub fn iter(&self) -> ExtensionIterator<'a> {
        ExtensionIterator {
            extensions: *self,
            index: 0,
            position: 0,
        }
    }

    /// RFC 5326 - 3.1.4 Extensions Field
    pub fn encoded_length(&self) -> usize {
        self.iter().map(|extension| extension.encoded_length()).sum()
    }

    /// RFC 5326 - 3.1.4 Extensions Field
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, ExtensionError> {
        let mut extensions_end = 0;

        for extension in self.iter() {
            let extension_start = extensions_end;

            match extension.encode(&mut buffer[extension_start..]) {
                Ok(extension_length) => extensions_end = extension_start + extension_length,
                Err(error) => return Err(error),
            }
        }

        Ok(extensions_end)
    }
}

impl PartialEq for Extensions<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.extension_count() == other.extension_count() && self.iter().eq(other.iter())
    }
}

impl Eq for Extensions<'_> {}

/// RFC 5326 - 3.1.4 Extensions Field
#[derive(Debug, Clone)]
pub struct ExtensionIterator<'a> {
    extensions: Extensions<'a>,
    index: usize,
    position: usize,
}

impl<'a> Iterator for ExtensionIterator<'a> {
    type Item = Extension<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.extensions {
            Extensions::Encoded { extension_count, buffer } => {
                if self.index >= extension_count as usize {
                    return None;
                }

                match Extension::decode(&buffer[self.position..]) {
                    Ok((extension, extension_length)) => {
                        self.index += 1;
                        self.position += extension_length;

                        Some(extension)
                    },
                    Err(_) => None,
                }
            },
            Extensions::Decoded(extensions) => {
                let extension = extensions.get(self.index).copied();

                self.index += 1;

                extension
            },
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::segment::extension::ExtensionError;
    use crate::protocol_data_unit::segment::extension::extension::Extension;
    use crate::protocol_data_unit::segment::extension::extensions::Extensions;

    #[test]
    fn encodes_and_decodes_extensions() {
        let decoded = [Extension::new(0x00, &[0x00, 0x24]), Extension::new(0xC0, &[])];
        let extensions = Extensions::Decoded(&decoded);
        let mut buffer = [0u8; 16];

        assert_eq!(extensions.encoded_length(), 6);
        assert_eq!(extensions.encode(&mut buffer), Ok(6));
        assert_eq!(&buffer[..6], &[0x00, 0x02, 0x00, 0x24, 0xC0, 0x00]);

        let (decoded_extensions, decoded_length) = Extensions::decode(2, &buffer).unwrap();

        assert_eq!(decoded_length, 6);
        assert_eq!(decoded_extensions, extensions);
        assert_eq!(decoded_extensions.extension_count(), 2);
    }

    #[test]
    fn decodes_no_extensions() {
        assert_eq!(Extensions::decode(0, &[0xFF]), Ok((Extensions::Decoded(&[]), 0)));
    }

    #[test]
    fn rejects_missing_extensions() {
        assert_eq!(Extensions::decode(2, &[0x00, 0x00]), Err(ExtensionError::InvalidLength));
    }
}
