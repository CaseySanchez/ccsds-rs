pub mod key_activation;
pub mod key_deactivation;
pub mod key_destruction;
pub mod key_verification;
pub mod over_the_air_rekeying;
pub mod zeroize;
pub mod key_generation;
pub mod key_suspension;
pub mod key_un_suspension;

/// CCSDS 354.0-M-1 - 4.1 Overview
pub trait SymmetricKeyManagementParameters {
    type KeyIdentifier: Copy + core::fmt::Debug + PartialEq + Eq;
    type Challenge: Copy + core::fmt::Debug + PartialEq + Eq;
    type ChallengeResponse: Copy + core::fmt::Debug + PartialEq + Eq;
}

#[cfg(test)]
mod test {
    use crate::function::test::TestParameters;
    use crate::service::SymmetricKeyManagementParameters;

    #[test]
    fn compares_key_identifiers() {
        let key_identifier: <TestParameters as SymmetricKeyManagementParameters>::KeyIdentifier = 10;

        assert_eq!(key_identifier, 10);
        assert_ne!(key_identifier, 11);
    }
}
