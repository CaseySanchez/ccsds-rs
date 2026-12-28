pub mod packet_send_request;
pub mod packet_receive_indication;
pub mod packet_failure_indication;
pub mod packet_service_provider;
pub mod packet_service_user;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketServiceError {
    ChannelNotPermitted,
    DataExceedsMaximumTransmissionUnit,
}

/// CCSDS 851.0-M-1 - 3.1 Service Parameters
pub trait PacketServiceParameters {
    /// CCSDS 851.0-M-1 - 3.1.3 Packet Source Service Access Point (PSSAP) Address
    /// CCSDS 851.0-M-1 - 3.1.4 Packet Destination Service Access Point (PDSAP) Address
    type ServiceAccessPointAddress;

    /// CCSDS 851.0-M-1 - 3.1.6 Channel
    type Channel;

    /// CCSDS 851.0-M-1 - 3.1.7 Priority
    type Priority;

    /// CCSDS 851.0-M-1 - 3.1.8 Failure Metadata
    type FailureMetadata;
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
pub(crate) mod test {
    use crate::service::packet_service::PacketServiceError;
    use crate::service::packet_service::PacketServiceParameters;
    use crate::service::packet_service::ServiceClass;
    use crate::service::packet_service::validate_channel;

    pub(crate) struct TestParameters;

    impl PacketServiceParameters for TestParameters {
        type ServiceAccessPointAddress = u8;
        type Channel = u8;
        type Priority = u8;
        type FailureMetadata = u8;
    }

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
