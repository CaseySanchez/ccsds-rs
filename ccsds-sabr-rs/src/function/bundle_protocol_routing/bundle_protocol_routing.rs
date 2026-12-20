use ccsds_bp_rs::function::RouteDecision;
use ccsds_bp_rs::function::Routing;
use ccsds_bp_rs::protocol_data_unit::administrative_record::StatusReportReasonCode;
use ccsds_bp_rs::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use ccsds_bp_rs::protocol_data_unit::bundle::bundle::Bundle;
use ccsds_bp_rs::protocol_data_unit::bundle_processing_control_flags::Priority;
use ccsds_bp_rs::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
use ccsds_bp_rs::protocol_data_unit::extended_class_of_service_block::extended_class_of_service_block::ExtendedClassOfServiceBlock;

use crate::function::bundle_protocol_routing::BundleProtocolRoutingError;
use crate::function::contact_graph_routing::CandidateRoute;
use crate::function::contact_graph_routing::RoutingBundle;
use crate::function::contact_graph_routing::contact_graph_routing::ContactGraphRoutingProcedure;
use crate::function::contact_graph_routing::estimated_volume_consumption;
use crate::function::contact_graph_routing_state::contact_graph_routing_state::ContactGraphRoutingState;

/// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
pub const BOTTOM_PRIORITY: usize = 0;

/// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
pub const TOP_PRIORITY: usize = 2;

/// CCSDS 734.3-B-1 - 3.2 Contact Graph Routing
#[derive(Debug, PartialEq, Eq)]
pub struct BundleProtocolRouting<'a> {
    pub state: ContactGraphRoutingState<'a>,
    pub procedure: ContactGraphRoutingProcedure,
    pub local_node: u64,
    pub candidate_routes: &'a mut [CandidateRoute],
    pub candidate_route_count: usize,
    pub last_error: Option<BundleProtocolRoutingError>,
}

impl<'a> BundleProtocolRouting<'a> {
    /// CCSDS 734.3-B-1 - 3.2 Contact Graph Routing
    pub fn new(state: ContactGraphRoutingState<'a>, procedure: ContactGraphRoutingProcedure, local_node: u64, candidate_routes: &'a mut [CandidateRoute]) -> Self {
        Self {
            state,
            procedure,
            local_node,
            candidate_routes,
            candidate_route_count: 0,
            last_error: None,
        }
    }

    /// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
    pub fn priority(bundle: &Bundle<'_>, extended_class_of_service: Option<&ExtendedClassOfServiceBlock>) -> Result<usize, BundleProtocolRoutingError> {
        if extended_class_of_service.is_some_and(|extended_class_of_service| extended_class_of_service.critical()) {
            return Ok(TOP_PRIORITY);
        }

        match bundle.primary_bundle_block.bundle_processing_control_flags.priority() {
            Priority::Bulk => Ok(BOTTOM_PRIORITY),
            Priority::Normal => Ok(1),
            Priority::Expedited => Ok(TOP_PRIORITY),
            Priority::Reserved(_) => Err(BundleProtocolRoutingError::ReservedPriority),
        }
    }

    /// CCSDS 734.3-B-1 - 1.4 Definitions
    pub fn estimated_volume_consumption(bundle: &Bundle<'_>, bundle_length: usize) -> u64 {
        let payload_length = match bundle.bundle_payload_block() {
            Some(bundle_payload_block) => bundle_payload_block.block_type_specific_data.len(),
            None => 0,
        };

        let header_length = bundle_length.saturating_sub(payload_length);

        estimated_volume_consumption(header_length as u64, payload_length as u64)
    }

