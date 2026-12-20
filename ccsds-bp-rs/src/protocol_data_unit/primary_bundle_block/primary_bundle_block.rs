use crate::protocol_data_unit::bundle_processing_control_flags::bundle_processing_control_flags::BundleProcessingControlFlags;
use crate::protocol_data_unit::endpoint_identifier::dictionary::Dictionary;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_reference::EndpointIdentifierReference;
use crate::protocol_data_unit::primary_bundle_block::PrimaryBundleBlockError;
use crate::protocol_data_unit::primary_bundle_block::VERSION;
use crate::protocol_data_unit::primary_bundle_block::VERSION_LENGTH;
use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// RFC 5050 - 4.5.1 Primary Bundle Block
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrimaryBundleBlock<'a> {
    pub version: u8,
    pub bundle_processing_control_flags: BundleProcessingControlFlags,
    pub destination: EndpointIdentifierReference,
    pub source: EndpointIdentifierReference,
    pub report_to: EndpointIdentifierReference,
    pub custodian: EndpointIdentifierReference,
    pub creation_timestamp: CreationTimestamp,
    pub lifetime: u64,
    pub dictionary: Dictionary<'a>,
    pub fragment_offset: Option<u64>,
    pub total_application_data_unit_length: Option<u64>,
}

impl<'a> PrimaryBundleBlock<'a> {
    /// RFC 5050 - 4.5.1 Primary Bundle Block
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        bundle_processing_control_flags: BundleProcessingControlFlags,
        destination: EndpointIdentifierReference,
        source: EndpointIdentifierReference,
        report_to: EndpointIdentifierReference,
        custodian: EndpointIdentifierReference,
        creation_timestamp: CreationTimestamp,
        lifetime: u64,
        dictionary: Dictionary<'a>,
        fragment_offset: Option<u64>,
        total_application_data_unit_length: Option<u64>,
    ) -> Self {
        Self {
            version: VERSION,
            bundle_processing_control_flags,
            destination,
            source,
            report_to,
            custodian,
            creation_timestamp,
            lifetime,
            dictionary,
            fragment_offset,
            total_application_data_unit_length,
        }
    }

    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn decode(buffer: &'a [u8]) -> Result<(Self, usize), PrimaryBundleBlockError> {
        if buffer.len() < VERSION_LENGTH {
            return Err(PrimaryBundleBlockError::InvalidLength);
        }

        let version = buffer[0];

        let bundle_processing_control_flags_start = VERSION_LENGTH;

        let (bundle_processing_control_flags, bundle_processing_control_flags_end) = match decode_value(buffer, bundle_processing_control_flags_start) {
            Ok(decoded) => decoded,
            Err(error) => return Err(error),
        };

        let block_length_start = bundle_processing_control_flags_end;

        let (block_length, block_length_end) = match decode_value(buffer, block_length_start) {
            Ok(decoded) => decoded,
            Err(error) => return Err(error),
        };

        let block_end = match usize::try_from(block_length) {
            Ok(block_length) => match block_length_end.checked_add(block_length) {
                Some(block_end) => block_end,
                None => return Err(PrimaryBundleBlockError::InvalidLength),
            },
            Err(_) => return Err(PrimaryBundleBlockError::InvalidLength),
        };

        if buffer.len() < block_end {
            return Err(PrimaryBundleBlockError::InvalidLength);
        }

        let block = &buffer[..block_end];
        let mut endpoint_identifier_references = [EndpointIdentifierReference::new(0, 0); 4];
        let mut endpoint_identifier_references_end = block_length_end;

        for endpoint_identifier_reference in endpoint_identifier_references.iter_mut() {
            let endpoint_identifier_reference_start = endpoint_identifier_references_end;

            match EndpointIdentifierReference::decode(&block[endpoint_identifier_reference_start..]) {
                Ok((decoded, endpoint_identifier_reference_length)) => {
                    *endpoint_identifier_reference = decoded;
                    endpoint_identifier_references_end = endpoint_identifier_reference_start + endpoint_identifier_reference_length;
                },
                Err(error) => return Err(PrimaryBundleBlockError::EndpointIdentifierError(error)),
            }
        }

        let creation_timestamp_start = endpoint_identifier_references_end;

        let (creation_timestamp, creation_timestamp_length) = match CreationTimestamp::decode(&block[creation_timestamp_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(PrimaryBundleBlockError::SelfDelimitingNumericValueError(error)),
        };

        let creation_timestamp_end = creation_timestamp_start + creation_timestamp_length;

        let lifetime_start = creation_timestamp_end;

        let (lifetime, lifetime_end) = match decode_value(block, lifetime_start) {
            Ok(decoded) => decoded,
            Err(error) => return Err(error),
        };

        let dictionary_length_start = lifetime_end;

        let (dictionary_length, dictionary_length_end) = match decode_value(block, dictionary_length_start) {
            Ok(decoded) => decoded,
            Err(error) => return Err(error),
        };

        let dictionary_start = dictionary_length_end;

        let dictionary_end = match usize::try_from(dictionary_length) {
            Ok(dictionary_length) => match dictionary_start.checked_add(dictionary_length) {
                Some(dictionary_end) if dictionary_end <= block_end => dictionary_end,
                _ => return Err(PrimaryBundleBlockError::InvalidBlockLength),
            },
            Err(_) => return Err(PrimaryBundleBlockError::InvalidBlockLength),
        };

        let bundle_processing_control_flags = BundleProcessingControlFlags::new(bundle_processing_control_flags);
        let mut fragment_offset = None;
        let mut total_application_data_unit_length = None;
        let mut fields_end = dictionary_end;

        if bundle_processing_control_flags.bundle_is_a_fragment() {
            let fragment_offset_start = dictionary_end;

            let (decoded_fragment_offset, fragment_offset_end) = match decode_value(block, fragment_offset_start) {
                Ok(decoded) => decoded,
                Err(error) => return Err(error),
            };

            let total_application_data_unit_length_start = fragment_offset_end;

            let (decoded_total_application_data_unit_length, total_application_data_unit_length_end) = match decode_value(block, total_application_data_unit_length_start) {
                Ok(decoded) => decoded,
                Err(error) => return Err(error),
            };

            fragment_offset = Some(decoded_fragment_offset);
            total_application_data_unit_length = Some(decoded_total_application_data_unit_length);
            fields_end = total_application_data_unit_length_end;
        }

        if fields_end != block_end {
            return Err(PrimaryBundleBlockError::InvalidBlockLength);
        }

        Ok((
            Self {
                version,
                bundle_processing_control_flags,
                destination: endpoint_identifier_references[0],
                source: endpoint_identifier_references[1],
                report_to: endpoint_identifier_references[2],
                custodian: endpoint_identifier_references[3],
                creation_timestamp,
                lifetime,
                dictionary: Dictionary::new(&block[dictionary_start..dictionary_end]),
                fragment_offset,
                total_application_data_unit_length,
            },
            block_end,
        ))
    }

    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn destination_endpoint_identifier(&self) -> Result<EndpointIdentifier<'a>, PrimaryBundleBlockError> {
        match self.dictionary.endpoint_identifier(&self.destination) {
            Ok(endpoint_identifier) => Ok(endpoint_identifier),
            Err(error) => Err(PrimaryBundleBlockError::EndpointIdentifierError(error)),
        }
    }

    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn source_endpoint_identifier(&self) -> Result<EndpointIdentifier<'a>, PrimaryBundleBlockError> {
        match self.dictionary.endpoint_identifier(&self.source) {
            Ok(endpoint_identifier) => Ok(endpoint_identifier),
            Err(error) => Err(PrimaryBundleBlockError::EndpointIdentifierError(error)),
        }
    }

    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn report_to_endpoint_identifier(&self) -> Result<EndpointIdentifier<'a>, PrimaryBundleBlockError> {
        match self.dictionary.endpoint_identifier(&self.report_to) {
            Ok(endpoint_identifier) => Ok(endpoint_identifier),
            Err(error) => Err(PrimaryBundleBlockError::EndpointIdentifierError(error)),
        }
    }

    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn custodian_endpoint_identifier(&self) -> Result<EndpointIdentifier<'a>, PrimaryBundleBlockError> {
        match self.dictionary.endpoint_identifier(&self.custodian) {
            Ok(endpoint_identifier) => Ok(endpoint_identifier),
            Err(error) => Err(PrimaryBundleBlockError::EndpointIdentifierError(error)),
        }
    }

    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn validate(&self) -> Result<(), PrimaryBundleBlockError> {
        if self.version != VERSION {
            return Err(PrimaryBundleBlockError::InvalidVersion);
        }

        if let Err(error) = self.bundle_processing_control_flags.validate() {
            return Err(PrimaryBundleBlockError::BundleProcessingControlFlagsError(error));
        }

        if self.bundle_processing_control_flags.bundle_is_a_fragment() != self.fragment_offset.is_some()
            || self.bundle_processing_control_flags.bundle_is_a_fragment() != self.total_application_data_unit_length.is_some()
        {
            return Err(PrimaryBundleBlockError::InconsistentFragmentFields);
        }

        if let Err(error) = self.destination_endpoint_identifier() {
            return Err(error);
        }

        if let Err(error) = self.report_to_endpoint_identifier() {
            return Err(error);
        }

        if let Err(error) = self.custodian_endpoint_identifier() {
            return Err(error);
        }

        let source_endpoint_identifier = match self.source_endpoint_identifier() {
            Ok(source_endpoint_identifier) => source_endpoint_identifier,
            Err(error) => return Err(error),
        };

        if source_endpoint_identifier.is_null() {
            if self.bundle_processing_control_flags.custody_transfer_is_requested() {
                return Err(PrimaryBundleBlockError::NullSourceRequestsCustodyTransfer);
            }

            if !self.bundle_processing_control_flags.bundle_must_not_be_fragmented() {
                return Err(PrimaryBundleBlockError::NullSourcePermitsFragmentation);
            }

            if self.bundle_processing_control_flags.requests_status_reports() {
                return Err(PrimaryBundleBlockError::NullSourceRequestsStatusReports);
            }
        }

        Ok(())
    }

    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn block_length(&self) -> usize {
        let mut block_length = self.destination.encoded_length()
            + self.source.encoded_length()
            + self.report_to.encoded_length()
            + self.custodian.encoded_length()
            + self.creation_timestamp.encoded_length()
            + SelfDelimitingNumericValue::new(self.lifetime).encoded_length()
            + SelfDelimitingNumericValue::new(self.dictionary.buffer().len() as u64).encoded_length()
            + self.dictionary.buffer().len();

        if let Some(fragment_offset) = self.fragment_offset {
            block_length += SelfDelimitingNumericValue::new(fragment_offset).encoded_length();
        }

        if let Some(total_application_data_unit_length) = self.total_application_data_unit_length {
            block_length += SelfDelimitingNumericValue::new(total_application_data_unit_length).encoded_length();
        }

        block_length
    }

    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn encoded_length(&self) -> usize {
        let block_length = self.block_length();

        VERSION_LENGTH + SelfDelimitingNumericValue::new(self.bundle_processing_control_flags.value).encoded_length() + SelfDelimitingNumericValue::new(block_length as u64).encoded_length() + block_length
    }

    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, PrimaryBundleBlockError> {
        if self.bundle_processing_control_flags.bundle_is_a_fragment() != self.fragment_offset.is_some()
            || self.bundle_processing_control_flags.bundle_is_a_fragment() != self.total_application_data_unit_length.is_some()
        {
            return Err(PrimaryBundleBlockError::InconsistentFragmentFields);
        }

        if buffer.len() < self.encoded_length() {
            return Err(PrimaryBundleBlockError::InvalidLength);
        }

        buffer[0] = self.version;

        let mut position = VERSION_LENGTH;
        let header_fields = [self.bundle_processing_control_flags.value, self.block_length() as u64];

        for header_field in header_fields {
            position = match encode_value(header_field, buffer, position) {
                Ok(field_end) => field_end,
                Err(error) => return Err(error),
            };
        }

        for endpoint_identifier_reference in [self.destination, self.source, self.report_to, self.custodian] {
            let endpoint_identifier_reference_start = position;

            position = match endpoint_identifier_reference.encode(&mut buffer[endpoint_identifier_reference_start..]) {
                Ok(endpoint_identifier_reference_length) => endpoint_identifier_reference_start + endpoint_identifier_reference_length,
                Err(error) => return Err(PrimaryBundleBlockError::EndpointIdentifierError(error)),
            };
        }

        let creation_timestamp_start = position;

        position = match self.creation_timestamp.encode(&mut buffer[creation_timestamp_start..]) {
            Ok(creation_timestamp_length) => creation_timestamp_start + creation_timestamp_length,
            Err(error) => return Err(PrimaryBundleBlockError::SelfDelimitingNumericValueError(error)),
        };

        for field in [self.lifetime, self.dictionary.buffer().len() as u64] {
            position = match encode_value(field, buffer, position) {
                Ok(field_end) => field_end,
                Err(error) => return Err(error),
            };
        }

        let dictionary_start = position;
        let dictionary_end = dictionary_start + self.dictionary.buffer().len();

        buffer[dictionary_start..dictionary_end].copy_from_slice(self.dictionary.buffer());
        position = dictionary_end;

        for field in [self.fragment_offset, self.total_application_data_unit_length].into_iter().flatten() {
            position = match encode_value(field, buffer, position) {
                Ok(field_end) => field_end,
                Err(error) => return Err(error),
            };
        }

        Ok(position)
    }
}

