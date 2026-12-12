use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit::InsertServiceDataUnit;

/// CCSDS 732.1-B-3 - 3.11.3.2 INSERT.request
pub struct InsertRequest<'a> {
    pub insert_service_data_unit: InsertServiceDataUnit<'a>,
    pub physical_channel_name: &'a str,
}

#[cfg(test)]
mod test {
    use crate::service::insert_service::insert_request::InsertRequest;
    use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit::InsertServiceDataUnit;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let insert_service_data_unit = match InsertServiceDataUnit::new(&BUFFER) {
            Ok(insert_service_data_unit) => insert_service_data_unit,
            Err(error) => panic!("{error:?}"),
        };

        let insert_request = InsertRequest { insert_service_data_unit, physical_channel_name: "test" };

        assert_eq!(insert_request.insert_service_data_unit.buffer, &BUFFER);
        assert_eq!(insert_request.physical_channel_name, "test");
    }
}
