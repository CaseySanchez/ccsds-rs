pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::EndOfFileError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::END_OF_FILE_FIXED_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::entity_identifier::entity_identifier::EntityIdentifier;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item::FileSizeSensitiveDataItem;
use crate::protocol_data_unit::type_length_value_object::TYPE_LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;
use crate::protocol_data_unit::type_length_value_parameter::TYPE_LENGTH_VALUE_PARAMETER_TYPE_ENTITY_IDENTIFIER;

/// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
pub struct EndOfFile<'a> {
    buffer: &'a [u8],
    file_size_sensitive_data_item_length: usize,
}

impl<'a> EndOfFile<'a> {
    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn new(buffer: &'a [u8], large_file_flag: LargeFileFlag) -> Result<Self, EndOfFileError> {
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
    pub fn buffer(&self) -> &'a [u8] {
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
    pub fn file_size(&self) -> FileSizeSensitiveDataItem<'a> {
        let file_size_start = END_OF_FILE_FIXED_LENGTH;
        let file_size_end = file_size_start + self.file_size_sensitive_data_item_length;

        match FileSizeSensitiveDataItem::new(&self.buffer[file_size_start..file_size_end]) {
            Ok(file_size) => file_size,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn fault_location(&self) -> Result<Option<EntityIdentifier<'a>>, EndOfFileError> {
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
    pub fn into_file_size(self) -> FileSizeSensitiveDataItem<'a> {
        let file_size_start = END_OF_FILE_FIXED_LENGTH;
        let file_size_end = file_size_start + self.file_size_sensitive_data_item_length;

        match FileSizeSensitiveDataItem::new(&self.buffer[file_size_start..file_size_end]) {
            Ok(file_size) => file_size,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.2 End-of-File PDU
    pub fn into_fault_location(self) -> Result<Option<EntityIdentifier<'a>>, EndOfFileError> {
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
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::ConditionCode;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::EndOfFileError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::end_of_file::end_of_file::EndOfFile;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;

    const OCTETS: [u8; 13] = [0xF0, 0x01, 0x02, 0x03, 0x04, 0x00, 0x00, 0x01, 0x00, 0x06, 0x02, 0x0A, 0x0B];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let end_of_file = EndOfFile::new(&buffer, LargeFileFlag::SmallFile).unwrap();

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
        let buffer = [0u8; 13];
        let end_of_file = EndOfFile::new(&buffer, LargeFileFlag::LargeFile).unwrap();

        assert!(end_of_file.fault_location().unwrap().is_none());
        assert_eq!(end_of_file.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&[u8], EndOfFileError); 5] = [
            (&[0x01, 0, 0, 0, 0, 0, 0, 0, 0], EndOfFileError::InvalidSpare),
            (&[0xF0, 0, 0, 0, 0, 0, 0, 0, 0], EndOfFileError::InvalidLength),
            (&[0xF0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 1, 0], EndOfFileError::InvalidFaultLocation),
            (&[0xF0, 0, 0, 0, 0, 0, 0, 0, 0, 6, 2, 0], EndOfFileError::InvalidLength),
            (&[0x00, 0, 0, 0, 0, 0, 0, 0, 0, 0], EndOfFileError::LengthMismatch),
        ];

        for (buffer, expected) in cases {
            assert_eq!(EndOfFile::new(buffer, LargeFileFlag::SmallFile).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(EndOfFile::new(&[0u8; 0], LargeFileFlag::SmallFile).err(), Some(EndOfFileError::InvalidLength));
        assert_eq!(EndOfFile::new(&[0u8; 8], LargeFileFlag::SmallFile).err(), Some(EndOfFileError::InvalidLength));
        assert_eq!(EndOfFile::new(&[0u8; 12], LargeFileFlag::LargeFile).err(), Some(EndOfFileError::InvalidLength));
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let buffer = OCTETS;
            let file_size = EndOfFile::new(&buffer, LargeFileFlag::SmallFile).unwrap().into_file_size();
            let expected_buffer = OCTETS;

            assert_eq!(file_size.buffer(), EndOfFile::new(&expected_buffer, LargeFileFlag::SmallFile).unwrap().file_size().buffer());
        }

        {
            let buffer = OCTETS;
            let fault_location = EndOfFile::new(&buffer, LargeFileFlag::SmallFile).unwrap().into_fault_location().unwrap().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(fault_location.buffer(), EndOfFile::new(&expected_buffer, LargeFileFlag::SmallFile).unwrap().fault_location().unwrap().unwrap().buffer());
        }
    }
}
