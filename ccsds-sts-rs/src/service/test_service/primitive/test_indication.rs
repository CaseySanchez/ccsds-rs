pub use crate::service::test_service::GoNoGo;
pub use crate::service::test_service::TestServiceParameters;
pub use crate::service::test_service::TestStatus;

/// CCSDS 855.0-M-1 - 3.2.3 TEST.indication
pub struct TestIndication<Parameters: TestServiceParameters> {
    pub test_service_access_point_address: Parameters::TestServiceAccessPointAddress,
    pub test_address: Parameters::TestAddress,
    pub test_status: TestStatus<Parameters>,
}

#[cfg(test)]
mod test {
    use crate::service::test_service::GoNoGo;
    use crate::service::test_service::TestStatus;
    use crate::service::test_service::test::TestParameters;
    use crate::service::test_service::primitive::test_indication::TestIndication;

    #[test]
    fn carries_parameters() {
        let test_indication = TestIndication::<TestParameters> {
            test_service_access_point_address: 0x01,
            test_address: 0x0010,
            test_status: TestStatus { go_no_go: GoNoGo::NoGo, additional_test_status: Some(0x05) },
        };

        assert_eq!(test_indication.test_service_access_point_address, 0x01);
        assert_eq!(test_indication.test_address, 0x0010);
        assert_eq!(test_indication.test_status.go_no_go, GoNoGo::NoGo);
        assert_eq!(test_indication.test_status.additional_test_status, Some(0x05));
    }
}
