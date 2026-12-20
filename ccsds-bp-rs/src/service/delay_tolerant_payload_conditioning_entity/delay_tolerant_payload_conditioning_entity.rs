use core::ops::Range;

use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
use crate::function::delay_tolerant_payload_conditioning::ElisionFunction;
use crate::function::delay_tolerant_payload_conditioning::TransmissionProfile;
use crate::function::delay_tolerant_payload_conditioning::acknowledgment_handling_procedure::acknowledgment_handling_procedure::AcknowledgmentHandlingProcedure;
use crate::function::delay_tolerant_payload_conditioning::data_protocol_data_unit_handling_procedure::data_protocol_data_unit_handling_procedure::DataProtocolDataUnitHandlingProcedure;
use crate::function::delay_tolerant_payload_conditioning::data_protocol_data_unit_handling_procedure::data_protocol_data_unit_handling_procedure::DataProtocolDataUnitOutcome;
use crate::function::delay_tolerant_payload_conditioning::data_protocol_data_unit_handling_procedure::data_protocol_data_unit_handling_procedure::DataProtocolDataUnitReception;
use crate::function::delay_tolerant_payload_conditioning::data_protocol_data_unit_transmission_procedure::data_protocol_data_unit_transmission_procedure::DataProtocolDataUnitTransmissionProcedure;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::delay_tolerant_payload_conditioning_state::DelayTolerantPayloadConditioningState;
use crate::function::delay_tolerant_payload_conditioning::payload_aggregation_procedure::payload_aggregation_procedure::PayloadAggregationProcedure;
use crate::function::delay_tolerant_payload_conditioning::payload_completion_procedure::payload_completion_procedure::PayloadCompletionProcedure;
use crate::function::delay_tolerant_payload_conditioning::payload_delivery_procedure::payload_delivery_procedure::PayloadDeliveryProcedure;
use crate::function::delay_tolerant_payload_conditioning::payload_time_limit_check_procedure::payload_time_limit_check_procedure::PayloadTimeLimitCheckProcedure;
use crate::function::delay_tolerant_payload_conditioning::placeholder_expiration_procedure::placeholder_expiration_procedure::PlaceholderExpirationProcedure;
use crate::function::delay_tolerant_payload_conditioning::retransmission_check_procedure::retransmission_check_procedure::RetransmissionCheckProcedure;
use crate::function::delay_tolerant_payload_conditioning::topic_registration_procedure::topic_registration_procedure::TopicRegistrationProcedure;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::ProtocolDataUnitType;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::data_item_block::DataItemBlocks;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::DelayTolerantPayloadConditioningProtocolDataUnit;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit_header::DelayTolerantPayloadConditioningProtocolDataUnitHeader;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::topic_block::TopicBlocks;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;
use crate::protocol_data_unit::self_delimiting_numeric_value::SELF_DELIMITING_NUMERIC_VALUE_MAXIMUM_LENGTH;
use crate::service::bundle_protocol_agent::Clock;
use crate::service::bundle_protocol_service::DeliveryOptions;
use crate::service::bundle_protocol_service::bundle_delivery_indication::BundleDeliveryIndication;
use crate::service::bundle_protocol_service::send_request;
use crate::service::delay_tolerant_payload_conditioning_entity::AcknowledgmentTransmissionParameters;
use crate::service::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntityError;
use crate::service::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntityOutput;
use crate::service::delay_tolerant_payload_conditioning_service::FaultExpression;
use crate::service::delay_tolerant_payload_conditioning_service::UserApplicationIndication;
use crate::service::delay_tolerant_payload_conditioning_service::fault_indication::FaultIndication;
use crate::service::delay_tolerant_payload_conditioning_service::item_indication::ItemIndication;
use crate::service::delay_tolerant_payload_conditioning_service::register_request::RegisterRequest;
use crate::service::delay_tolerant_payload_conditioning_service::send_request::SendRequest;
use crate::service::delay_tolerant_payload_conditioning_service::unregister_request::UnregisterRequest;

/// CCSDS 734.2-B-1 - E4.2 DTPC PDU Header
const ACKNOWLEDGMENT_PROTOCOL_DATA_UNIT_MAXIMUM_LENGTH: usize = 1 + 2 * SELF_DELIMITING_NUMERIC_VALUE_MAXIMUM_LENGTH;

/// CCSDS 734.2-B-1 - E1.3.1 DTPC Endpoint
pub struct DelayTolerantPayloadConditioningEntity<'s, EntityClock, Elision> {
    pub delay_tolerant_payload_conditioning_endpoint_identifier: EndpointIdentifier<'s>,
    pub transmission_profiles: &'s [TransmissionProfile<'s>],
    pub acknowledgment_transmission_parameters: AcknowledgmentTransmissionParameters,
    pub state: DelayTolerantPayloadConditioningState<'s>,
    pub clock: EntityClock,
    pub elision: Elision,
    topic_registration_procedure: TopicRegistrationProcedure,
    payload_aggregation_procedure: PayloadAggregationProcedure,
    payload_completion_procedure: PayloadCompletionProcedure,
    data_protocol_data_unit_transmission_procedure: DataProtocolDataUnitTransmissionProcedure,
    payload_time_limit_check_procedure: PayloadTimeLimitCheckProcedure,
    retransmission_check_procedure: RetransmissionCheckProcedure,
    acknowledgment_handling_procedure: AcknowledgmentHandlingProcedure,
    data_protocol_data_unit_handling_procedure: DataProtocolDataUnitHandlingProcedure,
    payload_delivery_procedure: PayloadDeliveryProcedure,
    placeholder_expiration_procedure: PlaceholderExpirationProcedure,
}

