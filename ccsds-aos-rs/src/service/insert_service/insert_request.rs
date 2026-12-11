use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit::InsertServiceDataUnit;

/// CCSDS 732.0-B-5 - 3.9.3.2 INSERT.request
pub struct InsertRequest<'a> {
    pub insert_service_data_unit: InsertServiceDataUnit<'a>,
    pub physical_channel_name: &'a str,
}

#[cfg(test)]
mod test {
    use crate::service::insert_service::insert_request::InsertRequest;
    use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit::InsertServiceDataUnit;

    #[test]
    fn holds_parameters() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        let insert_service_data_unit = match InsertServiceDataUnit::new(&buffer) {
            Ok(insert_service_data_unit) => insert_service_data_unit,
            Err(_) => panic!("invalid insert service data unit"),
        };

        let insert_request = InsertRequest { insert_service_data_unit, physical_channel_name: "physical channel" };

        assert_eq!(insert_request.physical_channel_name, "physical channel");
    }
}
