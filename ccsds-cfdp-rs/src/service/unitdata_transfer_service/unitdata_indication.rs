/// CCSDS 727.0-B-5 - 3.3 Services Required of the Underlying Communication System
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitdataIndication<'a, Address> {
    pub unitdata_transfer_service_data_unit: &'a [u8],
    pub unitdata_transfer_address: Address,
}

impl<'a, Address> UnitdataIndication<'a, Address> {
    /// CCSDS 727.0-B-5 - 3.3 Services Required of the Underlying Communication System
    pub fn new(unitdata_transfer_service_data_unit: &'a [u8], unitdata_transfer_address: Address) -> Self {
        Self {
            unitdata_transfer_service_data_unit,
            unitdata_transfer_address,
        }
    }
}

impl<Address> AsRef<[u8]> for UnitdataIndication<'_, Address> {
    fn as_ref(&self) -> &[u8] {
        self.unitdata_transfer_service_data_unit
    }
}

#[cfg(test)]
mod test {
    use crate::service::unitdata_transfer_service::unitdata_indication::UnitdataIndication;

    #[test]
    fn holds_parameters() {
        let unitdata_indication = UnitdataIndication::new(&[1, 2], 7u16);

        assert_eq!(unitdata_indication.as_ref(), &[1, 2]);
        assert_eq!(unitdata_indication.unitdata_transfer_address, 7);
    }
}
