pub mod log_status;
pub mod dump_log;
pub mod erase_log;
pub mod self_test;

/// CCSDS 355.1-B-1 - 5.6.1.5.3.2 Self-Test Reply PDU
pub const SELF_TEST_RESULT_LENGTH: usize = 1;

/// CCSDS 355.1-B-1 - 5.6.1.5.3.2 Self-Test Reply PDU
pub const SELF_TEST_RESULT_OK: u8 = 0b0;

/// CCSDS 355.1-B-1 - 5.6.1.5.3.2 Self-Test Reply PDU
pub const SELF_TEST_RESULT_NOT_OK: u8 = 0b1;

/// CCSDS 355.1-B-1 - 5.6.1.5.3.2 Self-Test Reply PDU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelfTestResult {
    Ok,
    NotOk,
}

impl From<SelfTestResult> for u8 {
    /// CCSDS 355.1-B-1 - 5.6.1.5.3.2 Self-Test Reply PDU
    fn from(self_test_result: SelfTestResult) -> Self {
        match self_test_result {
            SelfTestResult::Ok => SELF_TEST_RESULT_OK,
            SelfTestResult::NotOk => SELF_TEST_RESULT_NOT_OK,
        }
    }
}
