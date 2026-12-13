use crate::function::ProcedureError;
use crate::function::aggregate_custody_signal_state::pending_aggregate_custody_signal::PendingAggregateCustodySignal;
use crate::function::bundle_protocol_agent_state::BundleState;
use crate::function::bundle_protocol_agent_state::Registration;
use crate::function::bundle_protocol_agent_state::StoredBundle;
use crate::function::managed_information::ManagedInformation;
use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
use crate::protocol_data_unit::endpoint_identifier::interplanetary_network_endpoint_identifier::InterplanetaryNetworkEndpointIdentifier;
use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;
use crate::service::bundle_protocol_service::LocalBundleIdentifier;

/// RFC 5050 - 5 Bundle Processing
#[derive(Debug)]
pub struct BundleProtocolAgentState<'s, Neighbor> {
    pub stored_bundles: &'s mut [StoredBundle<'s, Neighbor>],
    pub registrations: &'s mut [Option<Registration>],
    pub working_buffer: &'s mut [u8],
    pub pending_aggregate_custody_signals: &'s mut [PendingAggregateCustodySignal<'s>],
    pub next_custody_identifier: u64,
    pub next_local_bundle_identifier: LocalBundleIdentifier,
    pub next_reception_number: u64,
    pub last_creation_timestamp: Option<CreationTimestamp>,
    pub last_up_time: DelayTolerantNetworkingTime,
    pub managed_information: ManagedInformation,
}

impl<'s, Neighbor: Copy> BundleProtocolAgentState<'s, Neighbor> {
    /// RFC 5050 - 5 Bundle Processing
    pub fn new(
        stored_bundles: &'s mut [StoredBundle<'s, Neighbor>],
        registrations: &'s mut [Option<Registration>],
        working_buffer: &'s mut [u8],
        pending_aggregate_custody_signals: &'s mut [PendingAggregateCustodySignal<'s>],
        last_up_time: DelayTolerantNetworkingTime,
    ) -> Self {
        Self {
            stored_bundles,
            registrations,
            working_buffer,
            pending_aggregate_custody_signals,
            next_custody_identifier: 0,
            next_local_bundle_identifier: 0,
            next_reception_number: 0,
            last_creation_timestamp: None,
            last_up_time,
            managed_information: ManagedInformation::default(),
        }
    }

    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn next_creation_timestamp(&mut self, now: DelayTolerantNetworkingTime) -> CreationTimestamp {
        let creation_timestamp = self.peek_creation_timestamp(now);

        self.last_creation_timestamp = Some(creation_timestamp);

        creation_timestamp
    }

    /// RFC 5050 - 4.5.1 Primary Bundle Block
    pub fn peek_creation_timestamp(&self, now: DelayTolerantNetworkingTime) -> CreationTimestamp {
        match self.last_creation_timestamp {
            Some(last_creation_timestamp) if last_creation_timestamp.time >= now.seconds => CreationTimestamp::new(last_creation_timestamp.time, last_creation_timestamp.sequence_number.wrapping_add(1)),
            _ => CreationTimestamp::new(now.seconds, 0),
        }
    }

    /// CCSDS 734.2-B-1 - D3.3 Custody Transfer Enhancement Block
    pub fn next_custody_identifier(&mut self) -> u64 {
        let custody_identifier = self.next_custody_identifier;

        self.next_custody_identifier = custody_identifier.wrapping_add(1);

        custody_identifier
    }

    /// RFC 5050 - 5.6 Bundle Reception
    pub fn next_reception_number(&mut self) -> u64 {
        let reception_number = self.next_reception_number;

        self.next_reception_number = reception_number.wrapping_add(1);

        reception_number
    }

    /// CCSDS 734.2-B-1 - 4.3.9 Local Bundle ID
    pub fn next_local_bundle_identifier(&mut self) -> LocalBundleIdentifier {
        let local_bundle_identifier = self.next_local_bundle_identifier;

        self.next_local_bundle_identifier = local_bundle_identifier.wrapping_add(1);

        local_bundle_identifier
    }

    /// CCSDS 734.2-B-1 - 5.1 Reliable Storage Requirements
    pub fn free_stored_bundle_index(&self, length: usize) -> Result<usize, ProcedureError> {
        match self.stored_bundles.iter().position(|stored_bundle| stored_bundle.state.is_none() && stored_bundle.buffer.len() >= length) {
            Some(index) => Ok(index),
            None => Err(ProcedureError::BundlePoolFull),
        }
    }

    /// RFC 5050 - 3.1 Definitions
    pub fn bundle_state(&self, index: usize) -> Result<&BundleState<Neighbor>, ProcedureError> {
        match self.stored_bundles.get(index) {
            Some(StoredBundle { state: Some(bundle_state), .. }) => Ok(bundle_state),
            _ => Err(ProcedureError::UnknownBundle),
        }
    }

    /// RFC 5050 - 3.1 Definitions
    pub fn bundle_state_mut(&mut self, index: usize) -> Result<&mut BundleState<Neighbor>, ProcedureError> {
        match self.stored_bundles.get_mut(index) {
            Some(StoredBundle { state: Some(bundle_state), .. }) => Ok(bundle_state),
            _ => Err(ProcedureError::UnknownBundle),
        }
    }

    /// RFC 5050 - 5.14 Discarding a Bundle
    pub fn discard_if_unconstrained(&mut self, index: usize) {
        if let Some(stored_bundle) = self.stored_bundles.get_mut(index)
            && let Some(bundle_state) = &stored_bundle.state
            && bundle_state.is_discardable()
        {
            self.managed_information.discarded_bundles.add(stored_bundle.length);
            stored_bundle.state = None;
            stored_bundle.length = 0;
        }
    }

    /// RFC 5050 - 3.1 Definitions
    pub fn registration(&self, endpoint_identifier: &InterplanetaryNetworkEndpointIdentifier) -> Option<&Registration> {
        self.registrations.iter().flatten().find(|registration| registration.endpoint_identifier == *endpoint_identifier)
    }

    /// RFC 5050 - 3.1 Definitions
    pub fn registration_mut(&mut self, endpoint_identifier: &InterplanetaryNetworkEndpointIdentifier) -> Option<&mut Registration> {
        self.registrations.iter_mut().flatten().find(|registration| registration.endpoint_identifier == *endpoint_identifier)
    }

    /// CCSDS 734.2-B-1 - F5 Node State Information
    pub fn available_storage(&self) -> u64 {
        let available_bytes: usize = self.stored_bundles.iter().filter(|stored_bundle| stored_bundle.state.is_none()).map(|stored_bundle| stored_bundle.buffer.len()).sum();

        available_bytes as u64 / 1024
    }
}

