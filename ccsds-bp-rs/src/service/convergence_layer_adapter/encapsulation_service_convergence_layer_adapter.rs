use core::convert::Infallible;

use ccsds_epp_rs::service::encapsulation_service::encapsulation_indication::EncapsulationIndication;
use ccsds_epp_rs::service::encapsulation_service::encapsulation_request::EncapsulationRequest;
use ccsds_epp_rs::service_data_unit::data_unit::data_unit::DataUnit;
use ccsds_io_rs::sender::Sender;

use crate::service::bundle_protocol_agent::ConvergenceLayerRequest;
use crate::service::convergence_layer_adapter::ConvergenceLayerAdapterError;
use crate::service::convergence_layer_adapter::ConvergenceLayerIndication;
use crate::service::convergence_layer_adapter::compress;
use crate::service::convergence_layer_adapter::decompress;

/// CCSDS 734.2-B-1 - B5 CCSDS Encapsulation Service Convergence Layer Adapter
pub struct EncapsulationServiceConvergenceLayerAdapter<'s, Encapsulation, UpperLayer> {
    pub encapsulation_protocol_identifier: u8,
    pub encapsulation_protocol_identifier_extension: Option<u8>,
    pub encapsulation: Encapsulation,
    pub upper_layer: UpperLayer,
    pub transmission_buffer: &'s mut [u8],
    pub reception_buffer: &'s mut [u8],
}

impl<'s, Encapsulation, UpperLayer> EncapsulationServiceConvergenceLayerAdapter<'s, Encapsulation, UpperLayer> {
    /// CCSDS 734.2-B-1 - B5 CCSDS Encapsulation Service Convergence Layer Adapter
    pub fn new(
        encapsulation_protocol_identifier: u8,
        encapsulation_protocol_identifier_extension: Option<u8>,
        encapsulation: Encapsulation,
        upper_layer: UpperLayer,
        transmission_buffer: &'s mut [u8],
        reception_buffer: &'s mut [u8],
    ) -> Self {
        Self {
            encapsulation_protocol_identifier,
            encapsulation_protocol_identifier_extension,
            encapsulation,
            upper_layer,
            transmission_buffer,
            reception_buffer,
        }
    }
}

impl<'s, 'p, Encapsulation, UpperLayer, SpaceDataLinkProtocolChannel, EncapsulationError, UpperLayerError> Sender<ConvergenceLayerRequest<'p, SpaceDataLinkProtocolChannel>>
    for EncapsulationServiceConvergenceLayerAdapter<'s, Encapsulation, UpperLayer>
where
    SpaceDataLinkProtocolChannel: Copy,
    Encapsulation: for<'q> Sender<EncapsulationRequest<'q, SpaceDataLinkProtocolChannel>, Error = EncapsulationError>,
    UpperLayer: for<'q> Sender<ConvergenceLayerIndication<'q>, Error = UpperLayerError>,
{
    type Error = ConvergenceLayerAdapterError<EncapsulationError, UpperLayerError>;

    /// CCSDS 734.2-B-1 - B5 CCSDS Encapsulation Service Convergence Layer Adapter
    async fn send(&mut self, convergence_layer_request: &ConvergenceLayerRequest<'p, SpaceDataLinkProtocolChannel>) -> Result<(), Self::Error> {
        let bundle = match compress(convergence_layer_request.bundle, self.transmission_buffer) {
            Some(bundle_length) => &self.transmission_buffer[..bundle_length],
            None => convergence_layer_request.bundle,
        };

        let data_unit = match DataUnit::new(bundle) {
            Ok(data_unit) => data_unit,
            Err(error) => return Err(ConvergenceLayerAdapterError::DataUnitError(error)),
        };

        let encapsulation_request = match EncapsulationRequest::new(data_unit, convergence_layer_request.neighbor, self.encapsulation_protocol_identifier, self.encapsulation_protocol_identifier_extension, None) {
            Ok(encapsulation_request) => encapsulation_request,
            Err(error) => return Err(ConvergenceLayerAdapterError::EncapsulationServiceError(error)),
        };

        match self.encapsulation.send(&encapsulation_request).await {
            Ok(()) => Ok(()),
            Err(error) => Err(ConvergenceLayerAdapterError::LowerLayerError(error)),
        }
    }
}

