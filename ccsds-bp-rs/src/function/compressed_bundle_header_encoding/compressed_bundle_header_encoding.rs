use crate::function::compressed_bundle_header_encoding::CompressedBundleHeaderEncodingError;
use crate::function::compressed_bundle_header_encoding::DICTIONARY_MAXIMUM_LENGTH;
use crate::function::compressed_bundle_header_encoding::SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH;
use crate::protocol_data_unit::endpoint_identifier::NODE_NUMBER_NULL_ENDPOINT;
use crate::protocol_data_unit::endpoint_identifier::SCHEME_NAME_IPN;
use crate::protocol_data_unit::endpoint_identifier::SERVICE_NUMBER_NULL_ENDPOINT;
use crate::protocol_data_unit::endpoint_identifier::dictionary::Dictionary;
use crate::protocol_data_unit::endpoint_identifier::dictionary_mut::DictionaryMut;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_reference::EndpointIdentifierReference;
use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
use crate::protocol_data_unit::primary_bundle_block::primary_bundle_block::PrimaryBundleBlock;

/// RFC 6260 - 3 Specification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CompressedBundleHeaderEncoding;

impl CompressedBundleHeaderEncoding {
    /// RFC 6260 - 3 Specification
    pub fn new() -> Self {
        Self
    }

    /// RFC 6260 - 3.1 Transmission
    pub fn compress<'a>(&self, primary_bundle_block: &PrimaryBundleBlock<'a>) -> Result<PrimaryBundleBlock<'a>, CompressedBundleHeaderEncodingError> {
        let endpoint_identifiers = [
            primary_bundle_block.destination_endpoint_identifier(),
            primary_bundle_block.source_endpoint_identifier(),
            primary_bundle_block.report_to_endpoint_identifier(),
            primary_bundle_block.custodian_endpoint_identifier(),
        ];
        let mut numbers = [(NODE_NUMBER_NULL_ENDPOINT, SERVICE_NUMBER_NULL_ENDPOINT); 4];

        for (number, endpoint_identifier) in numbers.iter_mut().zip(endpoint_identifiers) {
            let endpoint_identifier = match endpoint_identifier {
                Ok(endpoint_identifier) => endpoint_identifier,
                Err(error) => return Err(CompressedBundleHeaderEncodingError::PrimaryBundleBlockError(error)),
            };

            if endpoint_identifier.is_null() {
                continue;
            }

            match InterplanetaryNetworkEndpointIdentifier::from_endpoint_identifier(&endpoint_identifier) {
                Ok(interplanetary_network_endpoint_identifier) => *number = (interplanetary_network_endpoint_identifier.node_number, interplanetary_network_endpoint_identifier.service_number),
                Err(_) => return Err(CompressedBundleHeaderEncodingError::EndpointIdentifierNotConformant),
            }
        }

        let mut dictionary_buffer = [0u8; DICTIONARY_MAXIMUM_LENGTH];
        let mut scheme_specific_part_buffers = [[0u8; SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH]; 4];

        let expected_references = match build_dictionary(&numbers, &mut scheme_specific_part_buffers, &mut dictionary_buffer) {
            Ok((expected_references, dictionary_length)) => {
                if primary_bundle_block.dictionary.buffer() != &dictionary_buffer[..dictionary_length] {
                    return Err(CompressedBundleHeaderEncodingError::DictionaryNotConformant);
                }

                expected_references
            },
            Err(error) => return Err(error),
        };

        let references = [primary_bundle_block.destination, primary_bundle_block.source, primary_bundle_block.report_to, primary_bundle_block.custodian];

        if references != expected_references {
            return Err(CompressedBundleHeaderEncodingError::DictionaryNotConformant);
        }

        let mut compressed = *primary_bundle_block;

        compressed.destination = EndpointIdentifierReference::new(numbers[0].0, numbers[0].1);
        compressed.source = EndpointIdentifierReference::new(numbers[1].0, numbers[1].1);
        compressed.report_to = EndpointIdentifierReference::new(numbers[2].0, numbers[2].1);
        compressed.custodian = EndpointIdentifierReference::new(numbers[3].0, numbers[3].1);
        compressed.dictionary = Dictionary::new(&[]);

        Ok(compressed)
    }

    /// RFC 6260 - 3.2 Reception
    pub fn decompress<'a>(&self, primary_bundle_block: &PrimaryBundleBlock<'_>, dictionary_buffer: &'a mut [u8]) -> Result<PrimaryBundleBlock<'a>, CompressedBundleHeaderEncodingError> {
        if !primary_bundle_block.dictionary.buffer().is_empty() {
            return Err(CompressedBundleHeaderEncodingError::DictionaryPresent);
        }

        let numbers = [
            (primary_bundle_block.destination.scheme_offset, primary_bundle_block.destination.scheme_specific_part_offset),
            (primary_bundle_block.source.scheme_offset, primary_bundle_block.source.scheme_specific_part_offset),
            (primary_bundle_block.report_to.scheme_offset, primary_bundle_block.report_to.scheme_specific_part_offset),
            (primary_bundle_block.custodian.scheme_offset, primary_bundle_block.custodian.scheme_specific_part_offset),
        ];
        let mut scheme_specific_part_buffers = [[0u8; SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH]; 4];

        let (references, dictionary_length) = match build_dictionary(&numbers, &mut scheme_specific_part_buffers, dictionary_buffer) {
            Ok(built) => built,
            Err(error) => return Err(error),
        };

        let dictionary_buffer: &'a [u8] = dictionary_buffer;

        Ok(PrimaryBundleBlock {
            version: primary_bundle_block.version,
            bundle_processing_control_flags: primary_bundle_block.bundle_processing_control_flags,
            destination: references[0],
            source: references[1],
            report_to: references[2],
            custodian: references[3],
            creation_timestamp: primary_bundle_block.creation_timestamp,
            lifetime: primary_bundle_block.lifetime,
            dictionary: Dictionary::new(&dictionary_buffer[..dictionary_length]),
            fragment_offset: primary_bundle_block.fragment_offset,
            total_application_data_unit_length: primary_bundle_block.total_application_data_unit_length,
        })
    }
}

