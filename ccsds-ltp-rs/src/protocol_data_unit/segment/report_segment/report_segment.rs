use crate::protocol_data_unit::segment::report_segment::RECEPTION_CLAIM_LENGTH_MINIMUM;
use crate::protocol_data_unit::segment::report_segment::REPORT_SERIAL_NUMBER_MINIMUM;
use crate::protocol_data_unit::segment::report_segment::ReportSegmentError;
use crate::protocol_data_unit::segment::report_segment::reception_claims::ReceptionClaims;
use crate::protocol_data_unit::self_delimiting_numeric_value::self_delimiting_numeric_value::SelfDelimitingNumericValue;

/// RFC 5326 - 3.2.2 Report Segment (RS)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportSegment<'a> {
    pub report_serial_number: u64,
    pub checkpoint_serial_number: u64,
    pub upper_bound: u64,
    pub lower_bound: u64,
    pub reception_claims: ReceptionClaims<'a>,
}

impl<'a> ReportSegment<'a> {
    /// RFC 5326 - 3.2.2 Report Segment (RS)
    pub fn new(report_serial_number: u64, checkpoint_serial_number: u64, upper_bound: u64, lower_bound: u64, reception_claims: ReceptionClaims<'a>) -> Self {
        Self {
            report_serial_number,
            checkpoint_serial_number,
            upper_bound,
            lower_bound,
            reception_claims,
        }
    }

    /// RFC 5326 - 3.2.2 Report Segment (RS)
    pub fn decode(buffer: &'a [u8]) -> Result<(Self, usize), ReportSegmentError> {
        let mut values = [0u64; 5];
        let mut position = 0;

        for value in values.iter_mut() {
            let value_start = position;

            let (decoded, value_length) = match SelfDelimitingNumericValue::decode(&buffer[value_start..]) {
                Ok(decoded) => decoded,
                Err(error) => return Err(ReportSegmentError::SelfDelimitingNumericValueError(error)),
            };

            *value = decoded.value;
            position = value_start + value_length;
        }

        let [report_serial_number, checkpoint_serial_number, upper_bound, lower_bound, reception_claim_count] = values;
        let reception_claims_start = position;

        let (reception_claims, reception_claims_length) = match ReceptionClaims::decode(reception_claim_count, &buffer[reception_claims_start..]) {
            Ok(decoded) => decoded,
            Err(error) => return Err(error),
        };

        let reception_claims_end = reception_claims_start + reception_claims_length;

        Ok((Self::new(report_serial_number, checkpoint_serial_number, upper_bound, lower_bound, reception_claims), reception_claims_end))
    }

    /// RFC 5326 - 3.2.2 Report Segment (RS)
    pub fn validate(&self) -> Result<(), ReportSegmentError> {
        if self.report_serial_number < REPORT_SERIAL_NUMBER_MINIMUM {
            return Err(ReportSegmentError::InvalidReportSerialNumber);
        }

        let mut prior_end: Option<u64> = None;

        for reception_claim in self.reception_claims.iter() {
            if reception_claim.length < RECEPTION_CLAIM_LENGTH_MINIMUM {
                return Err(ReportSegmentError::InvalidReceptionClaimLength);
            }

            match self.upper_bound.checked_sub(self.lower_bound) {
                Some(scope_length) => {
                    if reception_claim.length > scope_length {
                        return Err(ReportSegmentError::InvalidReceptionClaimLength);
                    }
                },
                None => return Err(ReportSegmentError::InvalidReceptionClaimLength),
            }

            if let Some(prior_end) = prior_end
                && reception_claim.offset <= prior_end
            {
                return Err(ReportSegmentError::InvalidReceptionClaimOffset);
            }

            let reception_claim_end = match reception_claim.offset.checked_add(reception_claim.length) {
                Some(reception_claim_end) => reception_claim_end,
                None => return Err(ReportSegmentError::InvalidReceptionClaimUpperBound),
            };

            match reception_claim_end.checked_add(self.lower_bound) {
                Some(block_end) => {
                    if block_end > self.upper_bound {
                        return Err(ReportSegmentError::InvalidReceptionClaimUpperBound);
                    }
                },
                None => return Err(ReportSegmentError::InvalidReceptionClaimUpperBound),
            }

            prior_end = Some(reception_claim_end);
        }

        Ok(())
    }

    /// RFC 5326 - 3.2.2 Report Segment (RS)
    pub fn encoded_length(&self) -> usize {
        let values = [self.report_serial_number, self.checkpoint_serial_number, self.upper_bound, self.lower_bound, self.reception_claims.reception_claim_count()];
        let values_length: usize = values.iter().map(|value| SelfDelimitingNumericValue::new(*value).encoded_length()).sum();

        values_length + self.reception_claims.encoded_length()
    }