fn decode_value(buffer: &[u8], value_start: usize) -> Result<(u64, usize), PrimaryBundleBlockError> {
    match SelfDelimitingNumericValue::decode(&buffer[value_start..]) {
        Ok((value, value_length)) => Ok((value.value, value_start + value_length)),
        Err(error) => Err(PrimaryBundleBlockError::SelfDelimitingNumericValueError(error)),
    }
}

fn encode_value(value: u64, buffer: &mut [u8], value_start: usize) -> Result<usize, PrimaryBundleBlockError> {
    match SelfDelimitingNumericValue::new(value).encode(&mut buffer[value_start..]) {
        Ok(value_length) => Ok(value_start + value_length),
        Err(error) => Err(PrimaryBundleBlockError::SelfDelimitingNumericValueError(error)),
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::bundle_processing_control_flags::BundleProcessingControlFlagsError;
    use crate::protocol_data_unit::bundle_processing_control_flags::bundle_processing_control_flags::BundleProcessingControlFlags;
    use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
    use crate::protocol_data_unit::endpoint_identifier::dictionary::Dictionary;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_reference::EndpointIdentifierReference;
    use crate::protocol_data_unit::primary_bundle_block::PrimaryBundleBlockError;
    use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;
    use crate::protocol_data_unit::primary_bundle_block::primary_bundle_block::PrimaryBundleBlock;

    const DICTIONARY: &[u8] = b"ipn\x009.37\x002.1\x00dtn\x00none\x00";

    fn primary_bundle_block(flags: u64, fragment_offset: Option<u64>, total_application_data_unit_length: Option<u64>) -> PrimaryBundleBlock<'static> {
        PrimaryBundleBlock::new(
            BundleProcessingControlFlags::new(flags),
            EndpointIdentifierReference::new(0, 4),
            EndpointIdentifierReference::new(0, 9),
            EndpointIdentifierReference::new(0, 9),
            EndpointIdentifierReference::new(13, 17),
            CreationTimestamp::new(1000, 1),
            3600,
            Dictionary::new(DICTIONARY),
            fragment_offset,
            total_application_data_unit_length,
        )
    }

    #[test]
    fn encodes_and_decodes_a_primary_bundle_block() {
        let primary_bundle_block = primary_bundle_block(0, None, None);
        let mut buffer = [0u8; 64];
        let encoded_length = primary_bundle_block.encoded_length();

        assert_eq!(primary_bundle_block.block_length(), 8 + 3 + 2 + 1 + DICTIONARY.len());
        assert_eq!(primary_bundle_block.encode(&mut buffer), Ok(encoded_length));
        assert_eq!(&buffer[..3], &[0x06, 0x00, primary_bundle_block.block_length() as u8]);
        assert_eq!(PrimaryBundleBlock::decode(&buffer[..encoded_length]), Ok((primary_bundle_block, encoded_length)));
        assert_eq!(primary_bundle_block.validate(), Ok(()));
        assert_eq!(primary_bundle_block.destination_endpoint_identifier(), Ok(EndpointIdentifier::new(b"ipn", b"9.37").unwrap()));
        assert_eq!(primary_bundle_block.source_endpoint_identifier(), Ok(EndpointIdentifier::new(b"ipn", b"2.1").unwrap()));
        assert_eq!(primary_bundle_block.report_to_endpoint_identifier(), Ok(EndpointIdentifier::new(b"ipn", b"2.1").unwrap()));
        assert_eq!(primary_bundle_block.custodian_endpoint_identifier(), Ok(EndpointIdentifier::null()));
    }

    #[test]
    fn encodes_and_decodes_the_fragment_fields() {
        let primary_bundle_block = primary_bundle_block(1, Some(100), Some(300));
        let mut buffer = [0u8; 64];
        let encoded_length = primary_bundle_block.encoded_length();

        assert_eq!(primary_bundle_block.encode(&mut buffer), Ok(encoded_length));
        assert_eq!(PrimaryBundleBlock::decode(&buffer[..encoded_length]), Ok((primary_bundle_block, encoded_length)));
        assert_eq!(primary_bundle_block.validate(), Ok(()));
    }

    #[test]
    fn rejects_inconsistent_fragment_fields() {
        let mut buffer = [0u8; 64];

        assert_eq!(primary_bundle_block(1, None, None).encode(&mut buffer), Err(PrimaryBundleBlockError::InconsistentFragmentFields));
        assert_eq!(primary_bundle_block(0, Some(1), Some(2)).validate(), Err(PrimaryBundleBlockError::InconsistentFragmentFields));
    }

    #[test]
    fn rejects_a_mismatched_block_length() {
        let primary_bundle_block = primary_bundle_block(0, None, None);
        let mut buffer = [0u8; 64];
        let encoded_length = primary_bundle_block.encode(&mut buffer).unwrap();

        buffer[2] += 1;
        assert_eq!(PrimaryBundleBlock::decode(&buffer[..encoded_length + 1]), Err(PrimaryBundleBlockError::InvalidBlockLength));
        assert_eq!(PrimaryBundleBlock::decode(&buffer[..encoded_length]), Err(PrimaryBundleBlockError::InvalidLength));
        assert_eq!(PrimaryBundleBlock::decode(&[]), Err(PrimaryBundleBlockError::InvalidLength));
    }

    #[test]
    fn rejects_another_version() {
        let mut primary_bundle_block = primary_bundle_block(0, None, None);

        primary_bundle_block.version = 0x07;
        assert_eq!(primary_bundle_block.validate(), Err(PrimaryBundleBlockError::InvalidVersion));
    }

    #[test]
    fn rejects_an_offset_outside_the_dictionary() {
        let mut primary_bundle_block = primary_bundle_block(0, None, None);

        primary_bundle_block.custodian = EndpointIdentifierReference::new(13, 200);
        assert_eq!(primary_bundle_block.validate(), Err(PrimaryBundleBlockError::EndpointIdentifierError(EndpointIdentifierError::InvalidOffset)));
    }

    #[test]
    fn rejects_an_administrative_record_requesting_custody() {
        assert_eq!(
            primary_bundle_block((1 << 1) | (1 << 3), None, None).validate(),
            Err(PrimaryBundleBlockError::BundleProcessingControlFlagsError(BundleProcessingControlFlagsError::AdministrativeRecordRequestsCustodyTransfer))
        );
    }

    #[test]
    fn constrains_bundles_from_the_null_endpoint() {
        let mut primary_bundle_block = primary_bundle_block(1 << 2, None, None);

        primary_bundle_block.source = EndpointIdentifierReference::new(13, 17);
        assert_eq!(primary_bundle_block.validate(), Ok(()));

        primary_bundle_block.bundle_processing_control_flags = BundleProcessingControlFlags::new((1 << 2) | (1 << 3));
        assert_eq!(primary_bundle_block.validate(), Err(PrimaryBundleBlockError::NullSourceRequestsCustodyTransfer));

        primary_bundle_block.bundle_processing_control_flags = BundleProcessingControlFlags::new(0);
        assert_eq!(primary_bundle_block.validate(), Err(PrimaryBundleBlockError::NullSourcePermitsFragmentation));

        primary_bundle_block.bundle_processing_control_flags = BundleProcessingControlFlags::new((1 << 2) | (1 << 14));
        assert_eq!(primary_bundle_block.validate(), Err(PrimaryBundleBlockError::NullSourceRequestsStatusReports));
    }
}