impl<'s, EntityClock, Elision> DelayTolerantPayloadConditioningEntity<'s, EntityClock, Elision> {
    /// CCSDS 734.2-B-1 - E1.3.1 DTPC Endpoint
    pub fn new(
        delay_tolerant_payload_conditioning_endpoint_identifier: EndpointIdentifier<'s>,
        transmission_profiles: &'s [TransmissionProfile<'s>],
        acknowledgment_transmission_parameters: AcknowledgmentTransmissionParameters,
        state: DelayTolerantPayloadConditioningState<'s>,
        clock: EntityClock,
        elision: Elision,
    ) -> Self {
        Self {
            delay_tolerant_payload_conditioning_endpoint_identifier,
            transmission_profiles,
            acknowledgment_transmission_parameters,
            state,
            clock,
            elision,
            topic_registration_procedure: TopicRegistrationProcedure::new(),
            payload_aggregation_procedure: PayloadAggregationProcedure::new(),
            payload_completion_procedure: PayloadCompletionProcedure::new(),
            data_protocol_data_unit_transmission_procedure: DataProtocolDataUnitTransmissionProcedure::new(),
            payload_time_limit_check_procedure: PayloadTimeLimitCheckProcedure::new(),
            retransmission_check_procedure: RetransmissionCheckProcedure::new(),
            acknowledgment_handling_procedure: AcknowledgmentHandlingProcedure::new(),
            data_protocol_data_unit_handling_procedure: DataProtocolDataUnitHandlingProcedure::new(),
            payload_delivery_procedure: PayloadDeliveryProcedure::new(),
            placeholder_expiration_procedure: PlaceholderExpirationProcedure::new(),
        }
    }
}

impl<'s, EntityClock, Elision> DelayTolerantPayloadConditioningEntity<'s, EntityClock, Elision>
where
    EntityClock: Clock,
    Elision: ElisionFunction,
{
    /// CCSDS 734.2-B-1 - E3.2.1 Register
    pub fn register_request(&mut self, register_request: RegisterRequest) -> Result<(), FaultIndication> {
        match self.topic_registration_procedure.register(&mut self.state, &register_request) {
            Ok(()) => Ok(()),
            Err(error) => Err(FaultIndication::new(FaultExpression::ProcedureError(error))),
        }
    }

    /// CCSDS 734.2-B-1 - E3.2.2 Unregister
    pub fn unregister_request(&mut self, unregister_request: UnregisterRequest) {
        self.topic_registration_procedure.unregister(&mut self.state, &unregister_request);
    }

    /// CCSDS 734.2-B-1 - E3.3 Transmission Procedures
    pub fn send_request<ApplicationDataItem: AsRef<[u8]>>(&mut self, send_request: SendRequest<'_, ApplicationDataItem>) -> DelayTolerantPayloadConditioningEntityOutputs<'_, 's, 'static, EntityClock, Elision> {
        let now = self.clock.now().seconds;

        let result = match self.payload_aggregation_procedure.aggregate(&mut self.state, self.transmission_profiles, &send_request, now, &mut self.elision) {
            Ok(Some(payload_aggregator_index)) => self.complete(payload_aggregator_index, now),
            Ok(None) => Ok(None),
            Err(error) => Err(error),
        };

        let mut outputs = self.outputs(now);

        outputs.completed(result);

        outputs
    }

    /// CCSDS 734.2-B-1 - E3.8 Reception Procedures
    pub fn bundle_delivery_indication<'a>(&mut self, bundle_delivery_indication: BundleDeliveryIndication<'a, &'a [u8]>) -> DelayTolerantPayloadConditioningEntityOutputs<'_, 's, 'a, EntityClock, Elision> {
        let now = self.clock.now().seconds;
        let header_information = bundle_delivery_indication.header_information;
        let application_data_unit = bundle_delivery_indication.application_data_unit;

        if header_information.application_data_unit_is_an_administrative_record {
            return self.outputs(now);
        }

        let protocol_data_unit = match DelayTolerantPayloadConditioningProtocolDataUnit::decode(application_data_unit) {
            Ok(protocol_data_unit) => protocol_data_unit,
            Err(_) => return self.outputs(now),
        };

        let source_endpoint_identifier = header_information.source_endpoint_identifier;

        if protocol_data_unit.header.protocol_data_unit_type == ProtocolDataUnitType::Acknowledgment {
            let _ = self.acknowledgment_handling_procedure.handle(&mut self.state, self.transmission_profiles, &source_endpoint_identifier, &protocol_data_unit.header);

            return self.outputs(now);
        }

        let reception = DataProtocolDataUnitReception {
            time_of_delivery: header_information.time_of_delivery.seconds,
            remaining_time_to_live: header_information.remaining_time_to_live,
            now,
        };

        let result = self.data_protocol_data_unit_handling_procedure.handle(&mut self.state, &source_endpoint_identifier, &protocol_data_unit.header, application_data_unit, &reception);
        let mut outputs = self.outputs(now);

        let outcome = match result {
            Ok(outcome) => outcome,
            Err(error) => {
                outputs.procedure_error = Some(error);

                return outputs;
            },
        };

        if outcome.acknowledge() {
            outputs.acknowledgment = Some((source_endpoint_identifier, protocol_data_unit.header));
        }

        outputs.delivery = match outcome {
            DataProtocolDataUnitOutcome::Unacknowledged { .. } => Some(PendingDelivery::ApplicationDataUnit {
                application_data_unit,
                source_endpoint_identifier,
                application_data_item_position: ApplicationDataItemPosition::new(application_data_unit, &protocol_data_unit),
            }),
            DataProtocolDataUnitOutcome::Collected { collector_index, deliver: true } => Some(PendingDelivery::Collector { collector_index, received: None }),
            _ => None,
        };

        outputs
    }

    /// CCSDS 734.2-B-1 - E3.6 Payload Time Limit Check
    pub fn expire_timers(&mut self) -> DelayTolerantPayloadConditioningEntityOutputs<'_, 's, 'static, EntityClock, Elision> {
        let now = self.clock.now().seconds;
        let mut outputs = self.outputs(now);

        outputs.check = PendingCheck::PayloadTimeLimitCheck { first_payload_aggregator_index: 0 };

        outputs
    }

    /// CCSDS 734.2-B-1 - E3.6 Payload Time Limit Check
    pub fn next_expiration(&self) -> Option<DelayTolerantNetworkingTime> {
        let payload_time_limit = self.payload_time_limit_check_procedure.next_expiration(&self.state, self.transmission_profiles);
        let retransmission = self.retransmission_check_procedure.next_expiration(&self.state);
        let placeholder_expiration = self.placeholder_expiration_procedure.next_expiration(&self.state);

        payload_time_limit.into_iter().chain(retransmission).chain(placeholder_expiration).min().map(|seconds| DelayTolerantNetworkingTime { seconds, nanoseconds: 0 })
    }

    /// CCSDS 734.2-B-1 - E3.4 Payload Completion
    fn complete(&mut self, payload_aggregator_index: usize, now: u64) -> Result<Option<usize>, DelayTolerantPayloadConditioningProcedureError> {
        self.payload_completion_procedure.complete(&mut self.state, self.transmission_profiles, payload_aggregator_index, now)
    }

    /// CCSDS 734.2-B-1 - E1.3.1 DTPC Endpoint
    fn outputs<'a>(&mut self, now: u64) -> DelayTolerantPayloadConditioningEntityOutputs<'_, 's, 'a, EntityClock, Elision> {
        DelayTolerantPayloadConditioningEntityOutputs {
            entity: self,
            now,
            procedure_error: None,
            transmitted_outbound_index: None,
            outbound_index: None,
            acknowledgment: None,
            acknowledgment_protocol_data_unit: [0u8; ACKNOWLEDGMENT_PROTOCOL_DATA_UNIT_MAXIMUM_LENGTH],
            delivery: None,
            check: PendingCheck::None,
        }
    }
}

