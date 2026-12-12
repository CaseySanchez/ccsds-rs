/// CCSDS 735.1-B-1 - 3.1.24 MODULE_IS_DEAD.INDICATION
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModuleIsDeadIndication;

#[cfg(test)]
mod test {
    use crate::service::asynchronous_message_service::module_is_dead_indication::ModuleIsDeadIndication;

    #[test]
    fn accepts_valid_parameters() {
        assert_eq!(ModuleIsDeadIndication, ModuleIsDeadIndication);
    }
}
