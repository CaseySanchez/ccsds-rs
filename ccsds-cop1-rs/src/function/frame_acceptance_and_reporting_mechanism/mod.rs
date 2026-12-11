pub mod frame_acceptance_and_reporting_mechanism;

use crate::function::managed_parameters::ManagedParametersError;

/// CCSDS 232.1-B-2 - 6.1.6 FARM-B_Counter
pub const FARM_B_COUNTER_REPORTED_BITS: u8 = 0b0000_0011;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameAcceptanceAndReportingMechanismError {
    ManagedParametersError(ManagedParametersError),
}

/// CCSDS 232.1-B-2 - 6.1.2 State
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Open,
    Wait,
    Lockout,
}
