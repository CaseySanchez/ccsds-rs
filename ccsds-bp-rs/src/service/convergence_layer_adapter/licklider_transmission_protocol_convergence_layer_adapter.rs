use core::convert::Infallible;

use ccsds_io_rs::sender::Sender;
use ccsds_ltp_rs::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
use ccsds_ltp_rs::service::licklider_transmission_protocol_service::green_part_segment_arrival_indication::GreenPartSegmentArrivalIndication;
use ccsds_ltp_rs::service::licklider_transmission_protocol_service::red_part_reception_indication::RedPartReceptionIndication;
use ccsds_ltp_rs::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;
use ccsds_ltp_rs::service::service_data_aggregation_service::service_data_aggregation_indication::ServiceDataAggregationIndication;
use ccsds_ltp_rs::service::service_data_aggregation_service::service_data_aggregation_transmission_request::ServiceDataAggregationTransmissionRequest;

use crate::service::bundle_protocol_agent::ConvergenceLayerRequest;
use crate::service::convergence_layer_adapter::ConvergenceLayerAdapterError;
use crate::service::convergence_layer_adapter::ConvergenceLayerIndication;
use crate::service::convergence_layer_adapter::compress;
use crate::service::convergence_layer_adapter::decompress;

/// CCSDS 734.2-B-1 - B3.1 Encapsulation of Bundles in LTP Blocks
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LickliderTransmissionProtocolTransmissionMode {
    Reliable,
    ReliableAggregated,
    Unreliable,
}

/// CCSDS 734.2-B-1 - B3.1.3 Unreliable Transmission via LTP
#[derive(Debug, PartialEq, Eq)]
pub struct GreenPartReassemblyBuffer<'s> {
    pub buffer: &'s mut [u8],
    pub length: usize,
    pub session_identifier: Option<SessionIdentifier>,
}

impl<'s> GreenPartReassemblyBuffer<'s> {
    /// CCSDS 734.2-B-1 - B3.1.3 Unreliable Transmission via LTP
    pub fn new(buffer: &'s mut [u8]) -> Self {
        Self {
            buffer,
            length: 0,
            session_identifier: None,
        }
    }
}

/// CCSDS 734.2-B-1 - B3 LTP Convergence Layer Adapter
pub struct LickliderTransmissionProtocolConvergenceLayerAdapter<'s, Engine, UpperLayer> {
    pub bundle_protocol_client_service_identifier: u64,
    pub transmission_mode: LickliderTransmissionProtocolTransmissionMode,
    pub engine: Engine,
    pub upper_layer: UpperLayer,
    pub transmission_buffer: &'s mut [u8],
    pub reception_buffer: &'s mut [u8],
    pub green_part_reassembly_buffers: &'s mut [GreenPartReassemblyBuffer<'s>],
}

impl<'s, Engine, UpperLayer> LickliderTransmissionProtocolConvergenceLayerAdapter<'s, Engine, UpperLayer> {
    /// CCSDS 734.2-B-1 - B3 LTP Convergence Layer Adapter
    pub fn new(
        bundle_protocol_client_service_identifier: u64,
        transmission_mode: LickliderTransmissionProtocolTransmissionMode,
        engine: Engine,
        upper_layer: UpperLayer,
        transmission_buffer: &'s mut [u8],
        reception_buffer: &'s mut [u8],
        green_part_reassembly_buffers: &'s mut [GreenPartReassemblyBuffer<'s>],
    ) -> Self {
        Self {
            bundle_protocol_client_service_identifier,
            transmission_mode,
            engine,
            upper_layer,
            transmission_buffer,
            reception_buffer,
            green_part_reassembly_buffers,
        }
    }
}

impl<'s, Engine, UpperLayer, UpperLayerError> LickliderTransmissionProtocolConvergenceLayerAdapter<'s, Engine, UpperLayer>
where
    UpperLayer: for<'p> Sender<ConvergenceLayerIndication<'p>, Error = UpperLayerError>,
{
    async fn deliver(upper_layer: &mut UpperLayer, reception_buffer: &mut [u8], bundle: &[u8]) -> Result<(), ConvergenceLayerAdapterError<Infallible, UpperLayerError>> {
        let result = match decompress(bundle, reception_buffer) {
            Some(bundle_length) => upper_layer.send(&ConvergenceLayerIndication { bundle: &reception_buffer[..bundle_length] }).await,
            None => upper_layer.send(&ConvergenceLayerIndication { bundle }).await,
        };

        match result {
            Ok(()) => Ok(()),
            Err(error) => Err(ConvergenceLayerAdapterError::UpperLayerError(error)),
        }
    }
}

