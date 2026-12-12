
/// CCSDS 735.1-B-1 - 3.1.18 REGISTER.INDICATION
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegisterIndication {
    pub module_number_of_new_module: u8,
    pub unit_number_of_new_module: u16,
    pub role_number_of_new_module: u8,
}

impl RegisterIndication {
    /// CCSDS 735.1-B-1 - 3.1.18.2 Semantics
    pub fn new(module_number_of_new_module: u8, unit_number_of_new_module: u16, role_number_of_new_module: u8) -> Self {
        Self {
            module_number_of_new_module,
            unit_number_of_new_module,
            role_number_of_new_module,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::service::asynchronous_message_service::register_indication::RegisterIndication;

    #[test]
    fn accepts_valid_parameters() {
        let register_indication = RegisterIndication::new(3, 0x0102, 3);

        assert_eq!(register_indication.module_number_of_new_module, 3);
        assert_eq!(register_indication.unit_number_of_new_module, 0x0102);
        assert_eq!(register_indication.role_number_of_new_module, 3);
    }
}
