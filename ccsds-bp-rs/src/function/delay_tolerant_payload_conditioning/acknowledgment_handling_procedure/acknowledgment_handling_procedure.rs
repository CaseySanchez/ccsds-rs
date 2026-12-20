use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
use crate::function::delay_tolerant_payload_conditioning::TransmissionProfile;
use crate::function::delay_tolerant_payload_conditioning::delay_tolerant_payload_conditioning_state::delay_tolerant_payload_conditioning_state::DelayTolerantPayloadConditioningState;
use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit_header::DelayTolerantPayloadConditioningProtocolDataUnitHeader;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;

/// CCSDS 734.2-B-1 - E3.9 Acknowledgment Handling
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AcknowledgmentHandlingProcedure;

impl AcknowledgmentHandlingProcedure {
    /// CCSDS 734.2-B-1 - E3.9 Acknowledgment Handling
    pub fn new() -> Self {
        Self
    }

    /// CCSDS 734.2-B-1 - E3.9 Acknowledgment Handling
    pub fn handle(
        &self,
        state: &mut DelayTolerantPayloadConditioningState<'_>,
        transmission_profiles: &[TransmissionProfile<'_>],
        source_endpoint_identifier: &EndpointIdentifier<'_>,
        header: &DelayTolerantPayloadConditioningProtocolDataUnitHeader,
    ) -> Result<(), DelayTolerantPayloadConditioningProcedureError> {
        let profile_index = match transmission_profiles.iter().position(|transmission_profile| transmission_profile.profile_identifier == header.profile_identifier) {
            Some(profile_index) => profile_index,
            None => return Err(DelayTolerantPayloadConditioningProcedureError::InappropriateAcknowledgment),
        };

        let payload_aggregator_index = match state.payload_aggregator_index(source_endpoint_identifier, profile_index) {
            Some(payload_aggregator_index) => payload_aggregator_index,
            None => return Err(DelayTolerantPayloadConditioningProcedureError::InappropriateAcknowledgment),
        };

        match state.outbound_data_protocol_data_units.iter_mut().find(|outbound| {
            outbound.in_use && outbound.transmission_count > 0 && outbound.payload_aggregator_index == payload_aggregator_index && outbound.payload_sequence_number == header.payload_sequence_number
        }) {
            Some(outbound) => {
                outbound.in_use = false;

                Ok(())
            },
            None => Err(DelayTolerantPayloadConditioningProcedureError::InappropriateAcknowledgment),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;
    use crate::function::delay_tolerant_payload_conditioning::acknowledgment_handling_procedure::acknowledgment_handling_procedure::AcknowledgmentHandlingProcedure;
    use crate::function::delay_tolerant_payload_conditioning::test::TRANSPORT;
    use crate::function::delay_tolerant_payload_conditioning::test::delay_tolerant_payload_conditioning_state;
    use crate::function::delay_tolerant_payload_conditioning::test::endpoint_identifier;
    use crate::function::delay_tolerant_payload_conditioning::test::transmission_profiles;
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::ProtocolDataUnitType;
    use crate::protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit::delay_tolerant_payload_conditioning_protocol_data_unit_header::DelayTolerantPayloadConditioningProtocolDataUnitHeader;

    macro_rules! outbound {
        ($state:ident) => {
            let length = endpoint_identifier(b"2.1").encode($state.payload_aggregators[1].destination_endpoint_identifier_buffer).unwrap();

            $state.payload_aggregators[1].destination_endpoint_identifier_length = length;
            $state.payload_aggregators[1].profile_index = 0;
            $state.payload_aggregators[1].in_use = true;
            $state.outbound_data_protocol_data_units[2].payload_aggregator_index = 1;
            $state.outbound_data_protocol_data_units[2].payload_sequence_number = 4;
            $state.outbound_data_protocol_data_units[2].transmission_count = 1;
            $state.outbound_data_protocol_data_units[2].in_use = true;
        };
    }

    #[test]
    fn discards_the_acknowledged_data_protocol_data_unit() {
        delay_tolerant_payload_conditioning_state!(state);
        outbound!(state);

        let header = DelayTolerantPayloadConditioningProtocolDataUnitHeader::new(ProtocolDataUnitType::Acknowledgment, TRANSPORT, 4);

        assert_eq!(AcknowledgmentHandlingProcedure::new().handle(&mut state, &transmission_profiles(), &endpoint_identifier(b"2.1"), &header), Ok(()));
        assert!(!state.outbound_data_protocol_data_units[2].in_use);
    }

    #[test]
    fn rejects_an_inappropriate_acknowledgment() {
        delay_tolerant_payload_conditioning_state!(state);
        outbound!(state);

        let procedure = AcknowledgmentHandlingProcedure::new();
        let transmission_profiles = transmission_profiles();
        let inappropriate = DelayTolerantPayloadConditioningProcedureError::InappropriateAcknowledgment;

        assert_eq!(
            procedure.handle(&mut state, &transmission_profiles, &endpoint_identifier(b"2.1"), &DelayTolerantPayloadConditioningProtocolDataUnitHeader::new(ProtocolDataUnitType::Acknowledgment, TRANSPORT, 5)),
            Err(inappropriate)
        );
        assert_eq!(
            procedure.handle(&mut state, &transmission_profiles, &endpoint_identifier(b"3.1"), &DelayTolerantPayloadConditioningProtocolDataUnitHeader::new(ProtocolDataUnitType::Acknowledgment, TRANSPORT, 4)),
            Err(inappropriate)
        );
        assert_eq!(
            procedure.handle(&mut state, &transmission_profiles, &endpoint_identifier(b"2.1"), &DelayTolerantPayloadConditioningProtocolDataUnitHeader::new(ProtocolDataUnitType::Acknowledgment, 9, 4)),
            Err(inappropriate)
        );
        assert!(state.outbound_data_protocol_data_units[2].in_use);
    }
}
