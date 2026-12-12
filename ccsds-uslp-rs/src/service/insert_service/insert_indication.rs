use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit::InsertServiceDataUnit;

/// CCSDS 732.1-B-3 - 3.11.3.3 INSERT.indication
pub struct InsertIndication<'a> {
    pub insert_service_data_unit: InsertServiceDataUnit<'a>,
    pub physical_channel_name: &'a str,
    pub insert_service_data_unit_loss_flag: Option<bool>,
}

#[cfg(test)]
mod test {
    use crate::service::insert_service::insert_indication::InsertIndication;
    use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit::InsertServiceDataUnit;

    const BUFFER: [u8; 2] = [0xAB, 0xCD];

    #[test]
    fn holds_parameters() {
        let insert_service_data_unit = match InsertServiceDataUnit::new(&BUFFER) {
            Ok(insert_service_data_unit) => insert_service_data_unit,
            Err(error) => panic!("{error:?}"),
        };

        let insert_indication = InsertIndication { insert_service_data_unit, physical_channel_name: "test", insert_service_data_unit_loss_flag: Some(false) };

        assert_eq!(insert_indication.insert_service_data_unit.buffer, &BUFFER);
        assert_eq!(insert_indication.physical_channel_name, "test");
        assert_eq!(insert_indication.insert_service_data_unit_loss_flag, Some(false));
    }
}
