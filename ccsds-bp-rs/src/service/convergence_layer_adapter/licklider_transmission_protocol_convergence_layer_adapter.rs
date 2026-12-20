use ccsds_ltp_rs::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
use ccsds_ltp_rs::service::licklider_transmission_protocol_service::Indication;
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

/// CCSDS 734.2-B-1 - B3.1 Encapsulation of Bundles in LTP Blocks
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LickliderTransmissionProtocolRequest<'a> {
    TransmissionRequest(TransmissionRequest<&'a [u8]>),
    ServiceDataAggregationTransmissionRequest(ServiceDataAggregationTransmissionRequest<&'a [u8]>),
}

/// CCSDS 734.2-B-1 - B3 LTP Convergence Layer Adapter
pub struct LickliderTransmissionProtocolConvergenceLayerAdapter<'s> {
    pub bundle_protocol_client_service_identifier: u64,
    pub transmission_mode: LickliderTransmissionProtocolTransmissionMode,
    pub transmission_buffer: &'s mut [u8],
    pub reception_buffer: &'s mut [u8],
    pub green_part_reassembly_buffers: &'s mut [GreenPartReassemblyBuffer<'s>],
}

impl<'s> LickliderTransmissionProtocolConvergenceLayerAdapter<'s> {
    /// CCSDS 734.2-B-1 - B3 LTP Convergence Layer Adapter
    pub fn new(
        bundle_protocol_client_service_identifier: u64,
        transmission_mode: LickliderTransmissionProtocolTransmissionMode,
        transmission_buffer: &'s mut [u8],
        reception_buffer: &'s mut [u8],
        green_part_reassembly_buffers: &'s mut [GreenPartReassemblyBuffer<'s>],
    ) -> Self {
        Self {
            bundle_protocol_client_service_identifier,
            transmission_mode,
            transmission_buffer,
            reception_buffer,
            green_part_reassembly_buffers,
        }
    }

    /// CCSDS 734.2-B-1 - B3.1 Encapsulation of Bundles in LTP Blocks
    pub fn convergence_layer_request<'a>(&'a mut self, convergence_layer_request: ConvergenceLayerRequest<'a, u64>) -> Result<LickliderTransmissionProtocolRequest<'a>, ConvergenceLayerAdapterError> {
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

        match self.transmission_mode {
            LickliderTransmissionProtocolTransmissionMode::ReliableAggregated => match ServiceDataAggregationTransmissionRequest::new(transmission_request) {
                Ok(service_data_aggregation_transmission_request) => Ok(LickliderTransmissionProtocolRequest::ServiceDataAggregationTransmissionRequest(service_data_aggregation_transmission_request)),
                Err(error) => Err(ConvergenceLayerAdapterError::ServiceDataAggregationServiceError(error)),
            },
            _ => Ok(LickliderTransmissionProtocolRequest::TransmissionRequest(transmission_request)),
        }
    }

    /// CCSDS 734.2-B-1 - B3.1.2 Reliable Transmission via LTP
    pub fn red_part_reception_indication<'a>(&'a mut self, red_part_reception_indication: RedPartReceptionIndication<&'a [u8]>) -> ConvergenceLayerIndication<'a> {
        Self::deliver(self.reception_buffer, red_part_reception_indication.red_part_bytes)
    }

    /// CCSDS 734.2-B-1 - B3.1.2 Reliable Transmission via LTP
    pub fn service_data_aggregation_indication<'a>(&'a mut self, service_data_aggregation_indication: ServiceDataAggregationIndication<Indication<'a>>) -> Option<ConvergenceLayerIndication<'a>> {
        if service_data_aggregation_indication.service_access_point.client_service_identifier != self.bundle_protocol_client_service_identifier {
            return None;
        }

        match service_data_aggregation_indication.indication {
            Indication::RedPartReceptionIndication(red_part_reception_indication) => Some(self.red_part_reception_indication(red_part_reception_indication)),
            _ => None,
        }
    }

    /// CCSDS 734.2-B-1 - B3.1.3 Unreliable Transmission via LTP
    pub fn green_part_segment_arrival_indication<'a>(&'a mut self, green_part_segment_arrival_indication: GreenPartSegmentArrivalIndication<&'a [u8]>) -> Option<ConvergenceLayerIndication<'a>> {
        let session_identifier = green_part_segment_arrival_indication.session_identifier;
        let green_part_bytes = green_part_segment_arrival_indication.green_part_bytes;

        if green_part_segment_arrival_indication.offset == 0 && green_part_segment_arrival_indication.end_of_block {
            return Some(Self::deliver(self.reception_buffer, green_part_bytes));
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
                None => return None,
            },
            None => return None,
        };

        let reassembly = &mut self.green_part_reassembly_buffers[reassembly_index];
        let green_part_start = reassembly.length;
        let green_part_end = green_part_start + green_part_bytes.len();

        if green_part_segment_arrival_indication.offset != green_part_start as u64 || green_part_end > reassembly.buffer.len() {
            reassembly.session_identifier = None;

            return None;
        }

        reassembly.buffer[green_part_start..green_part_end].copy_from_slice(green_part_bytes);
        reassembly.length = green_part_end;

        if !green_part_segment_arrival_indication.end_of_block {
            return None;
        }

        reassembly.session_identifier = None;

        Some(Self::deliver(self.reception_buffer, &reassembly.buffer[..green_part_end]))
    }

    /// CCSDS 734.2-B-1 - B2.2 Compressed Bundle Header Encoding
    fn deliver<'a>(reception_buffer: &'a mut [u8], bundle: &'a [u8]) -> ConvergenceLayerIndication<'a> {
        match decompress(bundle, reception_buffer) {
            Some(bundle_length) => ConvergenceLayerIndication { bundle: &reception_buffer[..bundle_length] },
            None => ConvergenceLayerIndication { bundle },
        }
    }
}