/// CCSDS 734.2-B-1 - E3.11.2 Application Data Item Delivery
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ApplicationDataItemPosition {
    topic: Option<(u64, u64)>,
    data_item_blocks_start: usize,
    topic_blocks_start: usize,
}

impl ApplicationDataItemPosition {
    /// CCSDS 734.2-B-1 - E3.11.2 Application Data Item Delivery
    fn new(application_data_unit: &[u8], protocol_data_unit: &DelayTolerantPayloadConditioningProtocolDataUnit<'_>) -> Self {
        let topic_blocks_start = application_data_unit.len() - protocol_data_unit.content.len();

        Self {
            topic: None,
            data_item_blocks_start: topic_blocks_start,
            topic_blocks_start,
        }
    }

    /// CCSDS 734.2-B-1 - E3.11.2 Application Data Item Delivery
    fn next(&mut self, state: &DelayTolerantPayloadConditioningState<'_>, application_data_unit: &[u8]) -> Option<LocatedApplicationDataItem> {
        loop {
            if let Some((topic_identifier, user_application)) = self.topic {
                let mut data_item_blocks = DataItemBlocks {
                    buffer: &application_data_unit[self.data_item_blocks_start..self.topic_blocks_start],
                };

                if let Some(data_item_block) = data_item_blocks.next() {
                    let application_data_item_end = self.topic_blocks_start - data_item_blocks.buffer.len();
                    let application_data_item_start = application_data_item_end - data_item_block.application_data_item.len();

                    self.data_item_blocks_start = application_data_item_end;

                    return Some(LocatedApplicationDataItem {
                        topic_identifier,
                        user_application,
                        application_data_item: application_data_item_start..application_data_item_end,
                    });
                }
            }

            let mut topic_blocks = TopicBlocks {
                buffer: &application_data_unit[self.topic_blocks_start..],
            };

            let topic_block = match topic_blocks.next() {
                Some(topic_block) => topic_block,
                None => return None,
            };

            self.topic_blocks_start = application_data_unit.len() - topic_blocks.buffer.len();
            self.data_item_blocks_start = self.topic_blocks_start - topic_block.topic_block_body.len();
            self.topic = state.topic_registration(topic_block.topic_identifier).map(|topic_registration| (topic_block.topic_identifier, topic_registration.user_application));
        }
    }
}

/// CCSDS 734.2-B-1 - E3.11.2 Application Data Item Delivery
#[derive(Debug, Clone, PartialEq, Eq)]
struct LocatedApplicationDataItem {
    topic_identifier: u64,
    user_application: u64,
    application_data_item: Range<usize>,
}

/// CCSDS 734.2-B-1 - E3.11 Payload Delivery
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingDelivery<'a> {
    ApplicationDataUnit {
        application_data_unit: &'a [u8],
        source_endpoint_identifier: EndpointIdentifier<'a>,
        application_data_item_position: ApplicationDataItemPosition,
    },
    Collector {
        collector_index: usize,
        received: Option<(usize, ApplicationDataItemPosition)>,
    },
}

/// CCSDS 734.2-B-1 - E3.6 Payload Time Limit Check
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingCheck {
    PayloadTimeLimitCheck { first_payload_aggregator_index: usize },
    RetransmissionCheck { first_outbound_index: usize },
    PlaceholderExpiration,
    None,
}

/// CCSDS 734.2-B-1 - E1.3.1 DTPC Endpoint
#[must_use]
pub struct DelayTolerantPayloadConditioningEntityOutputs<'e, 's, 'a, EntityClock, Elision> {
    entity: &'e mut DelayTolerantPayloadConditioningEntity<'s, EntityClock, Elision>,
    now: u64,
    procedure_error: Option<DelayTolerantPayloadConditioningProcedureError>,
    transmitted_outbound_index: Option<usize>,
    outbound_index: Option<usize>,
    acknowledgment: Option<(EndpointIdentifier<'a>, DelayTolerantPayloadConditioningProtocolDataUnitHeader)>,
    acknowledgment_protocol_data_unit: [u8; ACKNOWLEDGMENT_PROTOCOL_DATA_UNIT_MAXIMUM_LENGTH],
    delivery: Option<PendingDelivery<'a>>,
    check: PendingCheck,
}

