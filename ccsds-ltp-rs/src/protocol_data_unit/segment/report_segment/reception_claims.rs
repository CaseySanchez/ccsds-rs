use crate::protocol_data_unit::segment::report_segment::ReportSegmentError;
use crate::protocol_data_unit::segment::report_segment::reception_claim::ReceptionClaim;

/// RFC 5326 - 3.2.2 Report Segment (RS)
#[derive(Debug, Clone, Copy)]
pub enum ReceptionClaims<'a> {
    Encoded { reception_claim_count: u64, buffer: &'a [u8] },
    Decoded(&'a [ReceptionClaim]),
}

impl<'a> ReceptionClaims<'a> {
    /// RFC 5326 - 3.2.2 Report Segment (RS)
    pub fn decode(reception_claim_count: u64, buffer: &'a [u8]) -> Result<(Self, usize), ReportSegmentError> {
        let mut reception_claims_end = 0;

        for _ in 0..reception_claim_count {
            let reception_claim_start = reception_claims_end;

            match ReceptionClaim::decode(&buffer[reception_claim_start..]) {
                Ok((_, reception_claim_length)) => reception_claims_end = reception_claim_start + reception_claim_length,
                Err(error) => return Err(error),
            }
        }

        Ok((
            ReceptionClaims::Encoded {
                reception_claim_count,
                buffer: &buffer[..reception_claims_end],
            },
            reception_claims_end,
        ))
    }

    /// RFC 5326 - 3.2.2 Report Segment (RS)
    pub fn reception_claim_count(&self) -> u64 {
        match self {
            ReceptionClaims::Encoded { reception_claim_count, .. } => *reception_claim_count,
            ReceptionClaims::Decoded(reception_claims) => reception_claims.len() as u64,
        }
    }

    /// RFC 5326 - 3.2.2 Report Segment (RS)
    pub fn iter(&self) -> ReceptionClaimIterator<'a> {
        ReceptionClaimIterator {
            reception_claims: *self,
            index: 0,
            position: 0,
        }
    }

    /// RFC 5326 - 3.2.2 Report Segment (RS)
    pub fn encoded_length(&self) -> usize {
        self.iter().map(|reception_claim| reception_claim.encoded_length()).sum()
    }

    /// RFC 5326 - 3.2.2 Report Segment (RS)
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, ReportSegmentError> {
        let mut reception_claims_end = 0;

        for reception_claim in self.iter() {
            let reception_claim_start = reception_claims_end;

            match reception_claim.encode(&mut buffer[reception_claim_start..]) {
                Ok(reception_claim_length) => reception_claims_end = reception_claim_start + reception_claim_length,
                Err(error) => return Err(error),
            }
        }

        Ok(reception_claims_end)
    }
}

impl PartialEq for ReceptionClaims<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.reception_claim_count() == other.reception_claim_count() && self.iter().eq(other.iter())
    }
}

impl Eq for ReceptionClaims<'_> {}

/// RFC 5326 - 3.2.2 Report Segment (RS)
#[derive(Debug, Clone)]
pub struct ReceptionClaimIterator<'a> {
    reception_claims: ReceptionClaims<'a>,
    index: u64,
    position: usize,
}

impl Iterator for ReceptionClaimIterator<'_> {
    type Item = ReceptionClaim;

    fn next(&mut self) -> Option<Self::Item> {
        match self.reception_claims {
            ReceptionClaims::Encoded { reception_claim_count, buffer } => {
                if self.index >= reception_claim_count {
                    return None;
                }

                match ReceptionClaim::decode(&buffer[self.position..]) {
                    Ok((reception_claim, reception_claim_length)) => {
                        self.index += 1;
                        self.position += reception_claim_length;

                        Some(reception_claim)
                    },
                    Err(_) => None,
                }
            },
            ReceptionClaims::Decoded(reception_claims) => match usize::try_from(self.index) {
                Ok(index) => {
                    self.index += 1;

                    reception_claims.get(index).copied()
                },
                Err(_) => None,
            },
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::segment::report_segment::ReportSegmentError;
    use crate::protocol_data_unit::segment::report_segment::reception_claim::ReceptionClaim;
    use crate::protocol_data_unit::segment::report_segment::reception_claims::ReceptionClaims;

    #[test]
    fn encodes_and_decodes_reception_claims() {
        let decoded = [ReceptionClaim::new(0, 2000), ReceptionClaim::new(3000, 500)];
        let reception_claims = ReceptionClaims::Decoded(&decoded);
        let mut buffer = [0u8; 16];

        assert_eq!(reception_claims.encoded_length(), 7);
        assert_eq!(reception_claims.encode(&mut buffer), Ok(7));

        let (decoded_reception_claims, decoded_length) = ReceptionClaims::decode(2, &buffer).unwrap();

        assert_eq!(decoded_length, 7);
        assert_eq!(decoded_reception_claims, reception_claims);
        assert_eq!(decoded_reception_claims.reception_claim_count(), 2);
    }

    #[test]
    fn rejects_missing_reception_claims() {
        assert!(matches!(ReceptionClaims::decode(2, &[0x00, 0x01]), Err(ReportSegmentError::SelfDelimitingNumericValueError(_))));
    }
}
