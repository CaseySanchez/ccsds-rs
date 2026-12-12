/// CCSDS 354.0-M-1 - 4.1 Overview
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ManagedParameters {
    /// CCSDS 354.0-M-1 - 4.1 Overview
    pub maximum_number_of_key_identifiers: usize,
    /// CCSDS 354.0-M-1 - 3.2.1.2 Key Lifecycle State Model
    pub suspended_state_used: bool,
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::ManagedParameters;

    #[test]
    fn compares_managed_parameters() {
        let managed_parameters = ManagedParameters { maximum_number_of_key_identifiers: 4, suspended_state_used: true };

        assert_eq!(managed_parameters, ManagedParameters { maximum_number_of_key_identifiers: 4, suspended_state_used: true });
        assert_ne!(managed_parameters, ManagedParameters { maximum_number_of_key_identifiers: 4, suspended_state_used: false });
    }
}