impl<'e, 's, 'a, EntityClock, Elision> DelayTolerantPayloadConditioningEntityOutputs<'e, 's, 'a, EntityClock, Elision>
where
    EntityClock: Clock,
    Elision: ElisionFunction,
{
    /// CCSDS 734.2-B-1 - E1.3.1 DTPC Endpoint
    pub fn poll(&mut self) -> Result<Option<DelayTolerantPayloadConditioningEntityOutput<'_>>, DelayTolerantPayloadConditioningEntityError> {
        loop {
            if let Some(error) = self.procedure_error.take() {
                return Ok(Some(Self::fault(error)));
            }

            if let Some(outbound_index) = self.transmitted_outbound_index.take() {
                self.procedure_error = self.transmitted(outbound_index).err();

                continue;
            }

            if let Some(outbound_index) = self.outbound_index.take() {
                if let Err(error) = self.entity.data_protocol_data_unit_transmission_procedure.transmit(&self.entity.state, self.entity.transmission_profiles, outbound_index) {
                    self.procedure_error = Some(error);

                    continue;
                }

                self.transmitted_outbound_index = Some(outbound_index);

                return self.data_request(outbound_index);
            }

            if let Some((source_endpoint_identifier, header)) = self.acknowledgment.take() {
                return self.acknowledgment_request(source_endpoint_identifier, &header);
            }

            match self.delivery {
                Some(PendingDelivery::ApplicationDataUnit {
                    application_data_unit,
                    source_endpoint_identifier,
                    mut application_data_item_position,
                }) => {
                    let located_application_data_item = match application_data_item_position.next(&self.entity.state, application_data_unit) {
                        Some(located_application_data_item) => located_application_data_item,
                        None => {
                            self.delivery = None;

                            continue;
                        },
                    };

                    self.delivery = Some(PendingDelivery::ApplicationDataUnit {
                        application_data_unit,
                        source_endpoint_identifier,
                        application_data_item_position,
                    });

                    return Ok(Some(Self::item_indication(application_data_unit, source_endpoint_identifier, located_application_data_item)));
                },
                Some(PendingDelivery::Collector { collector_index, received }) => {
                    let (received_index, located_application_data_item) = match self.next_collected(collector_index, received) {
                        Some(next_collected) => next_collected,
                        None => {
                            self.delivery = None;

                            continue;
                        },
                    };

                    let received = &self.entity.state.received_data_protocol_data_units[received_index];
                    let source_endpoint_identifier = self.entity.state.data_protocol_data_unit_collectors[collector_index].source_endpoint_identifier().unwrap_or(EndpointIdentifier::null());

                    return Ok(Some(Self::item_indication(&received.buffer[..received.length], source_endpoint_identifier, located_application_data_item)));
                },
                None => {},
            }

            if self.check == PendingCheck::None {
                return Ok(None);
            }

            self.check();
        }
    }

    /// CCSDS 734.2-B-1 - E3.6 Payload Time Limit Check
    fn check(&mut self) {
        match self.check {
            PendingCheck::PayloadTimeLimitCheck { first_payload_aggregator_index } => match self.entity.payload_time_limit_check_procedure.check(&self.entity.state, self.now, first_payload_aggregator_index) {
                Some(payload_aggregator_index) => {
                    let result = self.entity.complete(payload_aggregator_index, self.now);

                    self.completed(result);
                    self.check = PendingCheck::PayloadTimeLimitCheck {
                        first_payload_aggregator_index: payload_aggregator_index + 1,
                    };
                },
                None => self.check = PendingCheck::RetransmissionCheck { first_outbound_index: 0 },
            },
            PendingCheck::RetransmissionCheck { first_outbound_index } => {
                self.outbound_index = self.entity.retransmission_check_procedure.check(&mut self.entity.state, self.entity.transmission_profiles, self.now, first_outbound_index);
                self.check = match self.outbound_index {
                    Some(outbound_index) => PendingCheck::RetransmissionCheck { first_outbound_index: outbound_index + 1 },
                    None => PendingCheck::PlaceholderExpiration,
                };
            },
            PendingCheck::PlaceholderExpiration => match self.entity.placeholder_expiration_procedure.expire(&mut self.entity.state, self.now) {
                Some(collector_index) => self.delivery = Some(PendingDelivery::Collector { collector_index, received: None }),
                None => self.check = PendingCheck::None,
            },
            PendingCheck::None => {},
        }
    }

    /// CCSDS 734.2-B-1 - E3.11.1 General
    fn next_collected(&mut self, collector_index: usize, received: Option<(usize, ApplicationDataItemPosition)>) -> Option<(usize, LocatedApplicationDataItem)> {
        let mut received = received;

        loop {
            let (received_index, position) = match received {
                Some((received_index, position)) => (received_index, Some(position)),
                None => match self.entity.payload_delivery_procedure.next(&self.entity.state, collector_index) {
                    Some(received_index) => (received_index, self.received_position(collector_index, received_index)),
                    None => return None,
                },
            };

            if let Some(mut position) = position {
                let received_data_protocol_data_unit = &self.entity.state.received_data_protocol_data_units[received_index];
                let application_data_unit = &received_data_protocol_data_unit.buffer[..received_data_protocol_data_unit.length];

                if let Some(located_application_data_item) = position.next(&self.entity.state, application_data_unit) {
                    self.delivery = Some(PendingDelivery::Collector {
                        collector_index,
                        received: Some((received_index, position)),
                    });

                    return Some((received_index, located_application_data_item));
                }
            }

            self.entity.payload_delivery_procedure.delivered(&mut self.entity.state, received_index);
            received = None;
        }
    }

    /// CCSDS 734.2-B-1 - E3.11.1 General
    fn received_position(&self, collector_index: usize, received_index: usize) -> Option<ApplicationDataItemPosition> {
        let received = &self.entity.state.received_data_protocol_data_units[received_index];
        let application_data_unit = &received.buffer[..received.length];

        if self.entity.state.data_protocol_data_unit_collectors[collector_index].source_endpoint_identifier().is_none() {
            return None;
        }

        match DelayTolerantPayloadConditioningProtocolDataUnit::decode(application_data_unit) {
            Ok(protocol_data_unit) => Some(ApplicationDataItemPosition::new(application_data_unit, &protocol_data_unit)),
            Err(_) => None,
        }
    }

    /// CCSDS 734.2-B-1 - E3.5 Data PDU Transmission
    fn data_request(&self, outbound_index: usize) -> Result<Option<DelayTolerantPayloadConditioningEntityOutput<'_>>, DelayTolerantPayloadConditioningEntityError> {
        let transmission = match self.entity.data_protocol_data_unit_transmission_procedure.transmit(&self.entity.state, self.entity.transmission_profiles, outbound_index) {
            Ok(transmission) => transmission,
            Err(error) => return Ok(Some(Self::fault(error))),
        };

        let transmission_profile = transmission.transmission_profile;

        match send_request::SendRequest::new(
            self.entity.delay_tolerant_payload_conditioning_endpoint_identifier,
            transmission.destination_endpoint_identifier,
            transmission_profile.report_to_endpoint_identifier,
            transmission_profile.class_of_service,
            transmission_profile.is_singleton_endpoint_identifier,
            transmission_profile.delivery_options,
            transmission.lifetime,
            transmission.data_protocol_data_unit,
        ) {
            Ok(send_request) => Ok(Some(DelayTolerantPayloadConditioningEntityOutput::SendRequest(send_request))),
            Err(error) => Err(DelayTolerantPayloadConditioningEntityError::BundleProtocolServiceError(error)),
        }
    }

    /// CCSDS 734.2-B-1 - E3.10.2 Acknowledgment
    fn acknowledgment_request<'o>(
        &'o mut self,
        source_endpoint_identifier: EndpointIdentifier<'o>,
        header: &DelayTolerantPayloadConditioningProtocolDataUnitHeader,
    ) -> Result<Option<DelayTolerantPayloadConditioningEntityOutput<'o>>, DelayTolerantPayloadConditioningEntityError> {
        let acknowledgment_header = DelayTolerantPayloadConditioningProtocolDataUnitHeader::new(ProtocolDataUnitType::Acknowledgment, header.profile_identifier, header.payload_sequence_number);

        let acknowledgment_protocol_data_unit_length = match acknowledgment_header.encode(&mut self.acknowledgment_protocol_data_unit) {
            Ok(length) => length,
            Err(error) => return Ok(Some(Self::fault(DelayTolerantPayloadConditioningProcedureError::DelayTolerantPayloadConditioningProtocolDataUnitError(error)))),
        };

        match send_request::SendRequest::new(
            self.entity.delay_tolerant_payload_conditioning_endpoint_identifier,
            source_endpoint_identifier,
            EndpointIdentifier::null(),
            self.entity.acknowledgment_transmission_parameters.class_of_service,
            true,
            DeliveryOptions::default(),
            self.entity.acknowledgment_transmission_parameters.lifetime,
            &self.acknowledgment_protocol_data_unit[..acknowledgment_protocol_data_unit_length],
        ) {
            Ok(send_request) => Ok(Some(DelayTolerantPayloadConditioningEntityOutput::SendRequest(send_request))),
            Err(error) => Err(DelayTolerantPayloadConditioningEntityError::BundleProtocolServiceError(error)),
        }
    }
}