#[cfg(test)]
mod test {
    use ccsds_ltp_rs::function::service_data_aggregation::ServiceAccessPoint;
    use ccsds_ltp_rs::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;
    use ccsds_ltp_rs::service::licklider_transmission_protocol_service::Indication;
    use ccsds_ltp_rs::service::licklider_transmission_protocol_service::green_part_segment_arrival_indication::GreenPartSegmentArrivalIndication;
    use ccsds_ltp_rs::service::licklider_transmission_protocol_service::reception_session_start_indication::ReceptionSessionStartIndication;
    use ccsds_ltp_rs::service::licklider_transmission_protocol_service::red_part_reception_indication::RedPartReceptionIndication;
    use ccsds_ltp_rs::service::service_data_aggregation_service::service_data_aggregation_indication::ServiceDataAggregationIndication;

    use crate::function::test::SINGLETON;
    use crate::function::test::TestBundle;
    use crate::protocol_data_unit::bundle::bundle::Bundle;
    use crate::service::bundle_protocol_agent::ConvergenceLayerRequest;
    use crate::service::convergence_layer_adapter::ConvergenceLayerIndication;
    use crate::service::convergence_layer_adapter::compress;
    use crate::service::convergence_layer_adapter::licklider_transmission_protocol_convergence_layer_adapter::GreenPartReassemblyBuffer;
    use crate::service::convergence_layer_adapter::licklider_transmission_protocol_convergence_layer_adapter::LickliderTransmissionProtocolConvergenceLayerAdapter;
    use crate::service::convergence_layer_adapter::licklider_transmission_protocol_convergence_layer_adapter::LickliderTransmissionProtocolRequest;
    use crate::service::convergence_layer_adapter::licklider_transmission_protocol_convergence_layer_adapter::LickliderTransmissionProtocolTransmissionMode;

    const BUNDLE_PROTOCOL: u64 = 1;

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

        let transmission_request = match adapter.convergence_layer_request(ConvergenceLayerRequest { neighbor: 9, bundle: &bundle[..bundle_length] }).unwrap() {
            LickliderTransmissionProtocolRequest::TransmissionRequest(transmission_request) => transmission_request,
            request => panic!("{request:?}"),
        };

