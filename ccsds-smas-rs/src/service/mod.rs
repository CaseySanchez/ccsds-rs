pub mod memory_access_service;

#[cfg(test)]
pub(crate) mod test {
    use crate::service::memory_access_service::primitive::memory_access_result_indication::MemoryAccessResultIndication;
    use crate::service::memory_access_service::memory_access_service_provider::MemoryAccessServiceProvider;
    use crate::service::memory_access_service::memory_access_service_user::MemoryAccessServiceUser;
    use crate::service::memory_access_service::primitive::read_indication::ReadIndication;
    use crate::service::memory_access_service::primitive::read_modify_write_request::ReadModifyWriteRequest;
    use crate::service::memory_access_service::primitive::read_request::ReadRequest;
    use crate::service::memory_access_service::test::TestParameters;
    use crate::service::memory_access_service::primitive::write_request::WriteRequest;

    pub(crate) fn read_request(memory_access_service_access_point_address: u8) -> ReadRequest<TestParameters> {
        ReadRequest {
            memory_access_service_access_point_address,
            destination_address: 0x10,
            transaction_identifier: 0x0102,
            memory_identifier: 0,
            start_memory_address: 2,
            size: 2,
            priority: Some(1),
            channel: None,
            authorization: None,
        }
    }

    pub(crate) fn read_indication<'a>(read_request: &ReadRequest<TestParameters>, data: &'a [u8]) -> ReadIndication<TestParameters, &'a [u8]> {
        ReadIndication {
            memory_access_service_access_point_address: read_request.memory_access_service_access_point_address,
            destination_address: read_request.destination_address,
            transaction_identifier: read_request.transaction_identifier,
            memory_identifier: read_request.memory_identifier,
            start_memory_address: read_request.start_memory_address,
            size: read_request.size,
            priority: read_request.priority,
            channel: read_request.channel,
            data: Some(data),
            result_metadata: 0,
        }
    }

    pub(crate) fn write_request(data: &[u8]) -> WriteRequest<TestParameters, &[u8]> {
        WriteRequest {
            memory_access_service_access_point_address: 0x01,
            destination_address: 0x10,
            transaction_identifier: 0x0203,
            memory_identifier: 0,
            start_memory_address: 2,
            size: 2,
            priority: Some(1),
            channel: None,
            data,
            acknowledge: Some(true),
            authorization: None,
            verification: Some(true),
        }
    }

    pub(crate) fn read_modify_write_request<'a>(mask: &'a [u8], data: &'a [u8]) -> ReadModifyWriteRequest<TestParameters, &'a [u8], &'a [u8]> {
        ReadModifyWriteRequest {
            memory_access_service_access_point_address: 0x01,
            destination_address: 0x10,
            transaction_identifier: 0x0304,
            memory_identifier: 0,
            start_memory_address: 2,
            size: 2,
            mask,
            priority: None,
            channel: Some(3),
            data,
            acknowledge: None,
            authorization: Some(0xCAFE),
            verification: None,
        }
    }

    pub(crate) fn memory_access_result_indication(memory_access_service_access_point_address: u8, transaction_identifier: u16) -> MemoryAccessResultIndication<TestParameters> {
        MemoryAccessResultIndication {
            memory_access_service_access_point_address,
            destination_address: 0x10,
            transaction_identifier,
            memory_identifier: 0,
            start_memory_address: 2,
            size: 2,
            result_metadata: 0,
        }
    }

    struct TestUser {
        data: [u8; 2],
        transaction_identifiers: [Option<u16>; 2],
        result_count: usize,
    }

    impl MemoryAccessServiceUser<TestParameters> for TestUser {
        type Error = ();

        fn read_indication<Data: AsRef<[u8]>>(&mut self, read_indication: ReadIndication<TestParameters, Data>) -> Result<(), Self::Error> {
            match read_indication.data {
                Some(data) => self.data.copy_from_slice(data.as_ref()),
                None => return Err(()),
            }

            Ok(())
        }

        fn memory_access_result_indication(&mut self, memory_access_result_indication: MemoryAccessResultIndication<TestParameters>) -> Result<(), Self::Error> {
            match self.transaction_identifiers.get_mut(self.result_count) {
                Some(transaction_identifier) => *transaction_identifier = Some(memory_access_result_indication.transaction_identifier),
                None => return Err(()),
            }

            self.result_count += 1;

            Ok(())
        }
    }

    struct TestMemory<'u> {
        memory: [u8; 8],
        user: &'u mut TestUser,
    }

    impl MemoryAccessServiceProvider<TestParameters> for TestMemory<'_> {
        type Error = ();

        fn read_request(&mut self, read_request: &ReadRequest<TestParameters>) -> Result<(), Self::Error> {
            let region_start = read_request.start_memory_address as usize;
            let region_end = region_start + read_request.size as usize;

            self.user.read_indication(read_indication(read_request, &self.memory[region_start..region_end]))
        }

        fn write_request<Data: AsRef<[u8]>>(&mut self, write_request: &WriteRequest<TestParameters, Data>) -> Result<(), Self::Error> {
            let region_start = write_request.start_memory_address as usize;
            let region_end = region_start + write_request.size as usize;

            self.memory[region_start..region_end].copy_from_slice(write_request.data.as_ref());

            self.user.memory_access_result_indication(memory_access_result_indication(write_request.memory_access_service_access_point_address, write_request.transaction_identifier))
        }

        fn read_modify_write_request<Mask: AsRef<[u8]>, Data: AsRef<[u8]>>(&mut self, read_modify_write_request: &ReadModifyWriteRequest<TestParameters, Mask, Data>) -> Result<(), Self::Error> {
            let region_start = read_modify_write_request.start_memory_address as usize;
            let region_end = region_start + read_modify_write_request.size as usize;

            if read_modify_write_request.modify(&mut self.memory[region_start..region_end]).is_err() {
                return Err(());
            }

            self.user.memory_access_result_indication(memory_access_result_indication(read_modify_write_request.memory_access_service_access_point_address, read_modify_write_request.transaction_identifier))
        }
    }

    #[test]
    fn writes_modifies_and_reads_memory_end_to_end() {
        let mut user = TestUser { data: [0; 2], transaction_identifiers: [None, None], result_count: 0 };
        let mut memory = TestMemory { memory: [0; 8], user: &mut user };

        assert_eq!(memory.write_request(&write_request(&[0x11, 0x22])), Ok(()));
        assert_eq!(memory.read_request(&read_request(0x01)), Ok(()));
        assert_eq!(memory.user.data, [0x11, 0x22]);
        assert_eq!(memory.read_modify_write_request(&read_modify_write_request(&[0xF0, 0x0F], &[0xAB, 0xCD])), Ok(()));
        assert_eq!(memory.read_request(&read_request(0x01)), Ok(()));
        assert_eq!(memory.memory[2..4], [0xA1, 0x2D]);
        assert_eq!(user.data, [0xA1, 0x2D]);
        assert_eq!(user.transaction_identifiers, [Some(0x0203), Some(0x0304)]);
    }
}