impl<'e, 's, 'a, EntityClock, Elision> DelayTolerantPayloadConditioningEntityOutputs<'e, 's, 'a, EntityClock, Elision> {
    /// CCSDS 734.2-B-1 - E3.4 Payload Completion
    fn completed(&mut self, result: Result<Option<usize>, DelayTolerantPayloadConditioningProcedureError>) {
        match result {
            Ok(outbound_index) => self.outbound_index = outbound_index,
            Err(error) => self.procedure_error = Some(error),
        }
    }

    /// CCSDS 734.2-B-1 - E3.5 Data PDU Transmission
    fn transmitted(&mut self, outbound_index: usize) -> Result<(), DelayTolerantPayloadConditioningProcedureError> {
        self.entity.data_protocol_data_unit_transmission_procedure.transmitted(&mut self.entity.state, self.entity.transmission_profiles, outbound_index, self.now)
    }

    /// CCSDS 734.2-B-1 - E2.1.5.4 Item.indication
    fn item_indication<'o>(application_data_unit: &'o [u8], source_endpoint_identifier: EndpointIdentifier<'o>, located_application_data_item: LocatedApplicationDataItem) -> DelayTolerantPayloadConditioningEntityOutput<'o> {
        let application_data_item = &application_data_unit[located_application_data_item.application_data_item];
        let item_indication = ItemIndication::new(application_data_item, located_application_data_item.topic_identifier, source_endpoint_identifier);

        DelayTolerantPayloadConditioningEntityOutput::ItemIndication(UserApplicationIndication::new(located_application_data_item.user_application, item_indication))
    }

    /// CCSDS 734.2-B-1 - E2.1.5.5 Fault.indication
    fn fault(error: DelayTolerantPayloadConditioningProcedureError) -> DelayTolerantPayloadConditioningEntityOutput<'static> {
        DelayTolerantPayloadConditioningEntityOutput::FaultIndication(FaultIndication::new(FaultExpression::ProcedureError(error)))
    }
}

impl<'e, 's, 'a, EntityClock, Elision> Drop for DelayTolerantPayloadConditioningEntityOutputs<'e, 's, 'a, EntityClock, Elision> {
    /// CCSDS 734.2-B-1 - E3.5 Data PDU Transmission
    fn drop(&mut self) {
        for outbound_index in [self.transmitted_outbound_index.take(), self.outbound_index.take()].into_iter().flatten() {
            let _ = self.transmitted(outbound_index);
        }
    }
}