    /// CCSDS 734.3-B-1 - 3.2 Contact Graph Routing
    pub fn routing_bundle(bundle: &Bundle<'_>, extended_class_of_service: Option<&ExtendedClassOfServiceBlock>) -> Result<RoutingBundle, BundleProtocolRoutingError> {
        let primary_bundle_block = &bundle.primary_bundle_block;

        let destination_node = match primary_bundle_block.destination_endpoint_identifier() {
            Ok(endpoint_identifier) => match InterplanetaryNetworkEndpointIdentifier::from_endpoint_identifier(&endpoint_identifier) {
                Ok(interplanetary_network_endpoint_identifier) => interplanetary_network_endpoint_identifier.node_number,
                Err(_) => return Err(BundleProtocolRoutingError::InvalidDestination),
            },
            Err(_) => return Err(BundleProtocolRoutingError::InvalidDestination),
        };

        let priority = match Self::priority(bundle, extended_class_of_service) {
            Ok(priority) => priority,
            Err(error) => return Err(error),
        };

        let flags = &primary_bundle_block.bundle_processing_control_flags;

        Ok(RoutingBundle {
            destination_node,
            expiration_time: primary_bundle_block.creation_timestamp.time.saturating_add(primary_bundle_block.lifetime),
            estimated_volume_consumption: Self::estimated_volume_consumption(bundle, bundle.encoded_length()),
            priority,
            is_critical: extended_class_of_service.is_some_and(|extended_class_of_service| extended_class_of_service.critical()),
            is_fragmentation_permitted: !flags.bundle_must_not_be_fragmented(),
            is_custodial: flags.custody_transfer_is_requested(),
            previous_node: None,
            is_reforwarded_due_to_custody_refusal: false,
        })
    }

    fn no_route(&mut self, error: Option<BundleProtocolRoutingError>) -> RouteDecision<u64> {
        self.candidate_route_count = 0;
        self.last_error = error;

        RouteDecision::Contraindicated {
            reason_code: StatusReportReasonCode::NoKnownRouteToDestinationFromHere,
            declare_failure: false,
        }
    }
}

impl Routing for BundleProtocolRouting<'_> {
    type Neighbor = u64;

    /// CCSDS 734.3-B-1 - 3.2 Contact Graph Routing
    fn route(&mut self, bundle: &Bundle<'_>, extended_class_of_service: Option<&ExtendedClassOfServiceBlock>, now: DelayTolerantNetworkingTime) -> RouteDecision<u64> {
        let routing_bundle = match Self::routing_bundle(bundle, extended_class_of_service) {
            Ok(routing_bundle) => routing_bundle,
            Err(error) => return self.no_route(Some(error)),
        };

        let candidate_route_count = match self.procedure.route(&mut self.state, self.local_node, &routing_bundle, now.seconds, self.candidate_routes) {
            Ok(candidate_route_count) => candidate_route_count,
            Err(error) => return self.no_route(Some(BundleProtocolRoutingError::ContactGraphRoutingError(error))),
        };

        if candidate_route_count == 0 {
            return self.no_route(None);
        }

        self.candidate_route_count = candidate_route_count;
        self.last_error = None;

        RouteDecision::Forward {
            neighbor: self.candidate_routes[0].entry_node,
            maximum_bundle_length: None,
            unidirectional: false,
        }
    }

    /// CCSDS 734.3-B-1 - 3.2.8 CGR Forwarding
    fn additional_neighbor(&mut self, index: usize) -> Option<u64> {
        let candidate_index = index + 1;

        if candidate_index >= self.candidate_route_count {
            return None;
        }

        self.candidate_routes.get(candidate_index).map(|candidate_route| candidate_route.entry_node)
    }

    /// CCSDS 734.3-B-1 - 3.2.6 Populating the Candidate Routes List
    fn transmitted(&mut self, neighbor: u64, bundle: &Bundle<'_>, extended_class_of_service: Option<&ExtendedClassOfServiceBlock>, bundle_length: usize) {
        if let Ok(priority) = Self::priority(bundle, extended_class_of_service) {
            self.state.transmitted(neighbor, priority, Self::estimated_volume_consumption(bundle, bundle_length));
        }
    }
}

