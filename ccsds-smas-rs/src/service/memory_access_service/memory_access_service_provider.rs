use crate::service::memory_access_service::MemoryAccessServiceParameters;
use crate::service::memory_access_service::primitive::read_modify_write_request::ReadModifyWriteRequest;
use crate::service::memory_access_service::primitive::read_request::ReadRequest;
use crate::service::memory_access_service::primitive::write_request::WriteRequest;

/// CCSDS 852.0-M-1 - 3 Subnetwork Memory Access Service
pub trait MemoryAccessServiceProvider<Parameters: MemoryAccessServiceParameters> {
    type Error;

    /// CCSDS 852.0-M-1 - 3.2.2 READ.request
    fn read_request(&mut self, read_request: &ReadRequest<Parameters>) -> Result<(), Self::Error>;

    /// CCSDS 852.0-M-1 - 3.2.4 WRITE.request
    fn write_request<Data: AsRef<[u8]>>(&mut self, write_request: &WriteRequest<Parameters, Data>) -> Result<(), Self::Error>;

    /// CCSDS 852.0-M-1 - 3.2.5 READ/MODIFY/WRITE.request
    fn read_modify_write_request<Mask: AsRef<[u8]>, Data: AsRef<[u8]>>(&mut self, read_modify_write_request: &ReadModifyWriteRequest<Parameters, Mask, Data>) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod test {
    use crate::service::memory_access_service::memory_access_service_provider::MemoryAccessServiceProvider;
    use crate::service::memory_access_service::primitive::read_modify_write_request::ReadModifyWriteRequest;
    use crate::service::memory_access_service::primitive::read_request::ReadRequest;
    use crate::service::memory_access_service::primitive::write_request::WriteRequest;
    use crate::service::memory_access_service::test::TestParameters;
    use crate::service::test::read_modify_write_request;
    use crate::service::test::read_request;
    use crate::service::test::write_request;

    struct RecordingProvider {
        transaction_identifiers: [u16; 3],
    }

    impl MemoryAccessServiceProvider<TestParameters> for RecordingProvider {
        type Error = ();

        fn read_request(&mut self, read_request: &ReadRequest<TestParameters>) -> Result<(), Self::Error> {
            self.transaction_identifiers[0] = read_request.transaction_identifier;

            Ok(())
        }

        fn write_request<Data: AsRef<[u8]>>(&mut self, write_request: &WriteRequest<TestParameters, Data>) -> Result<(), Self::Error> {
            self.transaction_identifiers[1] = write_request.transaction_identifier;

            Ok(())
        }

        fn read_modify_write_request<Mask: AsRef<[u8]>, Data: AsRef<[u8]>>(&mut self, read_modify_write_request: &ReadModifyWriteRequest<TestParameters, Mask, Data>) -> Result<(), Self::Error> {
            self.transaction_identifiers[2] = read_modify_write_request.transaction_identifier;

            Ok(())
        }
    }

    #[test]
    fn accepts_requests() {
        let mut provider = RecordingProvider { transaction_identifiers: [0; 3] };

        assert_eq!(provider.read_request(&read_request(0x01)), Ok(()));
        assert_eq!(provider.write_request(&write_request(&[0xDE, 0xAD])), Ok(()));
        assert_eq!(provider.read_modify_write_request(&read_modify_write_request(&[0xF0, 0x0F], &[0xAB, 0xCD])), Ok(()));
        assert_eq!(provider.transaction_identifiers, [0x0102, 0x0203, 0x0304]);
    }
}