#[cfg(test)]
pub(crate) mod test {
    use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
    use crate::function::delay_tolerant_payload_conditioning::test::OPTIMIZATION;
    use crate::function::delay_tolerant_payload_conditioning::test::TRANSPORT;
    use crate::function::delay_tolerant_payload_conditioning::test::TestElisionFunction;
    use crate::function::delay_tolerant_payload_conditioning::test::UNCONDITIONED;
    use crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state;
    use crate::function::delay_tolerant_payload_conditioning::test::endpoint_identifier;
    use crate::function::delay_tolerant_payload_conditioning::test::transmission_profiles;
    use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
    use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;
    use crate::service::bundle_protocol_agent::Clock;
    use crate::service::bundle_protocol_service::ClassOfService;
    use crate::service::bundle_protocol_service::HeaderInformation;
    use crate::service::bundle_protocol_service::bundle_delivery_indication::BundleDeliveryIndication;
    use crate::service::bundle_protocol_service::send_request;
    use crate::service::delay_tolerant_payload_conditioning_entity::AcknowledgmentTransmissionParameters;
    use crate::service::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntityOutput;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntity;
    use crate::service::delay_tolerant_payload_conditioning_entity::delay_tolerant_payload_conditioning_entity::DelayTolerantPayloadConditioningEntityOutputs;
    use crate::service::delay_tolerant_payload_conditioning_service::FaultExpression;
    use crate::service::delay_tolerant_payload_conditioning_service::UserApplicationIndication;
    use crate::service::delay_tolerant_payload_conditioning_service::fault_indication::FaultIndication;
    use crate::service::delay_tolerant_payload_conditioning_service::item_indication::ItemIndication;
    use crate::service::delay_tolerant_payload_conditioning_service::register_request::RegisterRequest;
    use crate::service::delay_tolerant_payload_conditioning_service::send_request::SendRequest;
    use crate::service::delay_tolerant_payload_conditioning_service::unregister_request::UnregisterRequest;

    const CAPACITY: usize = 8;

    pub(crate) struct TestClock {
        pub(crate) seconds: u64,
    }

    impl Clock for TestClock {
        fn now(&self) -> DelayTolerantNetworkingTime {
            DelayTolerantNetworkingTime::new(self.seconds, 0).unwrap()
        }
    }

    pub(crate) struct Recorder {
        pub(crate) bundle_protocol: BundleProtocolRecorder,
        pub(crate) user: UserRecorder,
    }

    impl Recorder {
        pub(crate) fn new() -> Self {
            Self {
                bundle_protocol: BundleProtocolRecorder::new(),
                user: UserRecorder::new(),
            }
        }
    }

    pub(crate) fn drain(mut outputs: DelayTolerantPayloadConditioningEntityOutputs<'_, '_, '_, TestClock, TestElisionFunction>, recorder: &mut Recorder) {
        while let Some(output) = outputs.poll().unwrap() {
            match output {
                DelayTolerantPayloadConditioningEntityOutput::SendRequest(send_request) => recorder.bundle_protocol.record(&send_request),
                DelayTolerantPayloadConditioningEntityOutput::ItemIndication(user_application_indication) => recorder.user.record(&user_application_indication),
                DelayTolerantPayloadConditioningEntityOutput::FaultIndication(fault_indication) => recorder.user.fault = Some(fault_indication.fault_expression),
            }
        }
    }

    pub(crate) struct BundleProtocolRecorder {
        pub(crate) destinations: [[u8; 16]; CAPACITY],
        pub(crate) destination_lengths: [usize; CAPACITY],
        pub(crate) application_data_units: [[u8; 128]; CAPACITY],
        pub(crate) application_data_unit_lengths: [usize; CAPACITY],
        pub(crate) lifetimes: [u64; CAPACITY],
        pub(crate) count: usize,
    }

    impl BundleProtocolRecorder {
        pub(crate) fn new() -> Self {
            Self {
                destinations: [[0; 16]; CAPACITY],
                destination_lengths: [0; CAPACITY],
                application_data_units: [[0; 128]; CAPACITY],
                application_data_unit_lengths: [0; CAPACITY],
                lifetimes: [0; CAPACITY],
                count: 0,
            }
        }

        pub(crate) fn application_data_unit(&self, index: usize) -> &[u8] {
            &self.application_data_units[index][..self.application_data_unit_lengths[index]]
        }

        pub(crate) fn destination(&self, index: usize) -> &[u8] {
            &self.destinations[index][..self.destination_lengths[index]]
        }

        pub(crate) fn record(&mut self, send_request: &send_request::SendRequest<'_, &[u8]>) {
            let destination_length = send_request.destination_communications_endpoint_identifier.encode(&mut self.destinations[self.count]).unwrap();
            let application_data_unit_length = send_request.application_data_unit.len();

            self.destination_lengths[self.count] = destination_length;
            self.application_data_units[self.count][..application_data_unit_length].copy_from_slice(send_request.application_data_unit);
            self.application_data_unit_lengths[self.count] = application_data_unit_length;
            self.lifetimes[self.count] = send_request.lifetime;
            self.count += 1;
        }
    }

    pub(crate) struct UserRecorder {
        pub(crate) user_applications: [u64; CAPACITY],
        pub(crate) topic_identifiers: [u64; CAPACITY],
        pub(crate) items: [[u8; 16]; CAPACITY],
        pub(crate) item_lengths: [usize; CAPACITY],
        pub(crate) count: usize,
        pub(crate) fault: Option<FaultExpression>,
    }

    impl UserRecorder {
        pub(crate) fn new() -> Self {
            Self {
                user_applications: [0; CAPACITY],
                topic_identifiers: [0; CAPACITY],
                items: [[0; 16]; CAPACITY],
                item_lengths: [0; CAPACITY],
                count: 0,
                fault: None,
            }
        }

        pub(crate) fn item(&self, index: usize) -> &[u8] {
            &self.items[index][..self.item_lengths[index]]
        }

        pub(crate) fn record(&mut self, user_application_indication: &UserApplicationIndication<ItemIndication<'_, &[u8]>>) {
            let item = user_application_indication.indication.application_data_item;

            self.user_applications[self.count] = user_application_indication.user_application;
            self.topic_identifiers[self.count] = user_application_indication.indication.topic_identifier;
            self.items[self.count][..item.len()].copy_from_slice(item);
            self.item_lengths[self.count] = item.len();
            self.count += 1;
        }
    }

    pub(crate) const ACKNOWLEDGMENT_TRANSMISSION_PARAMETERS: AcknowledgmentTransmissionParameters = AcknowledgmentTransmissionParameters {
        lifetime: 60,
        class_of_service: ClassOfService::Normal,
    };

