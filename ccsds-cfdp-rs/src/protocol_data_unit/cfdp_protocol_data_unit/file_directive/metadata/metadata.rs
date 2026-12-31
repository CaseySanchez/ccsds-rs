pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::MetadataError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::METADATA_FIXED_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item::FileSizeSensitiveDataItem;
use crate::protocol_data_unit::length_value_object::LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;
use crate::protocol_data_unit::length_value_object::length_value_object::LengthValueObject;
use crate::protocol_data_unit::type_length_value_object::type_length_value_objects::TypeLengthValueObjects;

/// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
pub struct Metadata<'a> {
    buffer: &'a [u8],
    file_size_sensitive_data_item_length: usize,
}

impl<'a> Metadata<'a> {
    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn new(buffer: &'a [u8], large_file_flag: LargeFileFlag) -> Result<Self, MetadataError> {
        let file_size_sensitive_data_item_length = large_file_flag.file_size_sensitive_data_item_length();

        if buffer.len() < METADATA_FIXED_LENGTH + file_size_sensitive_data_item_length + 2 * LENGTH_VALUE_OBJECT_MINIMUM_LENGTH {
            return Err(MetadataError::InvalidLength);
        }

        Ok(Self {
            buffer,
            file_size_sensitive_data_item_length,
        })
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn validate(&self) -> Result<(), MetadataError> {
        if self.reserved_for_future_use() != 0 {
            return Err(MetadataError::InvalidReservedForFutureUse);
        }

        let options = match self.options() {
            Ok(options) => options,
            Err(metadata_error) => return Err(metadata_error),
        };

        for option in options {
            if option.is_err() {
                return Err(MetadataError::InvalidLength);
            }
        }

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn reserved_for_future_use(&self) -> u8 {
        let mut reserved_for_future_use = 0u8;

        reserved_for_future_use |= (self.buffer[0] & 0b1011_0000) >> 4;

        reserved_for_future_use
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn closure_requested(&self) -> ClosureRequested {
        let mut closure_requested = 0u8;

        closure_requested |= (self.buffer[0] & 0b0100_0000) >> 6;

        match ClosureRequested::try_from(closure_requested) {
            Ok(closure_requested) => closure_requested,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn checksum_type(&self) -> u8 {
        let mut checksum_type = 0u8;

        checksum_type |= self.buffer[0] & 0b0000_1111;

        checksum_type
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn file_size(&self) -> FileSizeSensitiveDataItem<'a> {
        let file_size_start = METADATA_FIXED_LENGTH;
        let file_size_end = file_size_start + self.file_size_sensitive_data_item_length;

        match FileSizeSensitiveDataItem::new(&self.buffer[file_size_start..file_size_end]) {
            Ok(file_size) => file_size,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn source_file_name(&self) -> Result<LengthValueObject<'a>, MetadataError> {
        let source_file_name_start = METADATA_FIXED_LENGTH + self.file_size_sensitive_data_item_length;
        let source_file_name_end = match self.buffer.get(source_file_name_start) {
            Some(source_file_name_length) => source_file_name_start + 1 + usize::from(*source_file_name_length),
            None => return Err(MetadataError::InvalidLength),
        };

        let source_file_name_buffer = match self.buffer.get(source_file_name_start..source_file_name_end) {
            Some(source_file_name_buffer) => source_file_name_buffer,
            None => return Err(MetadataError::InvalidLength),
        };

        match LengthValueObject::new(source_file_name_buffer) {
            Ok(source_file_name) => Ok(source_file_name),
            Err(_) => Err(MetadataError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn destination_file_name(&self) -> Result<LengthValueObject<'a>, MetadataError> {
        let source_file_name_start = METADATA_FIXED_LENGTH + self.file_size_sensitive_data_item_length;
        let source_file_name_end = match self.buffer.get(source_file_name_start) {
            Some(source_file_name_length) => source_file_name_start + 1 + usize::from(*source_file_name_length),
            None => return Err(MetadataError::InvalidLength),
        };
        let destination_file_name_start = source_file_name_end;
        let destination_file_name_end = match self.buffer.get(destination_file_name_start) {
            Some(destination_file_name_length) => destination_file_name_start + 1 + usize::from(*destination_file_name_length),
            None => return Err(MetadataError::InvalidLength),
        };

        let destination_file_name_buffer = match self.buffer.get(destination_file_name_start..destination_file_name_end) {
            Some(destination_file_name_buffer) => destination_file_name_buffer,
            None => return Err(MetadataError::InvalidLength),
        };

        match LengthValueObject::new(destination_file_name_buffer) {
            Ok(destination_file_name) => Ok(destination_file_name),
            Err(_) => Err(MetadataError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn options(&self) -> Result<TypeLengthValueObjects<'a>, MetadataError> {
        let source_file_name_start = METADATA_FIXED_LENGTH + self.file_size_sensitive_data_item_length;
        let source_file_name_end = match self.buffer.get(source_file_name_start) {
            Some(source_file_name_length) => source_file_name_start + 1 + usize::from(*source_file_name_length),
            None => return Err(MetadataError::InvalidLength),
        };
        let destination_file_name_start = source_file_name_end;
        let destination_file_name_end = match self.buffer.get(destination_file_name_start) {
            Some(destination_file_name_length) => destination_file_name_start + 1 + usize::from(*destination_file_name_length),
            None => return Err(MetadataError::InvalidLength),
        };
        let options_start = destination_file_name_end;

        match self.buffer.get(options_start..) {
            Some(options) => Ok(TypeLengthValueObjects::new(options)),
            None => Err(MetadataError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn into_file_size(self) -> FileSizeSensitiveDataItem<'a> {
        let file_size_start = METADATA_FIXED_LENGTH;
        let file_size_end = file_size_start + self.file_size_sensitive_data_item_length;

        match FileSizeSensitiveDataItem::new(&self.buffer[file_size_start..file_size_end]) {
            Ok(file_size) => file_size,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn into_source_file_name(self) -> Result<LengthValueObject<'a>, MetadataError> {
        let source_file_name_start = METADATA_FIXED_LENGTH + self.file_size_sensitive_data_item_length;
        let source_file_name_end = match self.buffer.get(source_file_name_start) {
            Some(source_file_name_length) => source_file_name_start + 1 + usize::from(*source_file_name_length),
            None => return Err(MetadataError::InvalidLength),
        };

        let source_file_name_buffer = match self.buffer.get(source_file_name_start..source_file_name_end) {
            Some(source_file_name_buffer) => source_file_name_buffer,
            None => return Err(MetadataError::InvalidLength),
        };

        match LengthValueObject::new(source_file_name_buffer) {
            Ok(source_file_name) => Ok(source_file_name),
            Err(_) => Err(MetadataError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn into_destination_file_name(self) -> Result<LengthValueObject<'a>, MetadataError> {
        let source_file_name_start = METADATA_FIXED_LENGTH + self.file_size_sensitive_data_item_length;
        let source_file_name_end = match self.buffer.get(source_file_name_start) {
            Some(source_file_name_length) => source_file_name_start + 1 + usize::from(*source_file_name_length),
            None => return Err(MetadataError::InvalidLength),
        };
        let destination_file_name_start = source_file_name_end;
        let destination_file_name_end = match self.buffer.get(destination_file_name_start) {
            Some(destination_file_name_length) => destination_file_name_start + 1 + usize::from(*destination_file_name_length),
            None => return Err(MetadataError::InvalidLength),
        };

        let destination_file_name_buffer = match self.buffer.get(destination_file_name_start..destination_file_name_end) {
            Some(destination_file_name_buffer) => destination_file_name_buffer,
            None => return Err(MetadataError::InvalidLength),
        };

        match LengthValueObject::new(destination_file_name_buffer) {
            Ok(destination_file_name) => Ok(destination_file_name),
            Err(_) => Err(MetadataError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::MetadataError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::metadata::Metadata;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;

    const OCTETS: [u8; 13] = [0x4F, 0x00, 0x00, 0x00, 0x09, 0x01, 0x61, 0x02, 0x62, 0x63, 0x05, 0x01, 0x07];

    #[test]
    fn reads_fields() {
        let buffer = OCTETS;
        let metadata = Metadata::new(&buffer, LargeFileFlag::SmallFile).unwrap();

        assert_eq!(metadata.buffer(), &OCTETS);
        assert_eq!(metadata.reserved_for_future_use(), 0);
        assert_eq!(metadata.closure_requested(), ClosureRequested::Requested);
        assert_eq!(metadata.checksum_type(), 15);
        assert_eq!(metadata.file_size().value(), 9);
        assert_eq!(metadata.source_file_name().unwrap().value(), b"a");
        assert_eq!(metadata.destination_file_name().unwrap().value(), b"bc");
        assert_eq!(metadata.options().unwrap().count(), 1);
        assert_eq!(metadata.validate(), Ok(()));
    }

    #[test]
    fn reads_omitted_file_names() {
        let buffer = [0u8; 11];
        let metadata = Metadata::new(&buffer, LargeFileFlag::LargeFile).unwrap();

        assert_eq!(metadata.source_file_name().unwrap().value(), &[]);
        assert_eq!(metadata.destination_file_name().unwrap().value(), &[]);
        assert_eq!(metadata.options().unwrap().count(), 0);
        assert_eq!(metadata.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&[u8], MetadataError); 5] = [
            (&[0x80, 0, 0, 0, 0, 0, 0], MetadataError::InvalidReservedForFutureUse),
            (&[0x10, 0, 0, 0, 0, 0, 0], MetadataError::InvalidReservedForFutureUse),
            (&[0x00, 0, 0, 0, 0, 2, 0], MetadataError::InvalidLength),
            (&[0x00, 0, 0, 0, 0, 0, 1], MetadataError::InvalidLength),
            (&[0x00, 0, 0, 0, 0, 0, 0, 5], MetadataError::InvalidLength),
        ];

        for (buffer, expected) in cases {
            assert_eq!(Metadata::new(buffer, LargeFileFlag::SmallFile).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(Metadata::new(&[0u8; 0], LargeFileFlag::SmallFile).err(), Some(MetadataError::InvalidLength));
        assert_eq!(Metadata::new(&[0u8; 6], LargeFileFlag::SmallFile).err(), Some(MetadataError::InvalidLength));
        assert_eq!(Metadata::new(&[0u8; 10], LargeFileFlag::LargeFile).err(), Some(MetadataError::InvalidLength));
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let buffer = OCTETS;
            let file_size = Metadata::new(&buffer, LargeFileFlag::SmallFile).unwrap().into_file_size();
            let expected_buffer = OCTETS;

            assert_eq!(file_size.buffer(), Metadata::new(&expected_buffer, LargeFileFlag::SmallFile).unwrap().file_size().buffer());
        }

        {
            let buffer = OCTETS;
            let source_file_name = Metadata::new(&buffer, LargeFileFlag::SmallFile).unwrap().into_source_file_name().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(source_file_name.buffer(), Metadata::new(&expected_buffer, LargeFileFlag::SmallFile).unwrap().source_file_name().unwrap().buffer());
        }

        {
            let buffer = OCTETS;
            let destination_file_name = Metadata::new(&buffer, LargeFileFlag::SmallFile).unwrap().into_destination_file_name().unwrap();
            let expected_buffer = OCTETS;

            assert_eq!(destination_file_name.buffer(), Metadata::new(&expected_buffer, LargeFileFlag::SmallFile).unwrap().destination_file_name().unwrap().buffer());
        }
    }
}