impl<'s, 'p, Engine, UpperLayer, EngineError, UpperLayerError> Sender<ConvergenceLayerRequest<'p, u64>> for LickliderTransmissionProtocolConvergenceLayerAdapter<'s, Engine, UpperLayer>
where
    Engine: for<'q> Sender<TransmissionRequest<'q>, Error = EngineError> + for<'q> Sender<ServiceDataAggregationTransmissionRequest<'q>, Error = EngineError>,
    UpperLayer: for<'q> Sender<ConvergenceLayerIndication<'q>, Error = UpperLayerError>,
{
    type Error = ConvergenceLayerAdapterError<EngineError, UpperLayerError>;

    /// CCSDS 734.2-B-1 - B3.1 Encapsulation of Bundles in LTP Blocks
    async fn send(&mut self, convergence_layer_request: &ConvergenceLayerRequest<'p, u64>) -> Result<(), Self::Error> {
        let bundle = match compress(convergence_layer_request.bundle, self.transmission_buffer) {
            Some(bundle_length) => &self.transmission_buffer[..bundle_length],
            None => convergence_layer_request.bundle,
        };

        let length_of_the_red_part_of_the_data = match self.transmission_mode {
            LickliderTransmissionProtocolTransmissionMode::Unreliable => 0,
            _ => bundle.len(),
        };

        let transmission_request = match TransmissionRequest::new(self.bundle_protocol_client_service_identifier, convergence_layer_request.neighbor, bundle, length_of_the_red_part_of_the_data) {
            Ok(transmission_request) => transmission_request,
            Err(error) => return Err(ConvergenceLayerAdapterError::LickliderTransmissionProtocolServiceError(error)),
        };

        let result = match self.transmission_mode {
            LickliderTransmissionProtocolTransmissionMode::ReliableAggregated => match ServiceDataAggregationTransmissionRequest::new(transmission_request) {
                Ok(service_data_aggregation_transmission_request) => self.engine.send(&service_data_aggregation_transmission_request).await,
                Err(error) => return Err(ConvergenceLayerAdapterError::ServiceDataAggregationServiceError(error)),
            },
            _ => self.engine.send(&transmission_request).await,
        };

        match result {
            Ok(()) => Ok(()),
            Err(error) => Err(ConvergenceLayerAdapterError::LowerLayerError(error)),
        }
    }
}

impl<'s, 'p, Engine, UpperLayer, UpperLayerError> Sender<RedPartReceptionIndication<'p>> for LickliderTransmissionProtocolConvergenceLayerAdapter<'s, Engine, UpperLayer>
where
    UpperLayer: for<'q> Sender<ConvergenceLayerIndication<'q>, Error = UpperLayerError>,
{
    type Error = ConvergenceLayerAdapterError<Infallible, UpperLayerError>;

    /// CCSDS 734.2-B-1 - B3.1.2 Reliable Transmission via LTP
    async fn send(&mut self, red_part_reception_indication: &RedPartReceptionIndication<'p>) -> Result<(), Self::Error> {
        Self::deliver(&mut self.upper_layer, self.reception_buffer, red_part_reception_indication.red_part_bytes).await
    }
}

impl<'s, 'p, Engine, UpperLayer, UpperLayerError> Sender<ServiceDataAggregationIndication<RedPartReceptionIndication<'p>>> for LickliderTransmissionProtocolConvergenceLayerAdapter<'s, Engine, UpperLayer>
where
    UpperLayer: for<'q> Sender<ConvergenceLayerIndication<'q>, Error = UpperLayerError>,
{
    type Error = ConvergenceLayerAdapterError<Infallible, UpperLayerError>;

    /// CCSDS 734.2-B-1 - B3.1.2 Reliable Transmission via LTP
    async fn send(&mut self, service_data_aggregation_indication: &ServiceDataAggregationIndication<RedPartReceptionIndication<'p>>) -> Result<(), Self::Error> {
        if service_data_aggregation_indication.service_access_point.client_service_identifier != self.bundle_protocol_client_service_identifier {
            return Ok(());
        }

        Self::deliver(&mut self.upper_layer, self.reception_buffer, service_data_aggregation_indication.indication.red_part_bytes).await
    }
}

