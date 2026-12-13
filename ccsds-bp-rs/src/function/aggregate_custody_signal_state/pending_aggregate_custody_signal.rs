use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
use crate::protocol_data_unit::endpoint_identifier::EndpointIdentifierError;
use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;

/// CCSDS 734.2-B-1 - D2 Definition of Terms
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingAggregateCustodySignalStatus {
    pub custody_transfer_succeeded: bool,
    pub reason_code: CustodySignalReasonCode,
    pub aggregate_custody_signal_generation_deadline: u64,
}

/// CCSDS 734.2-B-1 - D2 Definition of Terms
#[derive(Debug, PartialEq, Eq)]
pub struct PendingAggregateCustodySignal<'s> {
    pub custodian_buffer: &'s mut [u8],
    pub custodian_length: usize,
    pub custody_identifiers: &'s mut [u64],
    pub custody_identifier_count: usize,
    pub status: Option<PendingAggregateCustodySignalStatus>,
}

impl<'s> PendingAggregateCustodySignal<'s> {
    /// CCSDS 734.2-B-1 - D2 Definition of Terms
    pub fn new(custodian_buffer: &'s mut [u8], custody_identifiers: &'s mut [u64]) -> Self {
        Self {
            custodian_buffer,
            custodian_length: 0,
            custody_identifiers,
            custody_identifier_count: 0,
            status: None,
        }
    }

    /// CCSDS 734.2-B-1 - D2 Definition of Terms
    pub fn custodian(&self) -> Result<EndpointIdentifier<'_>, EndpointIdentifierError> {
        EndpointIdentifier::decode(&self.custodian_buffer[..self.custodian_length])
    }

    /// CCSDS 734.2-B-1 - D2 Definition of Terms
    pub fn matches(&self, custodian: &EndpointIdentifier<'_>, custody_transfer_succeeded: bool, reason_code: CustodySignalReasonCode) -> bool {
        match self.status {
            Some(status) => status.custody_transfer_succeeded == custody_transfer_succeeded && status.reason_code == reason_code && self.custodian().as_ref() == Ok(custodian),
            None => false,
        }
    }

    /// CCSDS 734.2-B-1 - D2 Definition of Terms
    pub fn open(&mut self, custodian: &EndpointIdentifier<'_>, custody_transfer_succeeded: bool, reason_code: CustodySignalReasonCode) -> Result<(), EndpointIdentifierError> {
        let custodian_length = match custodian.encode(self.custodian_buffer) {
            Ok(custodian_length) => custodian_length,
            Err(error) => return Err(error),
        };

        self.custodian_length = custodian_length;
        self.custody_identifier_count = 0;
        self.status = Some(PendingAggregateCustodySignalStatus {
            custody_transfer_succeeded,
            reason_code,
            aggregate_custody_signal_generation_deadline: 0,
        });

        Ok(())
    }

    /// CCSDS 734.2-B-1 - D2 Definition of Terms
    pub fn custody_identifiers(&self) -> &[u64] {
        &self.custody_identifiers[..self.custody_identifier_count]
    }

    /// CCSDS 734.2-B-1 - D2 Definition of Terms
    pub fn is_full(&self) -> bool {
        self.custody_identifier_count >= self.custody_identifiers.len()
    }

    /// CCSDS 734.2-B-1 - D2 Definition of Terms
    pub fn insert(&mut self, custody_identifier: u64) -> bool {
        let position = match self.custody_identifiers().binary_search(&custody_identifier) {
            Ok(_) => return true,
            Err(position) => position,
        };

        if self.is_full() {
            return false;
        }

        self.custody_identifiers.copy_within(position..self.custody_identifier_count, position + 1);
        self.custody_identifiers[position] = custody_identifier;
        self.custody_identifier_count += 1;

        true
    }

    /// CCSDS 734.2-B-1 - D2 Definition of Terms
    pub fn remove(&mut self, custody_identifier: u64) {
        if let Ok(position) = self.custody_identifiers().binary_search(&custody_identifier) {
            self.custody_identifiers.copy_within(position + 1..self.custody_identifier_count, position);
            self.custody_identifier_count -= 1;
        }
    }

    /// CCSDS 734.2-B-1 - D2 Definition of Terms
    pub fn close(&mut self) {
        self.custody_identifier_count = 0;
        self.status = None;
    }
}

#[cfg(test)]
mod test {
    use crate::function::aggregate_custody_signal_state::pending_aggregate_custody_signal::PendingAggregateCustodySignal;
    use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
    use crate::protocol_data_unit::endpoint_identifier::endpoint_identifier::EndpointIdentifier;

    #[test]
    fn keeps_custody_identifiers_sorted_and_unique() {
        let mut custodian_buffer = [0u8; 32];
        let mut custody_identifiers = [0u64; 3];
        let mut pending = PendingAggregateCustodySignal::new(&mut custodian_buffer, &mut custody_identifiers);
        let custodian = EndpointIdentifier::new(b"ipn", b"1.0").unwrap();

        pending.open(&custodian, true, CustodySignalReasonCode::NoAdditionalInformation).unwrap();

        assert!(pending.insert(9));
        assert!(pending.insert(3));
        assert!(pending.insert(9));
        assert!(pending.insert(5));
        assert!(!pending.insert(1));
        assert_eq!(pending.custody_identifiers(), &[3, 5, 9]);

        pending.remove(5);

        assert_eq!(pending.custody_identifiers(), &[3, 9]);
    }

    #[test]
    fn matches_its_custodian_and_status() {
        let mut custodian_buffer = [0u8; 32];
        let mut custody_identifiers = [0u64; 3];
        let mut pending = PendingAggregateCustodySignal::new(&mut custodian_buffer, &mut custody_identifiers);
        let custodian = EndpointIdentifier::new(b"ipn", b"1.0").unwrap();

        assert!(!pending.matches(&custodian, true, CustodySignalReasonCode::NoAdditionalInformation));

        pending.open(&custodian, true, CustodySignalReasonCode::NoAdditionalInformation).unwrap();

        assert!(pending.matches(&custodian, true, CustodySignalReasonCode::NoAdditionalInformation));
        assert!(!pending.matches(&custodian, false, CustodySignalReasonCode::NoAdditionalInformation));
        assert!(!pending.matches(&EndpointIdentifier::new(b"ipn", b"2.0").unwrap(), true, CustodySignalReasonCode::NoAdditionalInformation));

        pending.close();

        assert!(!pending.matches(&custodian, true, CustodySignalReasonCode::NoAdditionalInformation));
    }
}
