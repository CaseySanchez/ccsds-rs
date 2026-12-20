use crate::service::memory_access_service::MemoryAccessServiceParameters;
use crate::service::memory_access_service::primitive::memory_access_result_indication::MemoryAccessResultIndication;
use crate::service::memory_access_service::primitive::read_indication::ReadIndication;

/// CCSDS 852.0-M-1 - 3 Subnetwork Memory Access Service
pub trait MemoryAccessServiceUser<Parameters: MemoryAccessServiceParameters> {
    type Error;

    /// CCSDS 852.0-M-1 - 3.2.3 READ.indication
    fn read_indication<Data: AsRef<[u8]>>(&mut self, read_indication: ReadIndication<Parameters, Data>) -> Result<(), Self::Error>;

    /// CCSDS 852.0-M-1 - 3.2.6 MEMORY_ACCESS_RESULT.indication
    fn memory_access_result_indication(&mut self, memory_access_result_indication: MemoryAccessResultIndication<Parameters>) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod test {
    use crate::service::memory_access_service::memory_access_service_user::MemoryAccessServiceUser;
    use crate::service::memory_access_service::primitive::memory_access_result_indication::MemoryAccessResultIndication;
    use crate::service::memory_access_service::primitive::read_indication::ReadIndication;
    use crate::service::memory_access_service::test::TestParameters;
    use crate::service::test::memory_access_result_indication;
    use crate::service::test::read_indication;
    use crate::service::test::read_request;

    struct RecordingUser {
        data: [u8; 2],
        transaction_identifier: Option<u16>,
    }

    impl MemoryAccessServiceUser<TestParameters> for RecordingUser {
        type Error = ();

        fn read_indication<Data: AsRef<[u8]>>(&mut self, read_indication: ReadIndication<TestParameters, Data>) -> Result<(), Self::Error> {
            if let Some(data) = read_indication.data {
                self.data.copy_from_slice(data.as_ref());
            }

            Ok(())
        }

        fn memory_access_result_indication(&mut self, memory_access_result_indication: MemoryAccessResultIndication<TestParameters>) -> Result<(), Self::Error> {
            self.transaction_identifier = Some(memory_access_result_indication.transaction_identifier);

            Ok(())
        }
    }

    #[test]
    fn accepts_indications() {
        let mut user = RecordingUser { data: [0; 2], transaction_identifier: None };

        assert_eq!(user.read_indication(read_indication(&read_request(0x01), &[0xDE, 0xAD])), Ok(()));
        assert_eq!(user.memory_access_result_indication(memory_access_result_indication(0x01, 0x0203)), Ok(()));
        assert_eq!(user.data, [0xDE, 0xAD]);
        assert_eq!(user.transaction_identifier, Some(0x0203));
    }
}