        assert_eq!(transmission_request.destination_client_service_identifier, BUNDLE_PROTOCOL);
        assert_eq!(transmission_request.destination_ltp_engine_identifier, 9);
        assert_eq!(transmission_request.client_service_data_to_send, &compressed[..compressed_length]);
        assert_eq!(transmission_request.length_of_the_red_part_of_the_data, compressed_length);
    }

    #[test]
    fn transmits_a_bundle_through_service_data_aggregation() {
        adapter!(adapter, LickliderTransmissionProtocolTransmissionMode::ReliableAggregated, reassembly);

        let mut bundle = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);

        let transmission_request = match adapter.convergence_layer_request(ConvergenceLayerRequest { neighbor: 9, bundle: &bundle[..bundle_length] }).unwrap() {
            LickliderTransmissionProtocolRequest::ServiceDataAggregationTransmissionRequest(service_data_aggregation_transmission_request) => service_data_aggregation_transmission_request.transmission_request,
            request => panic!("{request:?}"),
        };

        assert_eq!(transmission_request.length_of_the_red_part_of_the_data, transmission_request.client_service_data_to_send.len());
    }

    #[test]
    fn transmits_a_bundle_as_green_part() {
        adapter!(adapter, LickliderTransmissionProtocolTransmissionMode::Unreliable, reassembly);

        let mut bundle = [0u8; 256];
        let mut test_bundle = TestBundle::new(SINGLETON, b"data");

        test_bundle.report_to = b"dtn:other";

        let bundle_length = test_bundle.encode(&mut bundle);

        let transmission_request = match adapter.convergence_layer_request(ConvergenceLayerRequest { neighbor: 9, bundle: &bundle[..bundle_length] }).unwrap() {
            LickliderTransmissionProtocolRequest::TransmissionRequest(transmission_request) => transmission_request,
            request => panic!("{request:?}"),
        };

        assert_eq!(transmission_request.client_service_data_to_send, &bundle[..bundle_length]);
        assert_eq!(transmission_request.length_of_the_red_part_of_the_data, 0);
    }

    #[test]
    fn delivers_a_decompressed_red_part() {
        adapter!(adapter, LickliderTransmissionProtocolTransmissionMode::Reliable, reassembly);

        let mut bundle = [0u8; 256];
        let mut compressed = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);
        let compressed_length = compress(&bundle[..bundle_length], &mut compressed).unwrap();

        let convergence_layer_indication = adapter.red_part_reception_indication(RedPartReceptionIndication::new(session_identifier(1), &compressed[..compressed_length], true, 7));
        let delivered = Bundle::decode(convergence_layer_indication.bundle).unwrap().0;

        assert!(!delivered.primary_bundle_block.dictionary.buffer().is_empty());
        assert_eq!(delivered.bundle_payload_block().unwrap().block_type_specific_data, b"data");
    }

    #[test]
    fn delivers_only_bundle_protocol_capsules() {
        adapter!(adapter, LickliderTransmissionProtocolTransmissionMode::ReliableAggregated, reassembly);

        let mut bundle = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);
        let indication = Indication::RedPartReceptionIndication(RedPartReceptionIndication::new(session_identifier(1), &bundle[..bundle_length], true, 7));
        let reception_session_start_indication = Indication::ReceptionSessionStartIndication(ReceptionSessionStartIndication::new(session_identifier(1)));
        let bundle_protocol = ServiceAccessPoint {
            client_service_identifier: BUNDLE_PROTOCOL,
        };

        assert_eq!(adapter.service_data_aggregation_indication(ServiceDataAggregationIndication::new(ServiceAccessPoint { client_service_identifier: 3 }, indication)), None);
        assert_eq!(adapter.service_data_aggregation_indication(ServiceDataAggregationIndication::new(bundle_protocol, reception_session_start_indication)), None);
        assert_eq!(adapter.service_data_aggregation_indication(ServiceDataAggregationIndication::new(bundle_protocol, indication)), Some(ConvergenceLayerIndication { bundle: &bundle[..bundle_length] }));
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

        assert_eq!(adapter.green_part_segment_arrival_indication(GreenPartSegmentArrivalIndication::new(session_identifier(1), &bundle[first_start..first_end], 0, false, 7)), None);

        assert_eq!(adapter.green_part_segment_arrival_indication(GreenPartSegmentArrivalIndication::new(session_identifier(1), &bundle[second_start..second_end], second_start as u64, true, 7)), Some(ConvergenceLayerIndication { bundle: &bundle[..bundle_length] }));

        assert_eq!(adapter.green_part_reassembly_buffers[0].session_identifier, None);
    }

    #[test]
    fn delivers_a_single_green_part_segment() {
        adapter!(adapter, LickliderTransmissionProtocolTransmissionMode::Unreliable, reassembly);

        let mut bundle = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);

        assert_eq!(adapter.green_part_segment_arrival_indication(GreenPartSegmentArrivalIndication::new(session_identifier(1), &bundle[..bundle_length], 0, true, 7)), Some(ConvergenceLayerIndication { bundle: &bundle[..bundle_length] }));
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

        assert_eq!(adapter.green_part_segment_arrival_indication(GreenPartSegmentArrivalIndication::new(session_identifier(1), &bundle[first_start..first_end], 0, false, 7)), None);
        assert_eq!(adapter.green_part_segment_arrival_indication(GreenPartSegmentArrivalIndication::new(session_identifier(1), &bundle[third_start..third_end], third_start as u64, true, 7)), None);

        assert_eq!(adapter.green_part_reassembly_buffers[0].session_identifier, None);
    }

    #[test]
    fn ignores_a_green_part_without_its_first_segment() {
        adapter!(adapter, LickliderTransmissionProtocolTransmissionMode::Unreliable, reassembly);

        let mut bundle = [0u8; 256];
        let bundle_length = conformant_bundle(&mut bundle);
        let second_start = 10;
        let second_end = bundle_length;

        assert_eq!(adapter.green_part_segment_arrival_indication(GreenPartSegmentArrivalIndication::new(session_identifier(1), &bundle[second_start..second_end], second_start as u64, true, 7)), None);

        assert_eq!(adapter.green_part_reassembly_buffers[0].session_identifier, None);
    }
}
