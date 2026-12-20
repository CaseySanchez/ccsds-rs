use crate::service::licklider_transmission_protocol_service::LickliderTransmissionProtocolServiceError;

/// CCSDS 734.1-B-1 - 4.4.1 Transmission.request
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransmissionRequest<ClientServiceData> {
    pub destination_client_service_identifier: u64,
    pub destination_ltp_engine_identifier: u64,
    pub client_service_data_to_send: ClientServiceData,
    pub length_of_the_red_part_of_the_data: usize,
}

impl<ClientServiceData: AsRef<[u8]>> TransmissionRequest<ClientServiceData> {
    /// CCSDS 734.1-B-1 - 4.4.1 Transmission.request
    pub fn new(
        destination_client_service_identifier: u64,
        destination_ltp_engine_identifier: u64,
        client_service_data_to_send: ClientServiceData,
        length_of_the_red_part_of_the_data: usize,
    ) -> Result<Self, LickliderTransmissionProtocolServiceError> {
        if length_of_the_red_part_of_the_data > client_service_data_to_send.as_ref().len() {
            return Err(LickliderTransmissionProtocolServiceError::InvalidLengthOfTheRedPartOfTheData);
        }

        Ok(Self {
            destination_client_service_identifier,
            destination_ltp_engine_identifier,
            client_service_data_to_send,
            length_of_the_red_part_of_the_data,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::service::licklider_transmission_protocol_service::LickliderTransmissionProtocolServiceError;
    use crate::service::licklider_transmission_protocol_service::transmission_request::TransmissionRequest;

    #[test]
    fn accepts_red_part_lengths_from_zero_to_the_total_length() {
        let data = [0u8; 4];

        assert!(TransmissionRequest::new(1, 0x4000, &data, 0).is_ok());
        assert!(TransmissionRequest::new(1, 0x4000, &data, 4).is_ok());
    }

    #[test]
    fn rejects_a_red_part_longer_than_the_data() {
        assert_eq!(TransmissionRequest::new(1, 0x4000, &[0u8; 4], 5), Err(LickliderTransmissionProtocolServiceError::InvalidLengthOfTheRedPartOfTheData));
    }
}
