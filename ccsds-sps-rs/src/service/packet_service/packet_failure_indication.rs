pub use crate::service::packet_service::PacketServiceParameters;

/// CCSDS 851.0-M-1 - 3.2.4 PACKET_FAILURE.indication
pub struct PacketFailureIndication<Parameters: PacketServiceParameters> {
    pub packet_source_service_access_point_address: Parameters::ServiceAccessPointAddress,
    pub packet_destination_service_access_point_address: Parameters::ServiceAccessPointAddress,
    pub failure_metadata: Parameters::FailureMetadata,
}

impl<Parameters: PacketServiceParameters> PacketFailureIndication<Parameters> {
    /// CCSDS 851.0-M-1 - 3.2.4.2 Semantics
    pub fn new(packet_source_service_access_point_address: Parameters::ServiceAccessPointAddress, packet_destination_service_access_point_address: Parameters::ServiceAccessPointAddress, failure_metadata: Parameters::FailureMetadata) -> Self {
        Self {
            packet_source_service_access_point_address,
            packet_destination_service_access_point_address,
            failure_metadata,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::service::packet_service::packet_failure_indication::PacketFailureIndication;
    use crate::service::packet_service::test::TestParameters;

    #[test]
    fn carries_parameters() {
        let packet_failure_indication = PacketFailureIndication::<TestParameters>::new(1, 2, 3);

        assert_eq!(packet_failure_indication.packet_source_service_access_point_address, 1);
        assert_eq!(packet_failure_indication.packet_destination_service_access_point_address, 2);
        assert_eq!(packet_failure_indication.failure_metadata, 3);
    }
}
