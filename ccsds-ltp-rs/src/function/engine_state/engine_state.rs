use crate::function::engine_state::EngineStateError;
use crate::function::engine_state::QueueEntry;
use crate::function::engine_state::QueuedSegment;
use crate::function::engine_state::RemoteEngineState;
use crate::function::reception_session::reception_session::ReceptionSession;
use crate::function::transmission_session::transmission_session::TransmissionSession;
use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

/// RFC 5326 - 6 Internal Procedures
#[derive(Debug)]
pub struct EngineState<'s, Address> {
    pub transmission_sessions: &'s mut [TransmissionSession<'s>],
    pub reception_sessions: &'s mut [ReceptionSession<'s, Address>],
    pub queue: &'s mut [Option<QueueEntry<Address>>],
    pub remote_engines: &'s mut [Option<RemoteEngineState>],
    pub next_session_number: u64,
    pub next_sequence_number: u64,
}

impl<'s, Address: Copy> EngineState<'s, Address> {
    /// RFC 5326 - 6 Internal Procedures
    pub fn new(
        transmission_sessions: &'s mut [TransmissionSession<'s>],
        reception_sessions: &'s mut [ReceptionSession<'s, Address>],
        queue: &'s mut [Option<QueueEntry<Address>>],
        remote_engines: &'s mut [Option<RemoteEngineState>],
    ) -> Self {
        Self {
            transmission_sessions,
            reception_sessions,
            queue,
            remote_engines,
            next_session_number: 1,
            next_sequence_number: 0,
        }
    }

    /// RFC 5326 - 6.1 Start Transmission
    pub fn remote_engine_state(&self, remote_engine_identifier: u64) -> RemoteEngineState {
        match self.remote_engines.iter().flatten().find(|remote_engine| remote_engine.remote_engine_identifier == remote_engine_identifier) {
            Some(remote_engine) => *remote_engine,
            None => RemoteEngineState {
                remote_engine_identifier,
                transmission_started: false,
                reception_started: true,
            },
        }
    }

    /// RFC 5326 - 6.1 Start Transmission
    pub fn set_remote_engine_state(&mut self, remote_engine_state: RemoteEngineState) -> Result<(), EngineStateError> {
        if let Some(remote_engine) = self.remote_engines.iter_mut().flatten().find(|remote_engine| remote_engine.remote_engine_identifier == remote_engine_state.remote_engine_identifier) {
            *remote_engine = remote_engine_state;

            return Ok(());
        }

        match self.remote_engines.iter_mut().find(|remote_engine| remote_engine.is_none()) {
            Some(remote_engine) => {
                *remote_engine = Some(remote_engine_state);

                Ok(())
            },
            None => Err(EngineStateError::RemoteEnginePoolFull),
        }
    }

    /// RFC 5326 - 4.1 Transmission Request
    pub fn enqueue(&mut self, remote_engine_identifier: Option<u64>, underlying_communication_protocols_address: Address, queued_segment: QueuedSegment) -> Result<(), EngineStateError> {
        let sequence_number = self.next_sequence_number;

        match self.queue.iter_mut().find(|queue_entry| queue_entry.is_none()) {
            Some(queue_entry) => {
                *queue_entry = Some(QueueEntry {
                    sequence_number,
                    remote_engine_identifier,
                    underlying_communication_protocols_address,
                    queued_segment,
                });
                self.next_sequence_number = sequence_number.wrapping_add(1);

                Ok(())
            },
            None => Err(EngineStateError::QueueFull),
        }
    }

    /// RFC 5326 - 6.1 Start Transmission
    pub fn next_queue_entry_index(&self) -> Option<usize> {
        let mut next: Option<(usize, u64)> = None;

        for (index, queue_entry) in self.queue.iter().enumerate() {
            if let Some(queue_entry) = queue_entry {
                let transmission_started = match queue_entry.remote_engine_identifier {
                    Some(remote_engine_identifier) => self.remote_engine_state(remote_engine_identifier).transmission_started,
                    None => true,
                };

                if transmission_started && next.is_none_or(|(_, sequence_number)| queue_entry.sequence_number < sequence_number) {
                    next = Some((index, queue_entry.sequence_number));
                }
            }
        }

        next.map(|(index, _)| index)
    }

    /// RFC 5326 - 6.19 Cancel Session
    pub fn remove_queued_segments_of_transmission_session(&mut self, session_number: u64) {
        for queue_entry in self.queue.iter_mut() {
            let matches = match queue_entry {
                Some(QueueEntry {
                    queued_segment: QueuedSegment::DataSegment { session_number: queued_session_number, .. } | QueuedSegment::CheckpointRetransmission { session_number: queued_session_number, .. },
                    ..
                }) => *queued_session_number == session_number,
                _ => false,
            };

            if matches {
                *queue_entry = None;
            }
        }
    }

    /// RFC 5326 - 6.19 Cancel Session
    pub fn remove_queued_segments_of_reception_session(&mut self, session_identifier: SessionIdentifier) {
        for queue_entry in self.queue.iter_mut() {
            let matches = match queue_entry {
                Some(QueueEntry {
                    queued_segment: QueuedSegment::ReportSegment { session_identifier: queued_session_identifier, .. },
                    ..
                }) => *queued_session_identifier == session_identifier,
                _ => false,
            };

            if matches {
                *queue_entry = None;
            }
        }
    }

    /// RFC 5326 - 6.20 Close Session
    pub fn transmission_session_index(&self, session_number: u64) -> Option<usize> {
        self.transmission_sessions
            .iter()
            .position(|transmission_session| matches!(transmission_session.state, Some(state) if state.session_identifier.session_number == session_number))
    }

    /// RFC 5326 - 6.20 Close Session
    pub fn reception_session_index(&self, session_identifier: SessionIdentifier) -> Option<usize> {
        self.reception_sessions
            .iter()
            .position(|reception_session| matches!(reception_session.state, Some(state) if state.session_identifier == session_identifier))
    }
}

