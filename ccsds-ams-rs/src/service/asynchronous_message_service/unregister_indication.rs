
/// CCSDS 735.1-B-1 - 3.1.19 UNREGISTER.INDICATION
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnregisterIndication {
    pub module_number_of_removed_module: u8,
    pub unit_number_of_removed_module: u16,
}

impl UnregisterIndication {
    /// CCSDS 735.1-B-1 - 3.1.19.2 Semantics
    pub fn new(module_number_of_removed_module: u8, unit_number_of_removed_module: u16) -> Self {
        Self {
            module_number_of_removed_module,
            unit_number_of_removed_module,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::service::asynchronous_message_service::unregister_indication::UnregisterIndication;

    #[test]
    fn accepts_valid_parameters() {
        let unregister_indication = UnregisterIndication::new(3, 0x0102);

        assert_eq!(unregister_indication.module_number_of_removed_module, 3);
        assert_eq!(unregister_indication.unit_number_of_removed_module, 0x0102);
    }
}
