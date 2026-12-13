pub mod fault_indication;
pub mod item_indication;
pub mod register_request;
pub mod send_request;
pub mod unregister_request;

use crate::function::delay_tolerant_payload_conditioning::DelayTolerantPayloadConditioningProcedureError;

/// CCSDS 734.2-B-1 - E2.1.4.2 Fault expression
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultExpression {
    ProcedureError(DelayTolerantPayloadConditioningProcedureError),
}

/// CCSDS 734.2-B-1 - E2.1.2.2 User Application
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserApplicationIndication<Indication> {
    pub user_application: u64,
    pub indication: Indication,
}

impl<Indication> UserApplicationIndication<Indication> {
    /// CCSDS 734.2-B-1 - E2.1.2.2 User Application
    pub fn new(user_application: u64, indication: Indication) -> Self {
        Self { user_application, indication }
    }
}

#[cfg(test)]
mod test {
    use crate::service::delay_tolerant_payload_conditioning_service::UserApplicationIndication;

    #[test]
    fn addresses_an_indication_to_a_user_application() {
        let user_application_indication = UserApplicationIndication::new(4, 9u8);

        assert_eq!(user_application_indication.user_application, 4);
        assert_eq!(user_application_indication.indication, 9);
    }
}
