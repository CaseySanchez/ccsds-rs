pub use crate::service::memory_access_service::MemoryAccessServiceParameters;
pub use crate::service::memory_access_service::ReadModifyWriteError;
pub use crate::service_data_unit::data::data::Data;
pub use crate::service_data_unit::mask::mask::Mask;

/// CCSDS 852.0-M-1 - 3.2.5 READ/MODIFY/WRITE.request
pub struct ReadModifyWriteRequest<'a, Parameters: MemoryAccessServiceParameters> {
    pub memory_access_service_access_point_address: Parameters::MemoryAccessServiceAccessPointAddress,
    pub destination_address: Parameters::DestinationAddress,
    pub transaction_identifier: Parameters::TransactionIdentifier,
    pub memory_identifier: Parameters::MemoryIdentifier,
    pub start_memory_address: Parameters::MemoryAddress,
    pub size: Parameters::Size,
    pub mask: Mask<'a>,
    pub priority: Option<Parameters::Priority>,
    pub channel: Option<Parameters::Channel>,
    pub data: Data<'a>,
    pub acknowledge: Option<bool>,
    pub authorization: Option<Parameters::Authorization>,
    pub verification: Option<bool>,
}

impl<'a, Parameters: MemoryAccessServiceParameters> ReadModifyWriteRequest<'a, Parameters> {
    /// CCSDS 852.0-M-1 - 3.2.5.4 Effect on Receipt
    pub fn modify(&self, data_memory: &mut [u8]) -> Result<(), ReadModifyWriteError> {
        if self.mask.buffer.len() != data_memory.len() || self.data.buffer.len() != data_memory.len() {
            return Err(ReadModifyWriteError::LengthMismatch);
        }

        // $DM_{after} = (DM_{before} \land \lnot Mask) \lor (Data \land Mask)$
        for ((data_memory_octet, mask_octet), data_octet) in data_memory.iter_mut().zip(self.mask.buffer).zip(self.data.buffer) {
            *data_memory_octet = (*data_memory_octet & !*mask_octet) | (*data_octet & *mask_octet);
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::service::memory_access_service::ReadModifyWriteError;
    use crate::service::memory_access_service::read_modify_write_request::ReadModifyWriteRequest;
    use crate::service::memory_access_service::test::TestParameters;
    use crate::service_data_unit::data::data::Data;
    use crate::service_data_unit::mask::mask::Mask;

    fn read_modify_write_request<'a>(mask: &'a [u8], data: &'a [u8]) -> ReadModifyWriteRequest<'a, TestParameters> {
        ReadModifyWriteRequest {
            memory_access_service_access_point_address: 1,
            destination_address: 2,
            transaction_identifier: 3,
            memory_identifier: 4,
            start_memory_address: 0x1000,
            size: 2,
            mask: Mask::new(mask),
            priority: None,
            channel: None,
            data: Data::new(data),
            acknowledge: Some(true),
            authorization: None,
            verification: None,
        }
    }

    #[test]
    fn replaces_bits_set_in_mask() {
        let mut data_memory = [0b1010_1010, 0xFF];

        assert_eq!(read_modify_write_request(&[0b0000_1111, 0x00], &[0b0101_0101, 0x00]).modify(&mut data_memory), Ok(()));
        assert_eq!(data_memory, [0b1010_0101, 0xFF]);
    }

    #[test]
    fn rejects_length_mismatch() {
        let mut data_memory = [0u8; 3];

        assert_eq!(read_modify_write_request(&[0u8; 2], &[0u8; 2]).modify(&mut data_memory), Err(ReadModifyWriteError::LengthMismatch));
    }
}
