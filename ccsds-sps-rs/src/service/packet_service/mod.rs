pub mod packet_send_request;
pub mod packet_receive_indication;
pub mod packet_failure_indication;
pub mod packet_service_provider;

use core::convert::Infallible;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketServiceError {
    ChannelNotPermitted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketServiceProviderError<SenderError = Infallible, UserError = Infallible> {
    DataExceedsMaximumTransmissionUnit,
    UnmanagedServiceAccessPointAddress,
    SenderError(SenderError),
    UserError(UserError),
}

/// CCSDS 851.0-M-1 - 3.1.5 Service Class
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceClass {
    BestEffort,
    Assured,
    Reserved,
    Guaranteed,
}

/// CCSDS 851.0-M-1 - 3.1.6 Channel
pub(crate) fn validate_channel(service_class: Option<ServiceClass>, channel_present: bool) -> Result<(), PacketServiceError> {
    if channel_present && matches!(service_class, Some(ServiceClass::BestEffort | ServiceClass::Assured)) {
        return Err(PacketServiceError::ChannelNotPermitted);
    }

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::service::packet_service::PacketServiceError;
    use crate::service::packet_service::ServiceClass;
    use crate::service::packet_service::validate_channel;

    #[test]
    fn accepts_channel_for_reserved_and_guaranteed_service_classes() {
        assert_eq!(validate_channel(Some(ServiceClass::Reserved), true), Ok(()));
        assert_eq!(validate_channel(Some(ServiceClass::Guaranteed), true), Ok(()));
        assert_eq!(validate_channel(None, true), Ok(()));
    }

    #[test]
    fn accepts_absent_channel() {
        assert_eq!(validate_channel(Some(ServiceClass::BestEffort), false), Ok(()));
        assert_eq!(validate_channel(Some(ServiceClass::Reserved), false), Ok(()));
    }

    #[test]
    fn rejects_channel_for_best_effort_and_assured_service_classes() {
        assert_eq!(validate_channel(Some(ServiceClass::BestEffort), true), Err(PacketServiceError::ChannelNotPermitted));
        assert_eq!(validate_channel(Some(ServiceClass::Assured), true), Err(PacketServiceError::ChannelNotPermitted));
    }
}
