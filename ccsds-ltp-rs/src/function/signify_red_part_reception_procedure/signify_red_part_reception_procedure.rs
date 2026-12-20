use crate::function::ClientServiceData;
use crate::function::EngineIndication;
use crate::function::IndicationOutbox;
use crate::function::ProcedureError;
use crate::function::engine_state::engine_state::EngineState;

/// RFC 5326 - 6.9 Signify Red-Part Reception
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SignifyRedPartReceptionProcedure;

impl SignifyRedPartReceptionProcedure {
    /// RFC 5326 - 6.9 Signify Red-Part Reception
    pub fn new() -> Self {
        Self
    }

    /// RFC 5326 - 6.9 Signify Red-Part Reception
    pub fn signify<Address: Copy>(&self, engine_state: &mut EngineState<'_, Address>, reception_session_index: usize, outbox: &mut IndicationOutbox<'_>) -> Result<(), ProcedureError> {
        let reception_session = &mut engine_state.reception_sessions[reception_session_index];
        let red_part_received = reception_session.is_red_part_received();

        let state = match reception_session.state.as_mut() {
            Some(state) => state,
            None => return Err(ProcedureError::UnknownSession),
        };

        let red_part_length = match state.red_part_length {
            Some(red_part_length) => red_part_length,
            None => return Ok(()),
        };

        if state.red_part_delivered || state.cancellation.is_some() || !red_part_received {
            return Ok(());
        }

        state.red_part_delivered = true;

        outbox.push(EngineIndication::RedPartReception {
            session_identifier: state.session_identifier,
            client_service_data: ClientServiceData {
                session_index: reception_session_index,
                client_service_identifier: state.client_service_identifier,
                length: red_part_length as usize,
            },
            end_of_block: state.block_length == Some(red_part_length),
            source_ltp_engine_identifier: state.session_identifier.session_originator,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::function::EngineIndication;
    use crate::function::reception_session::ReceptionSessionState;
    use crate::function::scope_list::Scope;
    use crate::function::signify_red_part_reception_procedure::signify_red_part_reception_procedure::SignifyRedPartReceptionProcedure;
    use crate::function::test::client_service_data;
    use crate::function::test::test_engine_state;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

    #[test]
    fn signifies_red_part_reception_once() {
        test_engine_state!(engine_state, outbox);

        let session_identifier = SessionIdentifier::new(2, 1);
        let procedure = SignifyRedPartReceptionProcedure::new();

        engine_state.reception_sessions[0].state = Some(ReceptionSessionState {
            session_identifier,
            client_service_identifier: 1,
            underlying_communication_protocols_address: None,
            red_part_length: Some(4),
            block_length: Some(4),
            highest_red_part_offset: Some(2),
            lowest_green_part_offset: None,
            last_primary_reception_report_upper_bound: None,
            next_report_serial_number: 1,
            reception_reports_issued: 0,
            red_part_delivered: false,
            cancellation: None,
        });
        engine_state.reception_sessions[0].received_scopes.insert(Scope::new(0, 2)).unwrap();

        assert_eq!(procedure.signify(&mut engine_state, 0, &mut outbox), Ok(()));
        assert_eq!(outbox.length, 0);

        engine_state.reception_sessions[0].received_scopes.insert(Scope::new(2, 4)).unwrap();

        assert_eq!(procedure.signify(&mut engine_state, 0, &mut outbox), Ok(()));
        assert_eq!(procedure.signify(&mut engine_state, 0, &mut outbox), Ok(()));
        assert!(outbox.iter().eq([EngineIndication::RedPartReception {
            session_identifier,
            client_service_data: client_service_data(4),
            end_of_block: true,
            source_ltp_engine_identifier: 2,
        }]));
    }
}
