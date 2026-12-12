use crate::protocol_data_unit::administrative_record::AdministrativeRecordError;
use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
use crate::protocol_data_unit::administrative_record::STATUS_CUSTODY_TRANSFER_SUCCEEDED_MASK;
use crate::protocol_data_unit::administrative_record::STATUS_LENGTH;
use crate::protocol_data_unit::administrative_record::STATUS_REASON_CODE_MASK;
use crate::protocol_data_unit::administrative_record::custody_signal::status;
use crate::protocol_data_unit::administrative_record::fills::Fills;

/// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AggregateCustodySignal<'a> {
    pub custody_transfer_succeeded: bool,
    pub reason_code: CustodySignalReasonCode,
    pub fills: Fills<'a>,
}

impl<'a> AggregateCustodySignal<'a> {
    /// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
    pub fn new(custody_transfer_succeeded: bool, reason_code: CustodySignalReasonCode, fills: Fills<'a>) -> Self {
        Self {
            custody_transfer_succeeded,
            reason_code,
            fills,
        }
    }

    /// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
    pub fn decode(buffer: &'a [u8]) -> Result<Self, AdministrativeRecordError> {
        if buffer.len() < STATUS_LENGTH {
            return Err(AdministrativeRecordError::InvalidLength);
        }

        let mut custody_transfer_succeeded = 0u8;
        let mut reason_code = 0u8;

        custody_transfer_succeeded |= buffer[0] & STATUS_CUSTODY_TRANSFER_SUCCEEDED_MASK;
        reason_code |= buffer[0] & STATUS_REASON_CODE_MASK;

        let reason_code = match CustodySignalReasonCode::try_from(reason_code) {
            Ok(reason_code) => reason_code,
            Err(_) => unreachable!(),
        };

        let fills_start = STATUS_LENGTH;

        match Fills::decode(&buffer[fills_start..]) {
            Ok(fills) => Ok(Self::new(custody_transfer_succeeded != 0, reason_code, fills)),
            Err(error) => Err(error),
        }
    }

    /// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
    pub fn validate(&self) -> Result<(), AdministrativeRecordError> {
        if let Err(error) = status(self.custody_transfer_succeeded, self.reason_code) {
            return Err(error);
        }

        self.fills.validate()
    }

    /// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
    pub fn encoded_length(&self) -> usize {
        STATUS_LENGTH + self.fills.encoded_length()
    }

    /// CCSDS 734.2-B-1 - D3.2 Aggregate Custody Signal
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, AdministrativeRecordError> {
        if let Err(error) = self.validate() {
            return Err(error);
        }

        if buffer.len() < self.encoded_length() {
            return Err(AdministrativeRecordError::InvalidLength);
        }

        buffer[0] = match status(self.custody_transfer_succeeded, self.reason_code) {
            Ok(status) => status,
            Err(error) => return Err(error),
        };

        let fills_start = STATUS_LENGTH;

        match self.fills.encode(&mut buffer[fills_start..]) {
            Ok(fills_length) => Ok(fills_start + fills_length),
            Err(error) => Err(error),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::administrative_record::AdministrativeRecordError;
    use crate::protocol_data_unit::administrative_record::CustodySignalReasonCode;
    use crate::protocol_data_unit::administrative_record::aggregate_custody_signal::AggregateCustodySignal;
    use crate::protocol_data_unit::administrative_record::fill::Fill;
    use crate::protocol_data_unit::administrative_record::fills::Fills;

    #[test]
    fn encodes_and_decodes_an_aggregate_custody_signal() {
        let fills = [Fill::new(1, 4), Fill::new(8, 2)];
        let aggregate_custody_signal = AggregateCustodySignal::new(false, CustodySignalReasonCode::DepletedStorage, Fills::Decoded(&fills));
        let mut buffer = [0u8; 16];

        assert_eq!(aggregate_custody_signal.encode(&mut buffer), Ok(5));
        assert_eq!(&buffer[..5], &[0x04, 0x01, 0x04, 0x04, 0x02]);
        assert_eq!(AggregateCustodySignal::decode(&buffer[..5]), Ok(aggregate_custody_signal));
    }

    #[test]
    fn rejects_an_aggregate_custody_signal_without_fills() {
        assert_eq!(AggregateCustodySignal::decode(&[0x80]), Err(AdministrativeRecordError::MissingFill));
        assert_eq!(AggregateCustodySignal::decode(&[]), Err(AdministrativeRecordError::InvalidLength));
    }
}
