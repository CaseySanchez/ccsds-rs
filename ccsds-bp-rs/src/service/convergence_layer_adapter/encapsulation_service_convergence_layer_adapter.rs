use ccsds_epp_rs::service::encapsulation_service::encapsulation_indication::EncapsulationIndication;
use ccsds_epp_rs::service::encapsulation_service::encapsulation_request::EncapsulationRequest;

use crate::service::bundle_protocol_agent::ConvergenceLayerRequest;
use crate::service::convergence_layer_adapter::ConvergenceLayerAdapterError;
use crate::service::convergence_layer_adapter::ConvergenceLayerIndication;
use crate::service::convergence_layer_adapter::compress;
use crate::service::convergence_layer_adapter::decompress;

/// CCSDS 734.2-B-1 - B5 CCSDS Encapsulation Service Convergence Layer Adapter
pub struct EncapsulationServiceConvergenceLayerAdapter<'s> {
    pub encapsulation_protocol_identifier: u8,
    pub encapsulation_protocol_identifier_extension: Option<u8>,
    pub transmission_buffer: &'s mut [u8],
    pub reception_buffer: &'s mut [u8],
}

impl<'s> EncapsulationServiceConvergenceLayerAdapter<'s> {
    /// CCSDS 734.2-B-1 - B5 CCSDS Encapsulation Service Convergence Layer Adapter
    pub fn new(encapsulation_protocol_identifier: u8, encapsulation_protocol_identifier_extension: Option<u8>, transmission_buffer: &'s mut [u8], reception_buffer: &'s mut [u8]) -> Self {
        Self {
            encapsulation_protocol_identifier,
            encapsulation_protocol_identifier_extension,
            transmission_buffer,
            reception_buffer,
        }
    }

    /// CCSDS 734.2-B-1 - B5 CCSDS Encapsulation Service Convergence Layer Adapter
    pub fn convergence_layer_request<'a, SpaceDataLinkProtocolChannel>(
        &'a mut self,
        convergence_layer_request: ConvergenceLayerRequest<'a, SpaceDataLinkProtocolChannel>,
    ) -> Result<EncapsulationRequest<&'a [u8], SpaceDataLinkProtocolChannel>, ConvergenceLayerAdapterError> {
        let bundle = match compress(convergence_layer_request.bundle, self.transmission_buffer) {
            Some(bundle_length) => &self.transmission_buffer[..bundle_length],
            None => convergence_layer_request.bundle,
        };

        match EncapsulationRequest::new(bundle, convergence_layer_request.neighbor, self.encapsulation_protocol_identifier, self.encapsulation_protocol_identifier_extension, None) {
            Ok(encapsulation_request) => Ok(encapsulation_request),
            Err(error) => Err(ConvergenceLayerAdapterError::EncapsulationServiceError(error)),
        }
    }

    /// CCSDS 734.2-B-1 - B5 CCSDS Encapsulation Service Convergence Layer Adapter
    pub fn encapsulation_indication<'a, SpaceDataLinkProtocolChannel>(&'a mut self, encapsulation_indication: EncapsulationIndication<&'a [u8], SpaceDataLinkProtocolChannel>) -> Option<ConvergenceLayerIndication<'a>> {
        if encapsulation_indication.encapsulation_protocol_identifier != self.encapsulation_protocol_identifier
            || encapsulation_indication.encapsulation_protocol_identifier_extension != self.encapsulation_protocol_identifier_extension
        {
            return None;
        }

        let bundle = match decompress(encapsulation_indication.data_unit, self.reception_buffer) {
            Some(bundle_length) => &self.reception_buffer[..bundle_length],
            None => encapsulation_indication.data_unit,
        };

        Some(ConvergenceLayerIndication { bundle })
    }
}

#[cfg(test)]
mod test {
    use ccsds_epp_rs::service::encapsulation_service::EncapsulationServiceError;
    use ccsds_epp_rs::service::encapsulation_service::encapsulation_indication::EncapsulationIndication;

    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::protocol_data_unit::bundle::bundle::Bundle;
    use crate::service::bundle_protocol_agent::ConvergenceLayerRequest;
    use crate::service::convergence_layer_adapter::ConvergenceLayerAdapterError;
    use crate::service::convergence_layer_adapter::compress;
    use crate::service::convergence_layer_adapter::encapsulation_service_convergence_layer_adapter::EncapsulationServiceConvergenceLayerAdapter;