    macro_rules! entity {
        ($entity:ident, $recorder:ident, $scheme_specific_part:expr, $transmission_profiles:expr) => {
            delay_tolerant_payload_conditioning_state!(state);

            let mut $entity = DelayTolerantPayloadConditioningEntity::new(
                endpoint_identifier($scheme_specific_part),
                $transmission_profiles,
                ACKNOWLEDGMENT_TRANSMISSION_PARAMETERS,
                state,
                TestClock { seconds: 10 },
                TestElisionFunction { invocations: 0 },
            );
            let mut $recorder = Recorder::new();
        };
    }

    pub(crate) fn bundle_delivery_indication<'a>(source: &'static [u8], time_of_delivery: u64, application_data_unit: &'a [u8]) -> BundleDeliveryIndication<'a, &'a [u8]> {
        let header_information = HeaderInformation {
            source_endpoint_identifier: endpoint_identifier(source),
            destination_endpoint_identifier: endpoint_identifier(b"2.1"),
            creation_timestamp: CreationTimestamp::new(time_of_delivery, 0),
            remaining_time_to_live: 50,
            time_of_delivery: DelayTolerantNetworkingTime::new(time_of_delivery, 0).unwrap(),
            application_data_unit_is_an_administrative_record: false,
            acknowledgement_by_application_is_requested: false,
        };