fn build_dictionary(
    numbers: &[(u64, u64); 4],
    scheme_specific_part_buffers: &mut [[u8; SCHEME_SPECIFIC_PART_MAXIMUM_LENGTH]; 4],
    dictionary_buffer: &mut [u8],
) -> Result<([EndpointIdentifierReference; 4], usize), CompressedBundleHeaderEncodingError> {
    let mut dictionary = DictionaryMut::new(dictionary_buffer);
    let mut references = [EndpointIdentifierReference::new(0, 0); 4];

    for ((reference, (node_number, service_number)), scheme_specific_part_buffer) in references.iter_mut().zip(numbers).zip(scheme_specific_part_buffers.iter_mut()) {
        let endpoint_identifier = if *node_number == NODE_NUMBER_NULL_ENDPOINT {
            EndpointIdentifier::null()
        } else {
            let interplanetary_network_endpoint_identifier = match InterplanetaryNetworkEndpointIdentifier::new(*node_number, *service_number) {
                Ok(interplanetary_network_endpoint_identifier) => interplanetary_network_endpoint_identifier,
                Err(error) => return Err(CompressedBundleHeaderEncodingError::EndpointIdentifierError(error)),
            };

            let scheme_specific_part_length = match interplanetary_network_endpoint_identifier.encode_scheme_specific_part(scheme_specific_part_buffer) {
                Ok(scheme_specific_part_length) => scheme_specific_part_length,
                Err(error) => return Err(CompressedBundleHeaderEncodingError::EndpointIdentifierError(error)),
            };

            EndpointIdentifier {
                scheme_name: SCHEME_NAME_IPN,
                scheme_specific_part: &scheme_specific_part_buffer[..scheme_specific_part_length],
            }
        };

        *reference = match dictionary.insert(&endpoint_identifier) {
            Ok(reference) => reference,
            Err(error) => return Err(CompressedBundleHeaderEncodingError::EndpointIdentifierError(error)),
        };
    }

    Ok((references, dictionary.buffer().len()))
}

#[cfg(test)]
mod test {
    use crate::function::compressed_bundle_header_encoding::CompressedBundleHeaderEncodingError;
    use crate::function::compressed_bundle_header_encoding::DICTIONARY_MAXIMUM_LENGTH;
    use crate::function::compressed_bundle_header_encoding::compressed_bundle_header_encoding::CompressedBundleHeaderEncoding;
    use crate::protocol_data_unit::bundle_processing_control_flags::bundle_processing_control_flags::BundleProcessingControlFlags;
    use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
    use crate::protocol_data_unit::endpoint_identifier::dictionary::Dictionary;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier_reference::EndpointIdentifierReference;
    use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;
    use crate::protocol_data_unit::primary_bundle_block::primary_bundle_block::PrimaryBundleBlock;