    /// RFC 5326 - 3.2.2 Report Segment (RS)
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, ReportSegmentError> {
        if buffer.len() < self.encoded_length() {
            return Err(ReportSegmentError::InvalidLength);
        }

        let values = [self.report_serial_number, self.checkpoint_serial_number, self.upper_bound, self.lower_bound, self.reception_claims.reception_claim_count()];
        let mut position = 0;

        for value in values {
            let value_start = position;

            match SelfDelimitingNumericValue::new(value).encode(&mut buffer[value_start..]) {
                Ok(value_length) => position = value_start + value_length,
                Err(error) => return Err(ReportSegmentError::SelfDelimitingNumericValueError(error)),
            }
        }

        let reception_claims_start = position;

        let reception_claims_length = match self.reception_claims.encode(&mut buffer[reception_claims_start..]) {
            Ok(reception_claims_length) => reception_claims_length,
            Err(error) => return Err(error),
        };

        let reception_claims_end = reception_claims_start + reception_claims_length;

        Ok(reception_claims_end)
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::segment::report_segment::ReportSegmentError;
    use crate::protocol_data_unit::segment::report_segment::reception_claim::ReceptionClaim;
    use crate::protocol_data_unit::segment::report_segment::reception_claims::ReceptionClaims;
    use crate::protocol_data_unit::segment::report_segment::report_segment::ReportSegment;

    #[test]
    fn encodes_and_decodes_the_example() {
        let reception_claims = [ReceptionClaim::new(0, 2000), ReceptionClaim::new(3000, 500)];
        let report_segment = ReportSegment::new(7, 3, 6000, 1000, ReceptionClaims::Decoded(&reception_claims));
        let mut buffer = [0u8; 32];
        let encoded_length = report_segment.encoded_length();

        assert_eq!(report_segment.encode(&mut buffer), Ok(encoded_length));
        assert_eq!(ReportSegment::decode(&buffer[..encoded_length]), Ok((report_segment, encoded_length)));
        assert_eq!(report_segment.validate(), Ok(()));
    }

    #[test]
    fn rejects_a_zero_report_serial_number() {
        assert_eq!(ReportSegment::new(0, 0, 0, 0, ReceptionClaims::Decoded(&[])).validate(), Err(ReportSegmentError::InvalidReportSerialNumber));
    }

    #[test]
    fn rejects_a_reception_claim_length_below_one() {
        let reception_claims = [ReceptionClaim::new(0, 0)];

        assert_eq!(ReportSegment::new(1, 0, 100, 0, ReceptionClaims::Decoded(&reception_claims)).validate(), Err(ReportSegmentError::InvalidReceptionClaimLength));
    }

    #[test]
    fn rejects_a_reception_claim_length_beyond_the_scope() {
        let reception_claims = [ReceptionClaim::new(0, 101)];

        assert_eq!(ReportSegment::new(1, 0, 200, 100, ReceptionClaims::Decoded(&reception_claims)).validate(), Err(ReportSegmentError::InvalidReceptionClaimLength));
    }

    #[test]
    fn rejects_a_reception_claim_offset_not_beyond_the_prior_claim() {
        let reception_claims = [ReceptionClaim::new(0, 10), ReceptionClaim::new(10, 10)];

        assert_eq!(ReportSegment::new(1, 0, 100, 0, ReceptionClaims::Decoded(&reception_claims)).validate(), Err(ReportSegmentError::InvalidReceptionClaimOffset));
    }

    #[test]
    fn rejects_a_reception_claim_beyond_the_upper_bound() {
        let reception_claims = [ReceptionClaim::new(60, 50)];

        assert_eq!(ReportSegment::new(1, 0, 200, 100, ReceptionClaims::Decoded(&reception_claims)).validate(), Err(ReportSegmentError::InvalidReceptionClaimUpperBound));
    }

    #[test]
    fn rejects_a_short_buffer() {
        assert_eq!(ReportSegment::new(1, 0, 0, 0, ReceptionClaims::Decoded(&[])).encode(&mut [0u8; 4]), Err(ReportSegmentError::InvalidLength));
    }

    #[test]
    fn rejects_a_truncated_report_segment() {
        assert!(matches!(ReportSegment::decode(&[0x01, 0x00, 0x10, 0x00, 0x01]), Err(ReportSegmentError::SelfDelimitingNumericValueError(_))));
    }
}