impl<'s, 'p, Encapsulation, UpperLayer, SpaceDataLinkProtocolChannel, UpperLayerError> Sender<EncapsulationIndication<'p, SpaceDataLinkProtocolChannel>>
    for EncapsulationServiceConvergenceLayerAdapter<'s, Encapsulation, UpperLayer>
where
    UpperLayer: for<'q> Sender<ConvergenceLayerIndication<'q>, Error = UpperLayerError>,
{
    type Error = ConvergenceLayerAdapterError<Infallible, UpperLayerError>;

    /// CCSDS 734.2-B-1 - B5 CCSDS Encapsulation Service Convergence Layer Adapter
    async fn send(&mut self, encapsulation_indication: &EncapsulationIndication<'p, SpaceDataLinkProtocolChannel>) -> Result<(), Self::Error> {
        if encapsulation_indication.encapsulation_protocol_identifier != self.encapsulation_protocol_identifier
            || encapsulation_indication.encapsulation_protocol_identifier_extension != self.encapsulation_protocol_identifier_extension
        {
            return Ok(());
        }

        let bundle = encapsulation_indication.data_unit.buffer;
        let result = match decompress(bundle, self.reception_buffer) {
            Some(bundle_length) => self.upper_layer.send(&ConvergenceLayerIndication { bundle: &self.reception_buffer[..bundle_length] }).await,
            None => self.upper_layer.send(&ConvergenceLayerIndication { bundle }).await,
        };

        match result {
            Ok(()) => Ok(()),
            Err(error) => Err(ConvergenceLayerAdapterError::UpperLayerError(error)),
        }
    }
}

#[cfg(test)]
mod test {
    use core::convert::Infallible;

    use ccsds_epp_rs::service::encapsulation_service::encapsulation_indication::EncapsulationIndication;
    use ccsds_epp_rs::service::encapsulation_service::encapsulation_request::EncapsulationRequest;
    use ccsds_epp_rs::service_data_unit::data_unit::data_unit::DataUnit;
    use ccsds_io_rs::sender::Sender;

    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::protocol_data_unit::bundle::bundle::Bundle;
    use crate::service::bundle_protocol_agent::ConvergenceLayerRequest;
    use crate::service::convergence_layer_adapter::ConvergenceLayerIndication;
    use crate::service::convergence_layer_adapter::compress;
    use crate::service::convergence_layer_adapter::encapsulation_service_convergence_layer_adapter::EncapsulationServiceConvergenceLayerAdapter;
    use crate::service::test::block_on;

    const BUNDLE_PROTOCOL: u8 = 0b110;
    const BUNDLE_PROTOCOL_EXTENSION: u8 = 0b0011;

    struct TestEncapsulation {
        space_data_link_protocol_channel: u8,
        encapsulation_protocol_identifier: u8,
        encapsulation_protocol_identifier_extension: Option<u8>,
        data: [u8; 256],
        data_length: usize,
    }

    impl TestEncapsulation {
        fn new() -> Self {
            Self {
                space_data_link_protocol_channel: 0,
                encapsulation_protocol_identifier: 0,
                encapsulation_protocol_identifier_extension: None,
                data: [0u8; 256],
                data_length: 0,
            }
        }
    }

    impl<'p> Sender<EncapsulationRequest<'p, u8>> for TestEncapsulation {
        type Error = Infallible;

        async fn send(&mut self, encapsulation_request: &EncapsulationRequest<'p, u8>) -> Result<(), Self::Error> {
            self.space_data_link_protocol_channel = encapsulation_request.space_data_link_protocol_channel;
            self.encapsulation_protocol_identifier = encapsulation_request.encapsulation_protocol_identifier;
            self.encapsulation_protocol_identifier_extension = encapsulation_request.encapsulation_protocol_identifier_extension;
            self.data_length = encapsulation_request.data_unit.buffer.len();
            self.data[..self.data_length].copy_from_slice(encapsulation_request.data_unit.buffer);

            Ok(())
        }
    }

    struct TestUpperLayer {
        count: usize,
        bundle: [u8; 256],
        bundle_length: usize,
    }

    impl TestUpperLayer {
        fn new() -> Self {
            Self {
                count: 0,
                bundle: [0u8; 256],
                bundle_length: 0,
            }
        }
    }

