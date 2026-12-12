use crate::service::ExtendedProceduresDataFieldError;
use crate::service::monitoring_and_control_service::SELF_TEST_RESULT_LENGTH;
use crate::service::monitoring_and_control_service::SELF_TEST_RESULT_OK;
use crate::service::monitoring_and_control_service::SelfTestResult;

/// CCSDS 355.1-B-1 - 5.6.1.5.3 Self-Test Reply PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelfTestReply {
    pub self_test_result: SelfTestResult,
}

impl SelfTestReply {
    /// CCSDS 355.1-B-1 - 5.6.1.5.3.2 Self-Test Reply PDU
    pub fn decode(data_field: &[u8]) -> Result<Self, ExtendedProceduresDataFieldError> {
        if data_field.len() != SELF_TEST_RESULT_LENGTH {
            return Err(ExtendedProceduresDataFieldError::InvalidLength);
        }

        let mut self_test_result = 0u8;

        self_test_result |= (data_field[0] & 0b1000_0000) >> 7;

        if self_test_result == SELF_TEST_RESULT_OK {
            return Ok(Self { self_test_result: SelfTestResult::Ok });
        }

        Ok(Self { self_test_result: SelfTestResult::NotOk })
    }

    /// CCSDS 355.1-B-1 - 5.6.1.5.3.2 Self-Test Reply PDU
    pub fn encode(&self, data_field: &mut [u8]) -> Result<usize, ExtendedProceduresDataFieldError> {
        let self_test_result = u8::from(self.self_test_result);

        match data_field.first_mut() {
            Some(octet) => {
                *octet = self_test_result << 7;

                Ok(SELF_TEST_RESULT_LENGTH)
            },
            None => Err(ExtendedProceduresDataFieldError::InsufficientBufferLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::service::ExtendedProceduresDataFieldError;
    use crate::service::monitoring_and_control_service::SelfTestResult;
    use crate::service::monitoring_and_control_service::self_test::SelfTestReply;

    #[test]
    fn encodes_and_decodes_self_test_reply() {
        let mut data_field = [0u8; 1];

        assert_eq!(SelfTestReply { self_test_result: SelfTestResult::NotOk }.encode(&mut data_field), Ok(1));
        assert_eq!(data_field, [0b1000_0000]);
        assert_eq!(SelfTestReply::decode(&[0b1111_1111]), Ok(SelfTestReply { self_test_result: SelfTestResult::NotOk }));
        assert_eq!(SelfTestReply::decode(&[0b0111_1111]), Ok(SelfTestReply { self_test_result: SelfTestResult::Ok }));
        assert_eq!(SelfTestReply::decode(&[]), Err(ExtendedProceduresDataFieldError::InvalidLength));
        assert_eq!(SelfTestReply { self_test_result: SelfTestResult::Ok }.encode(&mut []), Err(ExtendedProceduresDataFieldError::InsufficientBufferLength));
    }
}
