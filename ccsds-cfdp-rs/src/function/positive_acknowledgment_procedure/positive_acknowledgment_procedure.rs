use core::time::Duration;

use crate::function::transaction::PositiveAcknowledgment;
use crate::function::transaction::Timer;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;

/// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PositiveAcknowledgmentExpiration {
    Reissue,
    LimitReached,
}

/// CCSDS 727.0-B-5 - 4.7 Positive Acknowledgement Procedures
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PositiveAcknowledgmentProcedure;

impl PositiveAcknowledgmentProcedure {
    /// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
    pub fn start(&self, positive_acknowledgment: &mut Option<PositiveAcknowledgment>, condition_code: ConditionCode, now: Duration, interval: Option<Duration>) {
        let transmission_retries = match positive_acknowledgment {
            Some(positive_acknowledgment) if positive_acknowledgment.condition_code == condition_code => positive_acknowledgment.transmission_retries,
            _ => 0,
        };

        *positive_acknowledgment = Some(PositiveAcknowledgment {
            condition_code,
            transmission_retries,
            timer: interval.map(|interval| Timer::start(now, interval)),
        });
    }

    /// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
    pub fn expire(&self, positive_acknowledgment: &mut Option<PositiveAcknowledgment>, now: Duration, limit: u64) -> Option<PositiveAcknowledgmentExpiration> {
        let positive_acknowledgment = match positive_acknowledgment {
            Some(positive_acknowledgment) if positive_acknowledgment.timer.is_some_and(|timer| timer.is_expired(now)) => positive_acknowledgment,
            _ => return None,
        };

        positive_acknowledgment.timer = None;

        if positive_acknowledgment.transmission_retries >= limit {
            positive_acknowledgment.transmission_retries = 0;

            return Some(PositiveAcknowledgmentExpiration::LimitReached);
        }

        positive_acknowledgment.transmission_retries += 1;

        Some(PositiveAcknowledgmentExpiration::Reissue)
    }

    /// CCSDS 727.0-B-5 - 4.7.1 Positive Acknowledgement Procedures at PDU Sending End
    pub fn receive_expected_response(&self, positive_acknowledgment: &mut Option<PositiveAcknowledgment>, condition_code: ConditionCode) -> bool {
        if positive_acknowledgment.is_some_and(|positive_acknowledgment| positive_acknowledgment.condition_code == condition_code) {
            *positive_acknowledgment = None;

            return true;
        }

        false
    }
}

#[cfg(test)]
mod test {
    use core::time::Duration;

    use crate::function::positive_acknowledgment_procedure::positive_acknowledgment_procedure::PositiveAcknowledgmentExpiration;
    use crate::function::positive_acknowledgment_procedure::positive_acknowledgment_procedure::PositiveAcknowledgmentProcedure;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;

    #[test]
    fn reissues_until_limit_is_exceeded() {
        let interval = Some(Duration::from_secs(1));
        let mut positive_acknowledgment = None;
        let mut now = Duration::ZERO;

        for expected in [PositiveAcknowledgmentExpiration::Reissue, PositiveAcknowledgmentExpiration::Reissue, PositiveAcknowledgmentExpiration::LimitReached] {
            PositiveAcknowledgmentProcedure.start(&mut positive_acknowledgment, ConditionCode::NoError, now, interval);

            assert_eq!(PositiveAcknowledgmentProcedure.expire(&mut positive_acknowledgment, now, 2), None);

            now += Duration::from_secs(1);

            assert_eq!(PositiveAcknowledgmentProcedure.expire(&mut positive_acknowledgment, now, 2), Some(expected));
            assert_eq!(PositiveAcknowledgmentProcedure.expire(&mut positive_acknowledgment, now, 2), None);
        }
    }

    #[test]
    fn releases_protocol_data_unit_on_matching_response() {
        let mut positive_acknowledgment = None;

        PositiveAcknowledgmentProcedure.start(&mut positive_acknowledgment, ConditionCode::CancelRequestReceived, Duration::ZERO, None);

        assert!(!PositiveAcknowledgmentProcedure.receive_expected_response(&mut positive_acknowledgment, ConditionCode::NoError));
        assert!(positive_acknowledgment.is_some());
        assert!(PositiveAcknowledgmentProcedure.receive_expected_response(&mut positive_acknowledgment, ConditionCode::CancelRequestReceived));
        assert!(positive_acknowledgment.is_none());
    }
}