#[cfg(test)]
mod test {
    use crate::function::ProcedureError;
    use crate::function::bundle_protocol_agent_state::BundleState;
    use crate::function::bundle_protocol_agent_state::Delivery;
    use crate::function::bundle_protocol_agent_state::StoredBundle;
    use crate::function::bundle_protocol_agent_state::bundle_protocol_agent_state::BundleProtocolAgentState;
    use crate::protocol_data_unit::administrative_record::delay_tolerant_networking_time::DelayTolerantNetworkingTime;
    use crate::protocol_data_unit::primary_bundle_block::creation_timestamp::CreationTimestamp;

    #[test]
    fn issues_unique_creation_timestamps() {
        let mut stored_bundles: [StoredBundle<u8>; 0] = [];
        let mut registrations = [];
        let mut working_buffer = [];
        let mut state = BundleProtocolAgentState::new(&mut stored_bundles, &mut registrations, &mut working_buffer, &mut [], DelayTolerantNetworkingTime::new(0, 0).unwrap());

        assert_eq!(state.next_creation_timestamp(DelayTolerantNetworkingTime::new(5, 0).unwrap()), CreationTimestamp::new(5, 0));
        assert_eq!(state.next_creation_timestamp(DelayTolerantNetworkingTime::new(5, 9).unwrap()), CreationTimestamp::new(5, 1));
        assert_eq!(state.next_creation_timestamp(DelayTolerantNetworkingTime::new(4, 0).unwrap()), CreationTimestamp::new(5, 2));
        assert_eq!(state.next_creation_timestamp(DelayTolerantNetworkingTime::new(6, 0).unwrap()), CreationTimestamp::new(6, 0));
    }

    #[test]
    fn allocates_and_discards_stored_bundles() {
        let mut small = [0u8; 8];
        let mut large = [0u8; 2048];
        let mut stored_bundles = [StoredBundle::new(&mut small), StoredBundle::new(&mut large)];
        let mut registrations = [];
        let mut working_buffer = [];
        let mut state = BundleProtocolAgentState::<u8>::new(&mut stored_bundles, &mut registrations, &mut working_buffer, &mut [], DelayTolerantNetworkingTime::new(0, 0).unwrap());

        assert_eq!(state.available_storage(), 2);
        assert_eq!(state.free_stored_bundle_index(16), Ok(1));
        assert_eq!(state.free_stored_bundle_index(4096), Err(ProcedureError::BundlePoolFull));

        state.stored_bundles[1].state = Some(BundleState::new(None, 0));
        state.stored_bundles[1].state.as_mut().unwrap().delivery = Delivery::Deferred;
        state.discard_if_unconstrained(1);
        assert!(state.bundle_state(1).is_ok());

        state.bundle_state_mut(1).unwrap().delivery = Delivery::Delivered;
        state.discard_if_unconstrained(1);
        assert_eq!(state.bundle_state(1), Err(ProcedureError::UnknownBundle));
    }
}
