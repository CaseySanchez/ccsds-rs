/// CCSDS 851.0-M-1 - 3.2.4 PACKET_FAILURE.indication
pub struct PacketFailureIndication<ServiceAccessPointAddress, FailureMetadata> {
    pub packet_source_service_access_point_address: ServiceAccessPointAddress,
    pub packet_destination_service_access_point_address: ServiceAccessPointAddress,
    pub failure_metadata: FailureMetadata,
}

impl<ServiceAccessPointAddress, FailureMetadata> PacketFailureIndication<ServiceAccessPointAddress, FailureMetadata> {
    /// CCSDS 851.0-M-1 - 3.2.4.2 Semantics
    pub fn new(packet_source_service_access_point_address: ServiceAccessPointAddress, packet_destination_service_access_point_address: ServiceAccessPointAddress, failure_metadata: FailureMetadata) -> Self {
        Self {
            packet_source_service_access_point_address,
            packet_destination_service_access_point_address,
            failure_metadata,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::service::packet_service::primitive::packet_failure_indication::PacketFailureIndication;

    #[test]
    fn carries_parameters() {
        let packet_failure_indication = PacketFailureIndication::new(1u8, 2u8, 3u8);

        assert_eq!(packet_failure_indication.packet_source_service_access_point_address, 1);
        assert_eq!(packet_failure_indication.packet_destination_service_access_point_address, 2);
        assert_eq!(packet_failure_indication.failure_metadata, 3);
    }
}