    fn primary_bundle_block(references: [(u64, u64); 4], dictionary: &[u8]) -> PrimaryBundleBlock<'_> {
        PrimaryBundleBlock::new(
            BundleProcessingControlFlags::new(0),
            EndpointIdentifierReference::new(references[0].0, references[0].1),
            EndpointIdentifierReference::new(references[1].0, references[1].1),
            EndpointIdentifierReference::new(references[2].0, references[2].1),
            EndpointIdentifierReference::new(references[3].0, references[3].1),
            CreationTimestamp::new(1000, 1),
            3600,
            Dictionary::new(dictionary),
            None,
            None,
        )
    }

    #[test]
    fn compresses_and_decompresses_a_conformant_primary_bundle_block() {
        let dictionary = b"ipn\x009.37\x002.1\x00dtn\x00none\x00";
        let uncompressed = primary_bundle_block([(0, 4), (0, 9), (0, 9), (13, 17)], dictionary);
        let compressed = CompressedBundleHeaderEncoding::new().compress(&uncompressed).unwrap();

        assert_eq!(compressed.destination, EndpointIdentifierReference::new(9, 37));
        assert_eq!(compressed.source, EndpointIdentifierReference::new(2, 1));
        assert_eq!(compressed.report_to, EndpointIdentifierReference::new(2, 1));
        assert_eq!(compressed.custodian, EndpointIdentifierReference::new(0, 0));
        assert!(compressed.dictionary.buffer().is_empty());

        let mut dictionary_buffer = [0u8; DICTIONARY_MAXIMUM_LENGTH];

        assert_eq!(CompressedBundleHeaderEncoding::new().decompress(&compressed, &mut dictionary_buffer), Ok(uncompressed));
    }

    #[test]
    fn rejects_endpoint_identifiers_outside_the_ipn_scheme() {
        let uncompressed = primary_bundle_block([(0, 4), (0, 4), (0, 4), (0, 4)], b"dtn\x00//node/app\x00");

        assert_eq!(CompressedBundleHeaderEncoding::new().compress(&uncompressed), Err(CompressedBundleHeaderEncodingError::EndpointIdentifierNotConformant));
    }

    #[test]
    fn rejects_a_dictionary_out_of_order_or_with_additions() {
        let reordered = primary_bundle_block([(0, 8), (0, 4), (0, 4), (0, 4)], b"ipn\x002.1\x009.37\x00");
        let redundant = primary_bundle_block([(0, 4), (0, 4), (0, 4), (0, 4)], b"ipn\x002.1\x002.1\x00");
        let padded = primary_bundle_block([(0, 4), (0, 4), (0, 4), (0, 4)], b"ipn\x0002.1\x00");

        for uncompressed in [reordered, redundant, padded] {
            assert_eq!(CompressedBundleHeaderEncoding::new().compress(&uncompressed), Err(CompressedBundleHeaderEncodingError::DictionaryNotConformant));
        }
    }

    #[test]
    fn decompresses_node_number_zero_as_the_null_endpoint() {
        let compressed = primary_bundle_block([(9, 37), (0, 5), (0, 0), (0, 0)], &[]);
        let mut dictionary_buffer = [0u8; DICTIONARY_MAXIMUM_LENGTH];
        let decompressed = CompressedBundleHeaderEncoding::new().decompress(&compressed, &mut dictionary_buffer).unwrap();

        assert_eq!(decompressed.dictionary.buffer(), b"ipn\x009.37\x00dtn\x00none\x00");
        assert!(decompressed.source_endpoint_identifier().unwrap().is_null());
    }

    #[test]
    fn rejects_decompression_of_a_primary_bundle_block_with_a_dictionary() {
        let uncompressed = primary_bundle_block([(0, 4), (0, 4), (0, 4), (0, 4)], b"ipn\x002.1\x00");
        let mut dictionary_buffer = [0u8; DICTIONARY_MAXIMUM_LENGTH];

        assert_eq!(CompressedBundleHeaderEncoding::new().decompress(&uncompressed, &mut dictionary_buffer), Err(CompressedBundleHeaderEncodingError::DictionaryPresent));
    }

    #[test]
    fn rejects_a_short_dictionary_buffer() {
        let compressed = primary_bundle_block([(9, 37), (2, 1), (2, 1), (2, 1)], &[]);
        let mut dictionary_buffer = [0u8; 8];

        assert_eq!(
            CompressedBundleHeaderEncoding::new().decompress(&compressed, &mut dictionary_buffer),
            Err(CompressedBundleHeaderEncodingError::EndpointIdentifierError(EndpointIdentifierError::InvalidLength))
        );
    }
}
