use core::convert::Infallible;

use ccsds_epp_rs::service::encapsulation_service::EncapsulationServiceError;
use ccsds_epp_rs::service_data_unit::data_unit::DataUnitError;
use ccsds_ltp_rs::service::licklider_transmission_protocol_service::LickliderTransmissionProtocolServiceError;
use ccsds_ltp_rs::service::service_data_aggregation_service::ServiceDataAggregationServiceError;

use crate::function::compressed_bundle_header_encoding::compressed_bundle_header_encoding::CompressedBundleHeaderEncoding;
use crate::protocol_data_unit::primary_bundle_block::primary_bundle_block::PrimaryBundleBlock;

pub mod encapsulation_service_convergence_layer_adapter;
pub mod licklider_transmission_protocol_convergence_layer_adapter;

/// RFC 6260 - 3 Compressed Bundle Header Encoding (CBHE)
pub const DECOMPRESSED_DICTIONARY_MAXIMUM_LENGTH: usize = 192;

/// RFC 5050 - 7.2 Summary of Convergence Layer Services
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConvergenceLayerIndication<'a> {
    pub bundle: &'a [u8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvergenceLayerAdapterError<LowerLayerError = Infallible, UpperLayerError = Infallible> {
    BufferTooSmall,
    LickliderTransmissionProtocolServiceError(LickliderTransmissionProtocolServiceError),
    ServiceDataAggregationServiceError(ServiceDataAggregationServiceError),
    EncapsulationServiceError(EncapsulationServiceError),
    DataUnitError(DataUnitError),
    LowerLayerError(LowerLayerError),
    UpperLayerError(UpperLayerError),
}

/// CCSDS 734.2-B-1 - B2.2 Compressed Bundle Header Encoding
pub(crate) fn compress(bundle: &[u8], buffer: &mut [u8]) -> Option<usize> {
    let (primary_bundle_block, primary_bundle_block_length) = match PrimaryBundleBlock::decode(bundle) {
        Ok(decoded) => decoded,
        Err(_) => return None,
    };

    match CompressedBundleHeaderEncoding::new().compress(&primary_bundle_block) {
        Ok(compressed) => reencode(&compressed, &bundle[primary_bundle_block_length..], buffer),
        Err(_) => None,
    }
}

/// CCSDS 734.2-B-1 - B2.2 Compressed Bundle Header Encoding
pub(crate) fn decompress(bundle: &[u8], buffer: &mut [u8]) -> Option<usize> {
    let (primary_bundle_block, primary_bundle_block_length) = match PrimaryBundleBlock::decode(bundle) {
        Ok(decoded) => decoded,
        Err(_) => return None,
    };

    if !primary_bundle_block.dictionary.buffer.is_empty() {
        return None;
    }

    let mut dictionary_buffer = [0u8; DECOMPRESSED_DICTIONARY_MAXIMUM_LENGTH];

    match CompressedBundleHeaderEncoding::new().decompress(&primary_bundle_block, &mut dictionary_buffer) {
        Ok(decompressed) => reencode(&decompressed, &bundle[primary_bundle_block_length..], buffer),
        Err(_) => None,
    }
}

fn reencode(primary_bundle_block: &PrimaryBundleBlock<'_>, canonical_bundle_blocks: &[u8], buffer: &mut [u8]) -> Option<usize> {
    let primary_bundle_block_end = match primary_bundle_block.encode(buffer) {
        Ok(primary_bundle_block_length) => primary_bundle_block_length,
        Err(_) => return None,
    };

    let canonical_bundle_blocks_start = primary_bundle_block_end;
    let canonical_bundle_blocks_end = canonical_bundle_blocks_start + canonical_bundle_blocks.len();

    match buffer.get_mut(canonical_bundle_blocks_start..canonical_bundle_blocks_end) {
        Some(destination) => {
            destination.copy_from_slice(canonical_bundle_blocks);

            Some(canonical_bundle_blocks_end)
        },
        None => None,
    }
}

#[cfg(test)]
mod test {
    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::protocol_data_unit::bundle::bundle::Bundle;
    use crate::service::convergence_layer_adapter::compress;
    use crate::service::convergence_layer_adapter::decompress;

    #[test]
    fn compresses_and_decompresses_a_conformant_bundle() {
        let mut bundle = [0u8; 256];
        let mut compressed = [0u8; 256];
        let mut decompressed = [0u8; 256];
        let mut test_bundle = TestBundle::new(SINGLETON, b"data");

        test_bundle.report_to = b"dtn:none";

        let bundle_length = test_bundle.encode(&mut bundle);
        let compressed_length = compress(&bundle[..bundle_length], &mut compressed).unwrap();

        assert!(compressed_length < bundle_length);
        assert_eq!(decompress(&bundle[..bundle_length], &mut decompressed), None);

        let decompressed_length = decompress(&compressed[..compressed_length], &mut decompressed).unwrap();
        let original = Bundle::decode(&bundle[..bundle_length]).unwrap().0;
        let restored = Bundle::decode(&decompressed[..decompressed_length]).unwrap().0;

        assert_eq!(restored.primary_bundle_block.destination_endpoint_identifier(), original.primary_bundle_block.destination_endpoint_identifier());
        assert_eq!(restored.primary_bundle_block.source_endpoint_identifier(), original.primary_bundle_block.source_endpoint_identifier());
        assert_eq!(restored.bundle_payload_block().unwrap().block_type_specific_data, b"data");
    }

    #[test]
    fn leaves_a_non_conformant_bundle_uncompressed() {
        let mut bundle = [0u8; 256];
        let mut compressed = [0u8; 256];
        let mut test_bundle = TestBundle::new(SINGLETON, b"data");

        test_bundle.report_to = b"dtn:other";

        let bundle_length = test_bundle.encode(&mut bundle);

        assert_eq!(compress(&bundle[..bundle_length], &mut compressed), None);
    }
}
