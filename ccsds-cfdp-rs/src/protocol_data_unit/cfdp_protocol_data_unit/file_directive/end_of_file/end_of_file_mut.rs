pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::EndOfFileError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::END_OF_FILE_FIXED_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::entity_identifier::entity_identifier_mut::EntityIdentifierMut;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item::FileSizeSensitiveDataItem;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item_mut::FileSizeSensitiveDataItemMut;
use crate::protocol_data_unit::type_length_value_object::TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_object::type_length_value_objects_mut::TypeLengthValueObjectsMut;
use crate::protocol_data_unit::type_length_value_parameter::TYPE_LENGTH_VALUE_PARAMETER_TYPE_ENTITY_IDENTIFIER;

/// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
pub struct EndOfFileMut<'a> {
    buffer: &'a mut [u8],
    file_size_sensitive_data_item_length: usize,
}

impl<'a> EndOfFileMut<'a> {
    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn new(buffer: &'a mut [u8], large_file_flag: LargeFileFlag) -> Result<Self, EndOfFileError> {
        let file_size_sensitive_data_item_length = large_file_flag.file_size_sensitive_data_item_length();

        if buffer.len() < END_OF_FILE_FIXED_LENGTH + file_size_sensitive_data_item_length {
            return Err(EndOfFileError::InvalidLength);
        }

        Ok(Self {
            buffer,
            file_size_sensitive_data_item_length,
        })
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn validate(&self) -> Result<(), EndOfFileError> {
        if self.spare() != 0 {
            return Err(EndOfFileError::InvalidSpare);
        }

        let mut end_of_file_length = END_OF_FILE_FIXED_LENGTH + self.file_size_sensitive_data_item_length;

        match self.fault_location() {
            Ok(Some(fault_location)) => end_of_file_length += TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH + fault_location.buffer().len(),
            Ok(None) => {},
            Err(end_of_file_error) => return Err(end_of_file_error),
        }

        if end_of_file_length != self.buffer.len() {
            return Err(EndOfFileError::LengthMismatch);
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn condition_code(&self) -> ConditionCode {
        let mut condition_code = 0u8;

        condition_code |= (self.buffer[0] & 0b1111_0000) >> 4;

        match ConditionCode::try_from(condition_code) {
            Ok(condition_code) => condition_code,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn set_condition_code(&mut self, condition_code: ConditionCode) {
        self.buffer[0] = (self.buffer[0] & 0b0000_1111) | (u8::from(condition_code) << 4);
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn spare(&self) -> u8 {
        let mut spare = 0u8;

        spare |= self.buffer[0] & 0b0000_1111;

        spare
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn file_checksum(&self) -> u32 {
        let mut file_checksum = 0u32;

        file_checksum |= (self.buffer[1] as u32) << 24;
        file_checksum |= (self.buffer[2] as u32) << 16;
        file_checksum |= (self.buffer[3] as u32) << 8;
        file_checksum |= self.buffer[4] as u32;

        file_checksum
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn set_file_checksum(&mut self, file_checksum: u32) {
        self.buffer[1] = (file_checksum >> 24) as u8;
        self.buffer[2] = (file_checksum >> 16) as u8;
        self.buffer[3] = (file_checksum >> 8) as u8;
        self.buffer[4] = file_checksum as u8;
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn file_size(&self) -> FileSizeSensitiveDataItem<'_> {
        let file_size_start = END_OF_FILE_FIXED_LENGTH;
        let file_size_end = file_size_start + self.file_size_sensitive_data_item_length;

        match FileSizeSensitiveDataItem::new(&self.buffer[file_size_start..file_size_end]) {
            Ok(file_size) => file_size,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn file_size_mut(&mut self) -> FileSizeSensitiveDataItemMut<'_> {
        let file_size_start = END_OF_FILE_FIXED_LENGTH;
        let file_size_end = file_size_start + self.file_size_sensitive_data_item_length;

        match FileSizeSensitiveDataItemMut::new(&mut self.buffer[file_size_start..file_size_end]) {
            Ok(file_size) => file_size,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn fault_location(&self) -> Result<Option<EntityIdentifier<'_>>, EndOfFileError> {
        if self.condition_code() == ConditionCode::NoError {
            return Ok(None);
        }

        let file_size_start = END_OF_FILE_FIXED_LENGTH;
        let file_size_end = file_size_start + self.file_size_sensitive_data_item_length;
        let type_length_start = file_size_end;
        let type_length_end = type_length_start + TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;

        match self.buffer.get(type_length_start) {
            Some(&TYPE_LENGTH_VALUE_PARAMETER_TYPE_ENTITY_IDENTIFIER) => {},
            Some(_) => return Err(EndOfFileError::InvalidFaultLocation),
            None => return Err(EndOfFileError::InvalidLength),
        }

        let fault_location_start = type_length_end;
        let fault_location_end = match self.buffer.get(type_length_start + 1) {
            Some(fault_location_length) => fault_location_start + usize::from(*fault_location_length),
            None => return Err(EndOfFileError::InvalidLength),
        };

        let fault_location_buffer = match self.buffer.get(fault_location_start..fault_location_end) {
            Some(fault_location_buffer) => fault_location_buffer,
            None => return Err(EndOfFileError::InvalidLength),
        };

        match EntityIdentifier::new(fault_location_buffer) {
            Ok(fault_location) => Ok(Some(fault_location)),
            Err(_) => Err(EndOfFileError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn fault_location_mut(&mut self) -> Result<Option<EntityIdentifierMut<'_>>, EndOfFileError> {
        if self.condition_code() == ConditionCode::NoError {
            return Ok(None);
        }

        let file_size_start = END_OF_FILE_FIXED_LENGTH;
        let file_size_end = file_size_start + self.file_size_sensitive_data_item_length;
        let type_length_start = file_size_end;
        let type_length_end = type_length_start + TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;

        match self.buffer.get(type_length_start) {
            Some(&TYPE_LENGTH_VALUE_PARAMETER_TYPE_ENTITY_IDENTIFIER) => {},
            Some(_) => return Err(EndOfFileError::InvalidFaultLocation),
            None => return Err(EndOfFileError::InvalidLength),
        }

        let fault_location_start = type_length_end;
        let fault_location_end = match self.buffer.get(type_length_start + 1) {
            Some(fault_location_length) => fault_location_start + usize::from(*fault_location_length),
            None => return Err(EndOfFileError::InvalidLength),
        };

        let fault_location_buffer = match self.buffer.get_mut(fault_location_start..fault_location_end) {
            Some(fault_location_buffer) => fault_location_buffer,
            None => return Err(EndOfFileError::InvalidLength),
        };

        match EntityIdentifierMut::new(fault_location_buffer) {
            Ok(fault_location) => Ok(Some(fault_location)),
            Err(_) => Err(EndOfFileError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn set_fault_location(&mut self, fault_location: &[u8]) -> Result<(), EndOfFileError> {
        let type_length_value_object_start = END_OF_FILE_FIXED_LENGTH + self.file_size_sensitive_data_item_length;

        match self.buffer.get_mut(type_length_value_object_start..) {
            Some(type_length_value_objects_buffer) => match TypeLengthValueObjectsMut::new(type_length_value_objects_buffer).push(TYPE_LENGTH_VALUE_PARAMETER_TYPE_ENTITY_IDENTIFIER, fault_location) {
                Ok(()) => Ok(()),
                Err(_) => Err(EndOfFileError::InvalidLength),
            },
            None => Err(EndOfFileError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn into_file_size_mut(self) -> FileSizeSensitiveDataItemMut<'a> {
        let file_size_start = END_OF_FILE_FIXED_LENGTH;
        let file_size_end = file_size_start + self.file_size_sensitive_data_item_length;

        let buffer = self.buffer;

        match FileSizeSensitiveDataItemMut::new(&mut buffer[file_size_start..file_size_end]) {
            Ok(file_size) => file_size,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn into_fault_location_mut(self) -> Result<Option<EntityIdentifierMut<'a>>, EndOfFileError> {
        if self.condition_code() == ConditionCode::NoError {
            return Ok(None);
        }

        let file_size_start = END_OF_FILE_FIXED_LENGTH;
        let file_size_end = file_size_start + self.file_size_sensitive_data_item_length;
        let type_length_start = file_size_end;
        let type_length_end = type_length_start + TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;

        match self.buffer.get(type_length_start) {
            Some(&TYPE_LENGTH_VALUE_PARAMETER_TYPE_ENTITY_IDENTIFIER) => {},
            Some(_) => return Err(EndOfFileError::InvalidFaultLocation),
            None => return Err(EndOfFileError::InvalidLength),
        }

        let fault_location_start = type_length_end;
        let fault_location_end = match self.buffer.get(type_length_start + 1) {
            Some(fault_location_length) => fault_location_start + usize::from(*fault_location_length),
            None => return Err(EndOfFileError::InvalidLength),
        };

        let buffer = self.buffer;

        let fault_location_buffer = match buffer.get_mut(fault_location_start..fault_location_end) {
            Some(fault_location_buffer) => fault_location_buffer,
            None => return Err(EndOfFileError::InvalidLength),
        };

        match EntityIdentifierMut::new(fault_location_buffer) {
            Ok(fault_location) => Ok(Some(fault_location)),
            Err(_) => Err(EndOfFileError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::EndOfFileError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::end_of_file_mut::EndOfFileMut;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;

    const OCTETS: [u8; 13] = [0xF0, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00, 0x01, 0x00, 0x06, 0x02, 0x0A, 0x0B];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let end_of_file = EndOfFileMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap();

        assert_eq!(end_of_file.buffer(), &OCTETS);
        assert_eq!(end_of_file.condition_code(), ConditionCode::CancelRequestReceived);
        assert_eq!(end_of_file.spare(), 0);
        assert_eq!(end_of_file.file_checksum(), 0x0102_0304);
        assert_eq!(end_of_file.file_size().value(), 256);
        assert_eq!(end_of_file.fault_location().unwrap().unwrap().value(), 0x0A0B);
        assert_eq!(end_of_file.validate(), Ok(()));
    }

    #[test]
    fn omits_fault_location_without_error() {
        let mut buffer = [0u8; 13];
        let end_of_file = EndOfFileMut::new(&mut buffer, LargeFileFlag::LargeFile).unwrap();

        assert!(end_of_file.fault_location().unwrap().is_none());
        assert_eq!(end_of_file.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&mut [u8], EndOfFileError); 5] = [
            (&mut [0x01, 0, 0, 0, 0, 0, 0, 0, 0], EndOfFileError::InvalidSpare),
            (&mut [0xF0, 0, 0, 0, 0, 0, 0, 0, 0], EndOfFileError::InvalidLength),
            (&mut [0xF0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 1, 0], EndOfFileError::InvalidFaultLocation),
            (&mut [0xF0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 2, 0], EndOfFileError::InvalidLength),
            (&mut [0x00, 0, 0, 0, 0, 0, 0, 0, 0, 0], EndOfFileError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(EndOfFileMut::new(buffer, LargeFileFlag::SmallFile).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(EndOfFileMut::new(&mut [0u8; 0], LargeFileFlag::SmallFile).err(), Some(EndOfFileError::InvalidLength));
        assert_eq!(EndOfFileMut::new(&mut [0u8; 8], LargeFileFlag::SmallFile).err(), Some(EndOfFileError::InvalidLength));
        assert_eq!(EndOfFileMut::new(&mut [0u8; 12], LargeFileFlag::LargeFile).err(), Some(EndOfFileError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 13];
        let mut end_of_file = EndOfFileMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap();

        end_of_file.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(end_of_file.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 13];
        let mut end_of_file = EndOfFileMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap();

        end_of_file.set_condition_code(ConditionCode::CancelRequestReceived);
        end_of_file.set_file_checksum(0x0102_0304);
        assert_eq!(end_of_file.file_size_mut().set_value(256), Ok(()));
        assert_eq!(end_of_file.set_fault_location(&[0; 3]), Err(EndOfFileError::InvalidLength));
        assert_eq!(end_of_file.set_fault_location(&[0, 0]), Ok(()));
        assert_eq!(end_of_file.fault_location_mut().unwrap().unwrap().set_value(0x0A0B), Ok(()));
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let mut buffer = OCTETS;
            let file_size = EndOfFileMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap().into_file_size_mut();
            let mut expected_buffer = OCTETS;

            assert_eq!(file_size.buffer(), EndOfFileMut::new(&mut expected_buffer, LargeFileFlag::SmallFile).unwrap().file_size().buffer());
        }

        {
            let mut buffer = OCTETS;
            let fault_location = EndOfFileMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap().into_fault_location_mut().unwrap().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(fault_location.buffer(), EndOfFileMut::new(&mut expected_buffer, LargeFileFlag::SmallFile).unwrap().fault_location().unwrap().unwrap().buffer());
        }
    }
}