#[cfg(test)]
mod test {
    use crate::function::engine_state::EngineStateError;
    use crate::function::engine_state::QueuedSegment;
    use crate::function::engine_state::RemoteEngineState;
    use crate::function::engine_state::engine_state::EngineState;
    use crate::function::scope_list::Scope;
    use crate::protocol_data_unit::segment::segment_header::SegmentTypeCode;
    use crate::protocol_data_unit::segment::segment_header::session_identifier::SessionIdentifier;

    #[test]
    fn dequeues_in_order_only_to_started_remote_engines() {
        let mut queue = [None; 3];
        let mut remote_engines = [None; 1];
        let mut engine_state: EngineState<'_, u16> = EngineState::new(&mut [], &mut [], &mut queue, &mut remote_engines);
        let data_segment = QueuedSegment::DataSegment {
            session_number: 1,
            scope: Scope::new(0, 1),
            final_segment_type_code: SegmentTypeCode::GreenDataEndOfBlock,
            checkpoint_serial_number: None,
            report_serial_number: None,
        };

        let report_acknowledgment_segment = QueuedSegment::ReportAcknowledgmentSegment {
            session_identifier: SessionIdentifier::new(2, 1),
            report_serial_number: 1,
        };

        assert_eq!(engine_state.enqueue(Some(2), 1113, data_segment), Ok(()));
        assert_eq!(engine_state.enqueue(None, 1113, report_acknowledgment_segment), Ok(()));
        assert_eq!(engine_state.next_queue_entry_index(), Some(1));

        engine_state.queue[1] = None;

        assert_eq!(engine_state.next_queue_entry_index(), None);
        assert_eq!(
            engine_state.set_remote_engine_state(RemoteEngineState {
                remote_engine_identifier: 2,
                transmission_started: true,
                reception_started: true,
            }),
            Ok(())
        );
        assert_eq!(engine_state.next_queue_entry_index(), Some(0));
        assert_eq!(
            engine_state.set_remote_engine_state(RemoteEngineState {
                remote_engine_identifier: 3,
                transmission_started: true,
                reception_started: true,
            }),
            Err(EngineStateError::RemoteEnginePoolFull)
        );

        engine_state.remove_queued_segments_of_transmission_session(1);

        assert_eq!(engine_state.next_queue_entry_index(), None);
    }

    #[test]
    fn rejects_a_full_queue() {
        let mut queue = [None; 1];
        let mut engine_state: EngineState<'_, u16> = EngineState::new(&mut [], &mut [], &mut queue, &mut []);
        let queued_segment = QueuedSegment::CancelAcknowledgmentSegment {
            session_identifier: SessionIdentifier::new(2, 1),
            segment_type_code: SegmentTypeCode::CancelAcknowledgmentSegmentToBlockSender,
        };

        assert_eq!(engine_state.enqueue(None, 1, queued_segment), Ok(()));
        assert_eq!(engine_state.enqueue(None, 1, queued_segment), Err(EngineStateError::QueueFull));
    }

    #[test]
    fn defaults_remote_engine_state() {
        let engine_state: EngineState<'_, u16> = EngineState::new(&mut [], &mut [], &mut [], &mut []);

        assert_eq!(
            engine_state.remote_engine_state(9),
            RemoteEngineState {
                remote_engine_identifier: 9,
                transmission_started: false,
                reception_started: true,
            }
        );
    }
}