impl<'s, 'p, Engine, UpperLayer, UpperLayerError> Sender<GreenPartSegmentArrivalIndication<'p>> for LickliderTransmissionProtocolConvergenceLayerAdapter<'s, Engine, UpperLayer>
where
    UpperLayer: for<'q> Sender<ConvergenceLayerIndication<'q>, Error = UpperLayerError>,
{
    type Error = ConvergenceLayerAdapterError<Infallible, UpperLayerError>;

    /// CCSDS 734.2-B-1 - B3.1.3 Unreliable Transmission via LTP
    async fn send(&mut self, green_part_segment_arrival_indication: &GreenPartSegmentArrivalIndication<'p>) -> Result<(), Self::Error> {
        let session_identifier = green_part_segment_arrival_indication.session_identifier;
        let green_part_bytes = green_part_segment_arrival_indication.green_part_bytes;

        if green_part_segment_arrival_indication.offset == 0 && green_part_segment_arrival_indication.end_of_block {
            return Self::deliver(&mut self.upper_layer, self.reception_buffer, green_part_bytes).await;
        }

        let reassembly_index = match self.green_part_reassembly_buffers.iter().position(|reassembly| reassembly.session_identifier == Some(session_identifier)) {
            Some(reassembly_index) => reassembly_index,
            None if green_part_segment_arrival_indication.offset == 0 => match self.green_part_reassembly_buffers.iter().position(|reassembly| reassembly.session_identifier.is_none()) {
                Some(reassembly_index) => {
                    let reassembly = &mut self.green_part_reassembly_buffers[reassembly_index];

                    reassembly.session_identifier = Some(session_identifier);
                    reassembly.length = 0;

                    reassembly_index
                },
                None => return Ok(()),
            },
            None => return Ok(()),
        };

        let reassembly = &mut self.green_part_reassembly_buffers[reassembly_index];
        let green_part_start = reassembly.length;
        let green_part_end = green_part_start + green_part_bytes.len();

        if green_part_segment_arrival_indication.offset != green_part_start as u64 || green_part_end > reassembly.buffer.len() {
            reassembly.session_identifier = None;

            return Ok(());
        }

        reassembly.buffer[green_part_start..green_part_end].copy_from_slice(green_part_bytes);
        reassembly.length = green_part_end;

        if !green_part_segment_arrival_indication.end_of_block {
            return Ok(());
        }

        reassembly.session_identifier = None;

        let bundle_length = reassembly.length;
        let result = match decompress(&reassembly.buffer[..bundle_length], self.reception_buffer) {
            Some(decompressed_length) => self.upper_layer.send(&ConvergenceLayerIndication { bundle: &self.reception_buffer[..decompressed_length] }).await,
            None => self.upper_layer.send(&ConvergenceLayerIndication { bundle: &reassembly.buffer[..bundle_length] }).await,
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

    use ccsds_io_rs::sender::Sender;
    use ccsds_ltp_rs::function::service_data_aggregation::ServiceAccessPoint;
    use ccsds_ltp_rs::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
    use ccsds_ltp_rs::service::licklider_transmission_protocol_service::green_part_segment_arrival_indication::GreenPartSegmentArrivalIndication;
    use ccsds_ltp_rs::service::licklider_transmission_protocol_service::red_part_reception_indication::RedPartReceptionIndication;
    use ccsds_ltp_rs::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;
    use ccsds_ltp_rs::service::service_data_aggregation_service::service_data_aggregation_indication::ServiceDataAggregationIndication;
    use ccsds_ltp_rs::service::service_data_aggregation_service::service_data_aggregation_transmission_request::ServiceDataAggregationTransmissionRequest;

    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::protocol_data_unit::bundle::bundle::Bundle;
    use crate::service::bundle_protocol_agent::ConvergenceLayerRequest;
    use crate::service::convergence_layer_adapter::ConvergenceLayerIndication;
    use crate::service::convergence_layer_adapter::compress;
    use crate::service::convergence_layer_adapter::licklider_transmission_protocol_convergence_layer_adapter::GreenPartReassemblyBuffer;
    use crate::service::convergence_layer_adapter::licklider_transmission_protocol_convergence_layer_adapter::LickliderTransmissionProtocolConvergenceLayerAdapter;
    use crate::service::convergence_layer_adapter::licklider_transmission_protocol_convergence_layer_adapter::LickliderTransmissionProtocolTransmissionMode;
    use crate::service::test::block_on;

    const BUNDLE_PROTOCOL: u64 = 1;

    struct TestEngine {
        aggregated: bool,
        destination_client_service_identifier: u64,
        destination_ltp_engine_identifier: u64,
        length_of_the_red_part_of_the_data: usize,
        data: [u8; 256],
        data_length: usize,
    }

    impl TestEngine {
        fn new() -> Self {
            Self {
                aggregated: false,
                destination_client_service_identifier: 0,
                destination_ltp_engine_identifier: 0,
                length_of_the_red_part_of_the_data: 0,
                data: [0u8; 256],
                data_length: 0,
            }
        }

        fn record(&mut self, transmission_request: &TransmissionRequest<'_>) {
            self.destination_client_service_identifier = transmission_request.destination_client_service_identifier;
            self.destination_ltp_engine_identifier = transmission_request.destination_ltp_engine_identifier;
            self.length_of_the_red_part_of_the_data = transmission_request.length_of_the_red_part_of_the_data;
            self.data_length = transmission_request.client_service_data_to_send.len();
            self.data[..self.data_length].copy_from_slice(transmission_request.client_service_data_to_send);
        }
    }

    impl<'p> Sender<TransmissionRequest<'p>> for TestEngine {
        type Error = Infallible;

        async fn send(&mut self, transmission_request: &TransmissionRequest<'p>) -> Result<(), Self::Error> {
            self.aggregated = false;
            self.record(transmission_request);

            Ok(())
        }
    }

    impl<'p> Sender<ServiceDataAggregationTransmissionRequest<'p>> for TestEngine {
        type Error = Infallible;

        async fn send(&mut self, service_data_aggregation_transmission_request: &ServiceDataAggregationTransmissionRequest<'p>) -> Result<(), Self::Error> {
            self.aggregated = true;
            self.record(&service_data_aggregation_transmission_request.transmission_request);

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

    fn session_identifier(session_number: u64) -> SessionIdentifier {
        SessionIdentifier::new(7, session_number)
    }

    macro_rules! adapter {
        ($adapter:ident, $transmission_mode:expr, $reassembly:ident) => {
            let mut transmission_buffer = [0u8; 256];
            let mut reception_buffer = [0u8; 256];
            let mut reassembly_buffer = [0u8; 256];
            let mut $reassembly = [GreenPartReassemblyBuffer::new(&mut reassembly_buffer)];
            let mut $adapter = LickliderTransmissionProtocolConvergenceLayerAdapter::new(
                BUNDLE_PROTOCOL,
                $transmission_mode,
                TestEngine::new(),
                TestUpperLayer::new(),
                &mut transmission_buffer,
                &mut reception_buffer,
                &mut $reassembly,
            );
        };
    }

    #[test]
    fn transmits_a_compressed_bundle_as_red_part() {
        adapter!(adapter, LickliderTransmissionProtocolTransmissionMode::Reliable, reassembly);

        let mut bundle = [0u8; 256];
        let mut compressed = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);
        let compressed_length = compress(&bundle[..bundle_length], &mut compressed).unwrap();

        block_on(adapter.send(&ConvergenceLayerRequest { neighbor: 9, bundle: &bundle[..bundle_length] })).unwrap();

        assert!(!adapter.engine.aggregated);
        assert_eq!(adapter.engine.destination_client_service_identifier, BUNDLE_PROTOCOL);
        assert_eq!(adapter.engine.destination_ltp_engine_identifier, 9);
        assert_eq!(&adapter.engine.data[..adapter.engine.data_length], &compressed[..compressed_length]);
        assert_eq!(adapter.engine.length_of_the_red_part_of_the_data, compressed_length);
    }

    #[test]
    fn transmits_a_bundle_through_service_data_aggregation() {
        adapter!(adapter, LickliderTransmissionProtocolTransmissionMode::ReliableAggregated, reassembly);

        let mut bundle = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);

        block_on(adapter.send(&ConvergenceLayerRequest { neighbor: 9, bundle: &bundle[..bundle_length] })).unwrap();

        assert!(adapter.engine.aggregated);
        assert_eq!(adapter.engine.length_of_the_red_part_of_the_data, adapter.engine.data_length);
    }

    #[test]
    fn transmits_a_bundle_as_green_part() {
        adapter!(adapter, LickliderTransmissionProtocolTransmissionMode::Unreliable, reassembly);

        let mut bundle = [0u8; 256];
        let mut test_bundle = TestBundle::new(SINGLETON, b"data");

        test_bundle.report_to = b"dtn:other";

        let bundle_length = test_bundle.encode(&mut bundle);

        block_on(adapter.send(&ConvergenceLayerRequest { neighbor: 9, bundle: &bundle[..bundle_length] })).unwrap();

        assert!(!adapter.engine.aggregated);
        assert_eq!(&adapter.engine.data[..adapter.engine.data_length], &bundle[..bundle_length]);
        assert_eq!(adapter.engine.length_of_the_red_part_of_the_data, 0);
    }

    #[test]
    fn delivers_a_decompressed_red_part() {
        adapter!(adapter, LickliderTransmissionProtocolTransmissionMode::Reliable, reassembly);

        let mut bundle = [0u8; 256];
        let mut compressed = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);
        let compressed_length = compress(&bundle[..bundle_length], &mut compressed).unwrap();

        block_on(adapter.send(&RedPartReceptionIndication::new(session_identifier(1), &compressed[..compressed_length], true, 7))).unwrap();

        let delivered = Bundle::decode(&adapter.upper_layer.bundle[..adapter.upper_layer.bundle_length]).unwrap().0;

        assert_eq!(adapter.upper_layer.count, 1);
        assert!(!delivered.primary_bundle_block.dictionary.buffer.is_empty());
        assert_eq!(delivered.bundle_payload_block().unwrap().block_type_specific_data, b"data");
    }

    #[test]
    fn delivers_only_bundle_protocol_capsules() {
        adapter!(adapter, LickliderTransmissionProtocolTransmissionMode::ReliableAggregated, reassembly);

        let mut bundle = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);
        let red_part_reception_indication = RedPartReceptionIndication::new(session_identifier(1), &bundle[..bundle_length], true, 7);

        block_on(adapter.send(&ServiceDataAggregationIndication::new(ServiceAccessPoint { client_service_identifier: 3 }, red_part_reception_indication))).unwrap();

        assert_eq!(adapter.upper_layer.count, 0);

        block_on(adapter.send(&ServiceDataAggregationIndication::new(ServiceAccessPoint { client_service_identifier: BUNDLE_PROTOCOL }, red_part_reception_indication))).unwrap();

        assert_eq!(adapter.upper_layer.count, 1);
        assert_eq!(&adapter.upper_layer.bundle[..adapter.upper_layer.bundle_length], &bundle[..bundle_length]);
    }

    #[test]
    fn reassembles_green_part_segments() {
        adapter!(adapter, LickliderTransmissionProtocolTransmissionMode::Unreliable, reassembly);

        let mut bundle = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);
        let first_start = 0;
        let first_end = 10;
        let second_start = first_end;
        let second_end = bundle_length;

        block_on(adapter.send(&GreenPartSegmentArrivalIndication::new(session_identifier(1), &bundle[first_start..first_end], 0, false, 7))).unwrap();

        assert_eq!(adapter.upper_layer.count, 0);

        block_on(adapter.send(&GreenPartSegmentArrivalIndication::new(session_identifier(1), &bundle[second_start..second_end], second_start as u64, true, 7))).unwrap();

        assert_eq!(adapter.upper_layer.count, 1);
        assert_eq!(&adapter.upper_layer.bundle[..adapter.upper_layer.bundle_length], &bundle[..bundle_length]);
        assert_eq!(adapter.green_part_reassembly_buffers[0].session_identifier, None);
    }

    #[test]
    fn delivers_a_single_green_part_segment() {
        adapter!(adapter, LickliderTransmissionProtocolTransmissionMode::Unreliable, reassembly);

        let mut bundle = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);

        block_on(adapter.send(&GreenPartSegmentArrivalIndication::new(session_identifier(1), &bundle[..bundle_length], 0, true, 7))).unwrap();

        assert_eq!(adapter.upper_layer.count, 1);
    }

    #[test]
    fn drops_a_green_part_with_a_gap() {
        adapter!(adapter, LickliderTransmissionProtocolTransmissionMode::Unreliable, reassembly);

        let mut bundle = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);
        let first_start = 0;
        let first_end = 10;
        let third_start = 20;
        let third_end = bundle_length;

        block_on(adapter.send(&GreenPartSegmentArrivalIndication::new(session_identifier(1), &bundle[first_start..first_end], 0, false, 7))).unwrap();
        block_on(adapter.send(&GreenPartSegmentArrivalIndication::new(session_identifier(1), &bundle[third_start..third_end], third_start as u64, true, 7))).unwrap();

        assert_eq!(adapter.upper_layer.count, 0);
        assert_eq!(adapter.green_part_reassembly_buffers[0].session_identifier, None);
    }

    #[test]
    fn ignores_a_green_part_without_its_first_segment() {
        adapter!(adapter, LickliderTransmissionProtocolTransmissionMode::Unreliable, reassembly);

        let mut bundle = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);
        let second_start = 10;
        let second_end = bundle_length;

        block_on(adapter.send(&GreenPartSegmentArrivalIndication::new(session_identifier(1), &bundle[second_start..second_end], second_start as u64, true, 7))).unwrap();

        assert_eq!(adapter.upper_layer.count, 0);
        assert_eq!(adapter.green_part_reassembly_buffers[0].session_identifier, None);
    }
}
