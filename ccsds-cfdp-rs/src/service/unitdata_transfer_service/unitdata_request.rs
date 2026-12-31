/// CCSDS 727.0-B-5 - 3.3 Services Required of the Underlying Communication System
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitdataRequest<'a, Address> {
    pub unitdata_transfer_service_data_unit: &'a [u8],
    pub unitdata_transfer_address: Address,
}

impl<'a, Address> UnitdataRequest<'a, Address> {
    /// CCSDS 727.0-B-5 - 3.3 Services Required of the Underlying Communication System
    pub fn new(unitdata_transfer_service_data_unit: &'a [u8], unitdata_transfer_address: Address) -> Self {
        Self {
            unitdata_transfer_service_data_unit,
            unitdata_transfer_address,
        }
    }
}

impl<Address> AsRef<[u8]> for UnitdataRequest<'_, Address> {
    fn as_ref(&self) -> &[u8] {
        self.unitdata_transfer_service_data_unit
    }
}

#[cfg(test)]
mod test {
    use crate::service::unitdata_transfer_service::unitdata_request::UnitdataRequest;

    #[test]
    fn holds_parameters() {
        let unitdata_request = UnitdataRequest::new(&[1, 2], 7u16);

        assert_eq!(unitdata_request.as_ref(), &[1, 2]);
        assert_eq!(unitdata_request.unitdata_transfer_address, 7);
    }
}