#[cfg(test)]
mod test {
    use ccsds_bp_rs::function::RouteDecision;
    use ccsds_bp_rs::function::Routing;
    use ccsds_bp_rs::protocol_data_unit::administrative_record::StatusReportReasonCode;
    use ccsds_bp_rs::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
    use ccsds_bp_rs::protocol_data_unit::block_processing_control_flags::block_processing_control_flags::BlockProcessingControlFlags;
    use ccsds_bp_rs::protocol_data_unit::bundle::bundle::Bundle;
    use ccsds_bp_rs::protocol_data_unit::bundle::canonical_bundle_blocks::CanonicalBundleBlocks;
    use ccsds_bp_rs::protocol_data_unit::bundle_processing_control_flags::Priority;
    use ccsds_bp_rs::protocol_data_unit::bundle_processing_control_flags::bundle_processing_control_flags::BundleProcessingControlFlags;
    use ccsds_bp_rs::protocol_data_unit::canonical_bundle_block::canonical_bundle_block::CanonicalBundleBlock;
    use ccsds_bp_rs::protocol_data_unit::endpoint_identifier::dictionary::Dictionary;
    use ccsds_bp_rs::protocol_data_unit::endpoint_identifier::dictionary_mut::DictionaryMut;
    use ccsds_bp_rs::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
    use ccsds_bp_rs::protocol_data_unit::extended_class_of_service_block::extended_class_of_service_block::ExtendedClassOfServiceBlock;
    use ccsds_bp_rs::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;
    use ccsds_bp_rs::protocol_data_unit::primary_bundle_block::primary_bundle_block::PrimaryBundleBlock;

    use crate::function::bundle_protocol_routing::BundleProtocolRoutingError;
    use crate::function::bundle_protocol_routing::bundle_protocol_routing::BundleProtocolRouting;
    use crate::function::bundle_protocol_routing::bundle_protocol_routing::TOP_PRIORITY;
    use crate::function::contact_graph_routing::CandidateRoute;
    use crate::function::contact_graph_routing::contact_graph_routing::ContactGraphRoutingProcedure;
    use crate::function::contact_graph_routing::estimated_volume_consumption;
    use crate::function::contact_graph_routing_state::contact_graph_routing_state::test::contact_graph_routing_state;
    use crate::function::contact_plan::OneWayLightTimeMargin;
    use crate::function::route_computation::route_computation::RouteComputationProcedure;
    use crate::function::route_computation::test::A;
    use crate::function::route_computation::test::B;
    use crate::function::route_computation::test::C;

    const PAYLOAD: &[u8] = &[0x55; 100];

    fn encode(priority: Priority, destination: (&[u8], &[u8]), buffer: &mut [u8]) -> usize {
        let mut dictionary_buffer = [0u8; 64];
        let mut dictionary = DictionaryMut::new(&mut dictionary_buffer);
        let destination = dictionary.insert(&EndpointIdentifier::new(destination.0, destination.1).unwrap()).unwrap();
        let source = dictionary.insert(&EndpointIdentifier::new(b"ipn", b"1.1").unwrap()).unwrap();
        let mut flags = BundleProcessingControlFlags::new(0);

        flags.set_priority(priority).unwrap();

        let primary_bundle_block = PrimaryBundleBlock::new(flags, destination, source, source, source, CreationTimestamp::new(0, 0), 5000, Dictionary::new(dictionary.buffer()), None, None);
        let mut payload_flags = BlockProcessingControlFlags::default();

        payload_flags.set_last_block(true);

        let blocks = [CanonicalBundleBlock::bundle_payload_block(payload_flags, PAYLOAD)];

        Bundle::new(primary_bundle_block, CanonicalBundleBlocks::Decoded(&blocks)).encode(buffer).unwrap()
    }

    fn now() -> DelayTolerantNetworkingTime {
        DelayTolerantNetworkingTime { seconds: 1000, nanoseconds: 0 }
    }

    fn procedure() -> ContactGraphRoutingProcedure {
        ContactGraphRoutingProcedure::new(RouteComputationProcedure::new(OneWayLightTimeMargin::default()))
    }