    const BUNDLE_PROTOCOL: u8 = 0b110;
    const BUNDLE_PROTOCOL_EXTENSION: u8 = 0b0011;

    fn conformant_bundle(buffer: &mut [u8]) -> usize {
        let mut test_bundle = TestBundle::new(SINGLETON, b"data");

        test_bundle.report_to = b"dtn:none";

        test_bundle.encode(buffer)
    }

    macro_rules! adapter {
        ($adapter:ident) => {
            let mut transmission_buffer = [0u8; 256];
            let mut reception_buffer = [0u8; 256];
            let mut $adapter = EncapsulationServiceConvergenceLayerAdapter::new(BUNDLE_PROTOCOL, Some(BUNDLE_PROTOCOL_EXTENSION), &mut transmission_buffer, &mut reception_buffer);
        };
    }

    #[test]
    fn transmits_a_compressed_bundle() {
        adapter!(adapter);

        let mut bundle = [0u8; 256];
        let mut compressed = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);
        let compressed_length = compress(&bundle[..bundle_length], &mut compressed).unwrap();
        let encapsulation_request = adapter.convergence_layer_request(ConvergenceLayerRequest { neighbor: 4u8, bundle: &bundle[..bundle_length] }).unwrap();

        assert_eq!(encapsulation_request.space_data_link_protocol_channel, 4);
        assert_eq!(encapsulation_request.encapsulation_protocol_identifier, BUNDLE_PROTOCOL);
        assert_eq!(encapsulation_request.encapsulation_protocol_identifier_extension, Some(BUNDLE_PROTOCOL_EXTENSION));
        assert_eq!(encapsulation_request.data_unit, &compressed[..compressed_length]);
    }

    #[test]
    fn transmits_a_non_conformant_bundle_unchanged() {
        adapter!(adapter);

        let mut bundle = [0u8; 256];
        let mut test_bundle = TestBundle::new(SINGLETON, b"data");

        test_bundle.report_to = b"dtn:other";

        let bundle_length = test_bundle.encode(&mut bundle);
        let encapsulation_request = adapter.convergence_layer_request(ConvergenceLayerRequest { neighbor: 4u8, bundle: &bundle[..bundle_length] }).unwrap();

        assert_eq!(encapsulation_request.data_unit, &bundle[..bundle_length]);
    }

    #[test]
    fn rejects_a_missing_encapsulation_protocol_identifier_extension() {
        adapter!(adapter);

        adapter.encapsulation_protocol_identifier_extension = None;

        assert!(matches!(
            adapter.convergence_layer_request(ConvergenceLayerRequest { neighbor: 4u8, bundle: &[1] }),
            Err(ConvergenceLayerAdapterError::EncapsulationServiceError(EncapsulationServiceError::MissingEncapsulationProtocolIdentifierExtension))
        ));
    }

    #[test]
    fn delivers_a_decompressed_bundle() {
        adapter!(adapter);

        let mut bundle = [0u8; 256];
        let mut compressed = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);
        let compressed_length = compress(&bundle[..bundle_length], &mut compressed).unwrap();
        let encapsulation_indication = EncapsulationIndication::new(&compressed[..compressed_length], 4u8, BUNDLE_PROTOCOL, Some(BUNDLE_PROTOCOL_EXTENSION)).unwrap();
        let convergence_layer_indication = adapter.encapsulation_indication(encapsulation_indication).unwrap();
        let delivered = Bundle::decode(convergence_layer_indication.bundle).unwrap().0;

        assert!(!delivered.primary_bundle_block.dictionary.buffer().is_empty());
        assert_eq!(delivered.bundle_payload_block().unwrap().block_type_specific_data, b"data");
    }

    #[test]
    fn ignores_other_encapsulation_protocols() {
        adapter!(adapter);

        let mut bundle = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);

        assert_eq!(adapter.encapsulation_indication(EncapsulationIndication::new(&bundle[..bundle_length], 4u8, 0b010, None).unwrap()), None);
        assert_eq!(adapter.encapsulation_indication(EncapsulationIndication::new(&bundle[..bundle_length], 4u8, BUNDLE_PROTOCOL, Some(0b0100)).unwrap()), None);
    }
}