        BundleDeliveryIndication::new(header_information, application_data_unit)
    }

    #[test]
    fn indicates_a_fault_for_a_conflicting_registration() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, _recorder, b"1.1", &transmission_profiles);

        entity.register_request(RegisterRequest::new(1, 7, None)).unwrap();

        assert_eq!(
            entity.register_request(RegisterRequest::new(2, 7, None)),
            Err(FaultIndication::new(FaultExpression::ProcedureError(DelayTolerantPayloadConditioningProcedureError::TopicRegisteredToAnotherUserApplication)))
        );
    }

    #[test]
    fn indicates_a_fault_for_an_unknown_transmission_profile() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, recorder, b"1.1", &transmission_profiles);

        drain(entity.send_request(SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), 9)), &mut recorder);

        assert_eq!(recorder.user.fault, Some(FaultExpression::ProcedureError(DelayTolerantPayloadConditioningProcedureError::UnknownTransmissionProfile)));
        assert_eq!(recorder.bundle_protocol.count, 0);
    }

    #[test]
    fn transmits_an_unconditioned_application_data_item() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, recorder, b"1.1", &transmission_profiles);

        drain(entity.send_request(SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), UNCONDITIONED)), &mut recorder);

        assert_eq!(recorder.bundle_protocol.count, 1);
        assert_eq!(recorder.bundle_protocol.destination(0), b"ipn:2.1");
        assert_eq!(recorder.bundle_protocol.application_data_unit(0), &[0b0000_0000, UNCONDITIONED as u8, 0, 7, 1, 1, b'a']);
        assert_eq!(recorder.bundle_protocol.lifetimes[0], 100);
        assert!(entity.state.outbound_data_protocol_data_units.iter().all(|outbound| !outbound.in_use));
    }

    #[test]
    fn aggregates_until_the_aggregation_deadline() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, recorder, b"1.1", &transmission_profiles);

        drain(entity.send_request(SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), OPTIMIZATION)), &mut recorder);
        drain(entity.send_request(SendRequest::new(b"b", 7, endpoint_identifier(b"2.1"), OPTIMIZATION)), &mut recorder);
        drain(entity.expire_timers(), &mut recorder);

        assert_eq!(recorder.bundle_protocol.count, 0);

        entity.clock.seconds = 20;

        drain(entity.expire_timers(), &mut recorder);

        assert_eq!(recorder.bundle_protocol.count, 1);
        assert_eq!(recorder.bundle_protocol.application_data_unit(0), &[0b0000_0000, OPTIMIZATION as u8, 0, 7, 2, 1, b'a', 1, b'b']);

        drain(entity.expire_timers(), &mut recorder);

        assert_eq!(recorder.bundle_protocol.count, 1);
    }

    #[test]
    fn retransmits_until_the_retransmission_limit() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, recorder, b"1.1", &transmission_profiles);

        drain(entity.send_request(SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), TRANSPORT)), &mut recorder);

        for (seconds, count, lifetime) in [(35, 2, 75), (60, 3, 50), (85, 4, 25)] {
            entity.clock.seconds = seconds;

            drain(entity.expire_timers(), &mut recorder);

            assert_eq!(recorder.bundle_protocol.count, count);
            assert_eq!(recorder.bundle_protocol.lifetimes[count - 1], lifetime);
        }

        entity.clock.seconds = 110;

        drain(entity.expire_timers(), &mut recorder);

        assert_eq!(recorder.bundle_protocol.count, 4);
        assert!(entity.state.outbound_data_protocol_data_units.iter().all(|outbound| !outbound.in_use));
    }

    #[test]
    fn delivers_unacknowledged_items_to_the_registered_user_application() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, recorder, b"2.1", &transmission_profiles);

        entity.register_request(RegisterRequest::new(5, 7, None)).unwrap();
        drain(entity.bundle_delivery_indication(bundle_delivery_indication(b"1.1", 10, &[0b0000_0000, UNCONDITIONED as u8, 0, 7, 1, 1, b'a', 8, 1, 1, b'b'])), &mut recorder);

        assert_eq!(recorder.user.count, 1);
        assert_eq!(recorder.user.user_applications[0], 5);
        assert_eq!(recorder.user.item(0), b"a");
        assert_eq!(recorder.bundle_protocol.count, 0);
    }

    #[test]
    fn delivers_transport_payloads_in_transmission_order() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, recorder, b"2.1", &transmission_profiles);

        entity.register_request(RegisterRequest::new(5, 7, None)).unwrap();
        drain(entity.bundle_delivery_indication(bundle_delivery_indication(b"1.1", 10, &[0b0000_0000, TRANSPORT as u8, 2, 7, 1, 1, b'b'])), &mut recorder);

        assert_eq!(recorder.user.count, 0);
        assert_eq!(recorder.bundle_protocol.count, 1);
        assert_eq!(recorder.bundle_protocol.application_data_unit(0), &[0b0000_0001, TRANSPORT as u8, 2]);
        assert_eq!(recorder.bundle_protocol.destination(0), b"ipn:1.1");

        drain(entity.bundle_delivery_indication(bundle_delivery_indication(b"1.1", 10, &[0b0000_0000, TRANSPORT as u8, 1, 7, 1, 1, b'a'])), &mut recorder);

        assert_eq!(recorder.user.count, 2);
        assert_eq!(recorder.user.item(0), b"a");
        assert_eq!(recorder.user.item(1), b"b");

        drain(entity.bundle_delivery_indication(bundle_delivery_indication(b"1.1", 10, &[0b0000_0000, TRANSPORT as u8, 1, 7, 1, 1, b'a'])), &mut recorder);

        assert_eq!(recorder.user.count, 2);
        assert_eq!(recorder.bundle_protocol.count, 3);
    }

    #[test]
    fn delivers_past_expired_placeholders() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, recorder, b"2.1", &transmission_profiles);

        entity.register_request(RegisterRequest::new(5, 7, None)).unwrap();
        drain(entity.bundle_delivery_indication(bundle_delivery_indication(b"1.1", 10, &[0b0000_0000, TRANSPORT as u8, 2, 7, 1, 1, b'b'])), &mut recorder);

        entity.clock.seconds = 58;

        drain(entity.expire_timers(), &mut recorder);

        assert_eq!(recorder.user.count, 0);

        entity.clock.seconds = 59;

        drain(entity.expire_timers(), &mut recorder);

        assert_eq!(recorder.user.count, 1);
        assert_eq!(recorder.user.item(0), b"b");
    }

    #[test]
    fn discards_ill_formed_and_inappropriate_protocol_data_units() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, recorder, b"2.1", &transmission_profiles);

        drain(entity.bundle_delivery_indication(bundle_delivery_indication(b"1.1", 10, &[0b0100_0000, TRANSPORT as u8, 1, 7, 1, 1, b'a'])), &mut recorder);
        drain(entity.bundle_delivery_indication(bundle_delivery_indication(b"1.1", 10, &[0b0000_0001, TRANSPORT as u8, 1])), &mut recorder);

        assert_eq!(recorder.user.count, 0);
        assert_eq!(recorder.user.fault, None);
        assert_eq!(recorder.bundle_protocol.count, 0);
    }

    #[test]
    fn stops_delivery_after_unregistration() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, recorder, b"2.1", &transmission_profiles);

        entity.register_request(RegisterRequest::new(5, 7, None)).unwrap();
        entity.unregister_request(UnregisterRequest::new(7));
        drain(entity.bundle_delivery_indication(bundle_delivery_indication(b"1.1", 10, &[0b0000_0000, UNCONDITIONED as u8, 0, 7, 1, 1, b'a'])), &mut recorder);

        assert_eq!(recorder.user.count, 0);
    }

    #[test]
    fn returns_the_acknowledgment_before_the_items() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, _recorder, b"2.1", &transmission_profiles);

        entity.register_request(RegisterRequest::new(5, 7, None)).unwrap();

        let mut outputs = entity.bundle_delivery_indication(bundle_delivery_indication(b"1.1", 10, &[0b0000_0000, TRANSPORT as u8, 1, 7, 2, 1, b'a', 2, b'b', b'c']));

        assert!(matches!(outputs.poll(), Ok(Some(DelayTolerantPayloadConditioningEntityOutput::SendRequest(_)))));

        for application_data_item in [&b"a"[..], b"bc"] {
            match outputs.poll() {
                Ok(Some(DelayTolerantPayloadConditioningEntityOutput::ItemIndication(user_application_indication))) => {
                    assert_eq!(user_application_indication.user_application, 5);
                    assert_eq!(user_application_indication.indication, ItemIndication::new(application_data_item, 7, endpoint_identifier(b"1.1")));
                },
                output => panic!("{output:?}"),
            }
        }

        assert_eq!(outputs.poll(), Ok(None));
        assert_eq!(outputs.poll(), Ok(None));
    }

    #[test]
    fn concludes_a_transmission_not_polled() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, _recorder, b"1.1", &transmission_profiles);

        drop(entity.send_request(SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), UNCONDITIONED)));

        assert!(entity.state.outbound_data_protocol_data_units.iter().all(|outbound| !outbound.in_use));
    }

    #[test]
    fn reports_next_expiration() {
        let transmission_profiles = transmission_profiles();

        entity!(entity, recorder, b"1.1", &transmission_profiles);

        assert_eq!(entity.next_expiration(), None);

        drain(entity.send_request(SendRequest::new(b"a", 7, endpoint_identifier(b"2.1"), OPTIMIZATION)), &mut recorder);

        assert_eq!(entity.next_expiration(), Some(DelayTolerantNetworkingTime::new(20, 0).unwrap()));

        drain(entity.send_request(SendRequest::new(b"b", 7, endpoint_identifier(b"2.1"), TRANSPORT)), &mut recorder);

        assert_eq!(entity.next_expiration(), Some(DelayTolerantNetworkingTime::new(20, 0).unwrap()));

        entity.clock.seconds = 20;

        drain(entity.expire_timers(), &mut recorder);

        assert_eq!(entity.next_expiration(), Some(DelayTolerantNetworkingTime::new(30, 0).unwrap()));

        entity.state.payload_aggregators[0].in_use = false;

        assert_eq!(entity.next_expiration(), Some(DelayTolerantNetworkingTime::new(35, 0).unwrap()));

        entity.state.received_data_protocol_data_units[0].placeholder_expiration_time = Some(25);
        entity.state.received_data_protocol_data_units[0].in_use = true;

        assert_eq!(entity.next_expiration(), Some(DelayTolerantNetworkingTime::new(25, 0).unwrap()));
    }
}
