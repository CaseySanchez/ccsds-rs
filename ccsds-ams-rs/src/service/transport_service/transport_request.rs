/// CCSDS 735.1-B-1 - 3.2 Services Required of the Transport Service
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransportRequest<'a, Address> {
    pub transport_service_data_unit: &'a [u8],
    pub destination_transport_service_address: Address,
    pub flow_label: u8,
}

impl<'a, Address> TransportRequest<'a, Address> {
    /// CCSDS 735.1-B-1 - 3.2 Services Required of the Transport Service
    pub fn new(transport_service_data_unit: &'a [u8], destination_transport_service_address: Address, flow_label: u8) -> Self {
        Self {
            transport_service_data_unit,
            destination_transport_service_address,
            flow_label,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::service::transport_service::transport_request::TransportRequest;

    #[test]
    fn constructs_transport_request() {
        let transport_request = TransportRequest::new(&[1, 2], 7u32, 3);

        assert_eq!(transport_request.transport_service_data_unit, &[1, 2]);
        assert_eq!(transport_request.destination_transport_service_address, 7);
        assert_eq!(transport_request.flow_label, 3);
    }
}