    impl<'p> Sender<ConvergenceLayerIndication<'p>> for TestUpperLayer {
        type Error = Infallible;

        async fn send(&mut self, convergence_layer_indication: &ConvergenceLayerIndication<'p>) -> Result<(), Self::Error> {
            self.count += 1;
            self.bundle_length = convergence_layer_indication.bundle.len();
            self.bundle[..self.bundle_length].copy_from_slice(convergence_layer_indication.bundle);

            Ok(())
        }
    }

    fn conformant_bundle(buffer: &mut [u8]) -> usize {
        let mut test_bundle = TestBundle::new(SINGLETON, b"data");

        test_bundle.report_to = b"dtn:none";

        test_bundle.encode(buffer)
    }

    macro_rules! adapter {
        ($adapter:ident) => {
            let mut transmission_buffer = [0u8; 256];
            let mut reception_buffer = [0u8; 256];
            let mut $adapter = EncapsulationServiceConvergenceLayerAdapter::new(
                BUNDLE_PROTOCOL,
                Some(BUNDLE_PROTOCOL_EXTENSION),
                TestEncapsulation::new(),
                TestUpperLayer::new(),
                &mut transmission_buffer,
                &mut reception_buffer,
            );
        };
    }

    #[test]
    fn transmits_a_compressed_bundle() {
        adapter!(adapter);

        let mut bundle = [0u8; 256];
        let mut compressed = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);
        let compressed_length = compress(&bundle[..bundle_length], &mut compressed).unwrap();

        block_on(adapter.send(&ConvergenceLayerRequest { neighbor: 4u8, bundle: &bundle[..bundle_length] })).unwrap();

        assert_eq!(adapter.encapsulation.space_data_link_protocol_channel, 4);
        assert_eq!(adapter.encapsulation.encapsulation_protocol_identifier, BUNDLE_PROTOCOL);
        assert_eq!(adapter.encapsulation.encapsulation_protocol_identifier_extension, Some(BUNDLE_PROTOCOL_EXTENSION));
        assert_eq!(&adapter.encapsulation.data[..adapter.encapsulation.data_length], &compressed[..compressed_length]);
    }

    #[test]
    fn transmits_a_non_conformant_bundle_unchanged() {
        adapter!(adapter);

        let mut bundle = [0u8; 256];
        let mut test_bundle = TestBundle::new(SINGLETON, b"data");

        test_bundle.report_to = b"dtn:other";

        let bundle_length = test_bundle.encode(&mut bundle);

        block_on(adapter.send(&ConvergenceLayerRequest { neighbor: 4u8, bundle: &bundle[..bundle_length] })).unwrap();

        assert_eq!(&adapter.encapsulation.data[..adapter.encapsulation.data_length], &bundle[..bundle_length]);
    }

    #[test]
    fn delivers_a_decompressed_bundle() {
        adapter!(adapter);

        let mut bundle = [0u8; 256];
        let mut compressed = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);
        let compressed_length = compress(&bundle[..bundle_length], &mut compressed).unwrap();
        let data_unit = DataUnit::new(&compressed[..compressed_length]).unwrap();

        block_on(adapter.send(&EncapsulationIndication::new(data_unit, 4u8, BUNDLE_PROTOCOL, Some(BUNDLE_PROTOCOL_EXTENSION)).unwrap())).unwrap();

        let delivered = Bundle::decode(&adapter.upper_layer.bundle[..adapter.upper_layer.bundle_length]).unwrap().0;

        assert_eq!(adapter.upper_layer.count, 1);
        assert!(!delivered.primary_bundle_block.dictionary.buffer.is_empty());
        assert_eq!(delivered.bundle_payload_block().unwrap().block_type_specific_data, b"data");
    }

    #[test]
    fn ignores_other_encapsulation_protocols() {
        adapter!(adapter);

        let mut bundle = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);

        block_on(adapter.send(&EncapsulationIndication::new(DataUnit::new(&bundle[..bundle_length]).unwrap(), 4u8, 0b010, None).unwrap())).unwrap();
        block_on(adapter.send(&EncapsulationIndication::new(DataUnit::new(&bundle[..bundle_length]).unwrap(), 4u8, BUNDLE_PROTOCOL, Some(0b0100)).unwrap())).unwrap();

        assert_eq!(adapter.upper_layer.count, 0);
    }
}
