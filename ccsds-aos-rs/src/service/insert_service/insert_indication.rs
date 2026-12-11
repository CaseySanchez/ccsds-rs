use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit::InsertServiceDataUnit;

/// CCSDS 732.0-B-5 - 3.9.3.3 INSERT.indication
pub struct InsertIndication<'a> {
    pub insert_service_data_unit: InsertServiceDataUnit<'a>,
    pub physical_channel_name: &'a str,
    pub insert_service_data_unit_loss_flag: Option<bool>,
}

#[cfg(test)]
mod test {
    use crate::service::insert_service::insert_indication::InsertIndication;
    use crate::service_data_unit::insert_service_data_unit::insert_service_data_unit::InsertServiceDataUnit;

    #[test]
    fn holds_parameters() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        let insert_service_data_unit = match InsertServiceDataUnit::new(&buffer) {
            Ok(insert_service_data_unit) => insert_service_data_unit,
            Err(_) => panic!("invalid insert service data unit"),
        };

        let insert_indication = InsertIndication { insert_service_data_unit, physical_channel_name: "physical channel", insert_service_data_unit_loss_flag: None };

        assert_eq!(insert_indication.physical_channel_name, "physical channel");
    }
}