    #[test]
    fn forwards_a_bundle_and_accounts_for_its_transmission() {
        contact_graph_routing_state!(state);
        let mut candidate_routes = [CandidateRoute::default(); 4];
        let mut routing = BundleProtocolRouting::new(state, procedure(), A, &mut candidate_routes);
        let mut buffer = [0u8; 256];
        let length = encode(Priority::Normal, (b"ipn", b"4.1"), &mut buffer);
        let (bundle, _) = Bundle::decode(&buffer[..length]).unwrap();
        let expected_estimated_volume_consumption = estimated_volume_consumption((length - PAYLOAD.len()) as u64, PAYLOAD.len() as u64);

        assert_eq!(BundleProtocolRouting::estimated_volume_consumption(&bundle, length), expected_estimated_volume_consumption);
        assert_eq!(
            routing.route(&bundle, None, now()),
            RouteDecision::Forward {
                neighbor: B,
                maximum_bundle_length: None,
                unidirectional: false,
            }
        );
        assert_eq!(routing.additional_neighbor(0), None);
        assert_eq!(routing.state.applicable_backlog(B, 1), expected_estimated_volume_consumption);

        routing.transmitted(B, &bundle, None, length);

        assert_eq!(routing.state.applicable_backlog(B, 0), 0);
    }

    #[test]
    fn forwards_a_critical_bundle_to_every_neighbor() {
        contact_graph_routing_state!(state);
        let mut candidate_routes = [CandidateRoute::default(); 4];
        let mut routing = BundleProtocolRouting::new(state, procedure(), A, &mut candidate_routes);
        let mut buffer = [0u8; 256];
        let length = encode(Priority::Bulk, (b"ipn", b"4.1"), &mut buffer);
        let (bundle, _) = Bundle::decode(&buffer[..length]).unwrap();
        let extended_class_of_service = ExtendedClassOfServiceBlock::new(true, false, false, 0, None);

        assert_eq!(BundleProtocolRouting::priority(&bundle, Some(&extended_class_of_service)), Ok(TOP_PRIORITY));
        assert_eq!(
            routing.route(&bundle, Some(&extended_class_of_service), now()),
            RouteDecision::Forward {
                neighbor: B,
                maximum_bundle_length: None,
                unidirectional: false,
            }
        );
        assert_eq!(routing.additional_neighbor(0), Some(C));
        assert_eq!(routing.additional_neighbor(1), None);
        assert_eq!(routing.state.applicable_backlog(C, TOP_PRIORITY), BundleProtocolRouting::estimated_volume_consumption(&bundle, length));
    }

    #[test]
    fn contraindicates_forwarding_without_a_route() {
        contact_graph_routing_state!(state);
        let mut candidate_routes = [CandidateRoute::default(); 4];
        let mut routing = BundleProtocolRouting::new(state, procedure(), A, &mut candidate_routes);
        let no_route = RouteDecision::Contraindicated {
            reason_code: StatusReportReasonCode::NoKnownRouteToDestinationFromHere,
            declare_failure: false,
        };

        let mut buffer = [0u8; 256];
        let length = encode(Priority::Normal, (b"ipn", b"9.1"), &mut buffer);
        let (bundle, _) = Bundle::decode(&buffer[..length]).unwrap();

        assert_eq!(routing.route(&bundle, None, now()), no_route);
        assert_eq!(routing.last_error, None);
        assert_eq!(routing.additional_neighbor(0), None);

        let length = encode(Priority::Normal, (b"dtn", b"none"), &mut buffer);
        let (bundle, _) = Bundle::decode(&buffer[..length]).unwrap();

        assert_eq!(routing.route(&bundle, None, now()), no_route);
        assert_eq!(routing.last_error, Some(BundleProtocolRoutingError::InvalidDestination));

        let length = encode(Priority::Reserved(3), (b"ipn", b"4.1"), &mut buffer);
        let (bundle, _) = Bundle::decode(&buffer[..length]).unwrap();

        assert_eq!(routing.route(&bundle, None, now()), no_route);
        assert_eq!(routing.last_error, Some(BundleProtocolRoutingError::ReservedPriority));
    }
}
