pub use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::MetadataError;

use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::CHECKSUM_TYPE_MAXIMUM;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::METADATA_FIXED_LENGTH;
use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item::FileSizeSensitiveDataItem;
use crate::protocol_data_unit::file_size_sensitive_data_item::file_size_sensitive_data_item_mut::FileSizeSensitiveDataItemMut;
use crate::protocol_data_unit::length_value_object::LENGTH_VALUE_OBJECT_MINIMUM_LENGTH;
use crate::protocol_data_unit::length_value_object::length_value_object::LengthValueObject;
use crate::protocol_data_unit::length_value_object::length_value_object_mut::LengthValueObjectMut;
use crate::protocol_data_unit::type_length_value_object::type_length_value_objects::TypeLengthValueObjects;
use crate::protocol_data_unit::type_length_value_object::type_length_value_objects_mut::TypeLengthValueObjectsMut;

/// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
pub struct MetadataMut<'a> {
    buffer: &'a mut [u8],
    file_size_sensitive_data_item_length: usize,
}

impl<'a> MetadataMut<'a> {
    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn new(buffer: &'a mut [u8], large_file_flag: LargeFileFlag) -> Result<Self, MetadataError> {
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
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn set_closure_requested(&mut self, closure_requested: ClosureRequested) {
        self.buffer[0] = (self.buffer[0] & 0b1011_1111) | (u8::from(closure_requested) << 6);
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn checksum_type(&self) -> u8 {
        let mut checksum_type = 0u8;

        checksum_type |= self.buffer[0] & 0b0000_1111;

        checksum_type
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn set_checksum_type(&mut self, checksum_type: u8) -> Result<(), MetadataError> {
        if checksum_type > CHECKSUM_TYPE_MAXIMUM {
            return Err(MetadataError::InvalidChecksumType);
        }

        self.buffer[0] = (self.buffer[0] & 0b1111_0000) | checksum_type;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn file_size(&self) -> FileSizeSensitiveDataItem<'_> {
        let file_size_start = METADATA_FIXED_LENGTH;
        let file_size_end = file_size_start + self.file_size_sensitive_data_item_length;

        match FileSizeSensitiveDataItem::new(&self.buffer[file_size_start..file_size_end]) {
            Ok(file_size) => file_size,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn file_size_mut(&mut self) -> FileSizeSensitiveDataItemMut<'_> {
        let file_size_start = METADATA_FIXED_LENGTH;
        let file_size_end = file_size_start + self.file_size_sensitive_data_item_length;

        match FileSizeSensitiveDataItemMut::new(&mut self.buffer[file_size_start..file_size_end]) {
            Ok(file_size) => file_size,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn source_file_name(&self) -> Result<LengthValueObject<'_>, MetadataError> {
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
    pub fn source_file_name_mut(&mut self) -> Result<LengthValueObjectMut<'_>, MetadataError> {
        let source_file_name_start = METADATA_FIXED_LENGTH + self.file_size_sensitive_data_item_length;
        let source_file_name_end = match self.buffer.get(source_file_name_start) {
            Some(source_file_name_length) => source_file_name_start + 1 + usize::from(*source_file_name_length),
            None => return Err(MetadataError::InvalidLength),
        };

        let source_file_name_buffer = match self.buffer.get_mut(source_file_name_start..source_file_name_end) {
            Some(source_file_name_buffer) => source_file_name_buffer,
            None => return Err(MetadataError::InvalidLength),
        };

        match LengthValueObjectMut::new(source_file_name_buffer) {
            Ok(source_file_name) => Ok(source_file_name),
            Err(_) => Err(MetadataError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn set_source_file_name(&mut self, source_file_name: &[u8]) -> Result<(), MetadataError> {
        let source_file_name_length = match u8::try_from(source_file_name.len()) {
            Ok(source_file_name_length) => source_file_name_length,
            Err(_) => return Err(MetadataError::InvalidLength),
        };

        let source_file_name_start = METADATA_FIXED_LENGTH + self.file_size_sensitive_data_item_length;
        let value_start = source_file_name_start + 1;
        let value_end = value_start + source_file_name.len();

        match self.buffer.get_mut(value_start..value_end) {
            Some(value) => value.copy_from_slice(source_file_name),
            None => return Err(MetadataError::InvalidLength),
        }

        self.buffer[source_file_name_start] = source_file_name_length;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn destination_file_name(&self) -> Result<LengthValueObject<'_>, MetadataError> {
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
    pub fn destination_file_name_mut(&mut self) -> Result<LengthValueObjectMut<'_>, MetadataError> {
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

        let destination_file_name_buffer = match self.buffer.get_mut(destination_file_name_start..destination_file_name_end) {
            Some(destination_file_name_buffer) => destination_file_name_buffer,
            None => return Err(MetadataError::InvalidLength),
        };

        match LengthValueObjectMut::new(destination_file_name_buffer) {
            Ok(destination_file_name) => Ok(destination_file_name),
            Err(_) => Err(MetadataError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn set_destination_file_name(&mut self, destination_file_name: &[u8]) -> Result<(), MetadataError> {
        let destination_file_name_length = match u8::try_from(destination_file_name.len()) {
            Ok(destination_file_name_length) => destination_file_name_length,
            Err(_) => return Err(MetadataError::InvalidLength),
        };

        let source_file_name_start = METADATA_FIXED_LENGTH + self.file_size_sensitive_data_item_length;
        let source_file_name_end = match self.buffer.get(source_file_name_start) {
            Some(source_file_name_length) => source_file_name_start + 1 + usize::from(*source_file_name_length),
            None => return Err(MetadataError::InvalidLength),
        };
        let destination_file_name_start = source_file_name_end;
        let value_start = destination_file_name_start + 1;
        let value_end = value_start + destination_file_name.len();

        match self.buffer.get_mut(value_start..value_end) {
            Some(value) => value.copy_from_slice(destination_file_name),
            None => return Err(MetadataError::InvalidLength),
        }

        self.buffer[destination_file_name_start] = destination_file_name_length;

        Ok(())
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn options(&self) -> Result<TypeLengthValueObjects<'_>, MetadataError> {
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
    pub fn options_mut(&mut self) -> Result<TypeLengthValueObjectsMut<'_>, MetadataError> {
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

        match self.buffer.get_mut(options_start..) {
            Some(options) => Ok(TypeLengthValueObjectsMut::new(options)),
            None => Err(MetadataError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn into_file_size_mut(self) -> FileSizeSensitiveDataItemMut<'a> {
        let file_size_start = METADATA_FIXED_LENGTH;
        let file_size_end = file_size_start + self.file_size_sensitive_data_item_length;

        let buffer = self.buffer;

        match FileSizeSensitiveDataItemMut::new(&mut buffer[file_size_start..file_size_end]) {
            Ok(file_size) => file_size,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn into_source_file_name_mut(self) -> Result<LengthValueObjectMut<'a>, MetadataError> {
        let source_file_name_start = METADATA_FIXED_LENGTH + self.file_size_sensitive_data_item_length;
        let source_file_name_end = match self.buffer.get(source_file_name_start) {
            Some(source_file_name_length) => source_file_name_start + 1 + usize::from(*source_file_name_length),
            None => return Err(MetadataError::InvalidLength),
        };

        let buffer = self.buffer;

        let source_file_name_buffer = match buffer.get_mut(source_file_name_start..source_file_name_end) {
            Some(source_file_name_buffer) => source_file_name_buffer,
            None => return Err(MetadataError::InvalidLength),
        };

        match LengthValueObjectMut::new(source_file_name_buffer) {
            Ok(source_file_name) => Ok(source_file_name),
            Err(_) => Err(MetadataError::InvalidLength),
        }
    }

    /// CCSDS 727.0-B-5 - 5.2.5 Metadata PDU
    pub fn into_destination_file_name_mut(self) -> Result<LengthValueObjectMut<'a>, MetadataError> {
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

        let buffer = self.buffer;

        let destination_file_name_buffer = match buffer.get_mut(destination_file_name_start..destination_file_name_end) {
            Some(destination_file_name_buffer) => destination_file_name_buffer,
            None => return Err(MetadataError::InvalidLength),
        };

        match LengthValueObjectMut::new(destination_file_name_buffer) {
            Ok(destination_file_name) => Ok(destination_file_name),
            Err(_) => Err(MetadataError::InvalidLength),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::ClosureRequested;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::MetadataError;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::file_directive::metadata::metadata_mut::MetadataMut;
    use crate::protocol_data_unit::cfdp_protocol_data_unit::protocol_data_unit_header::LargeFileFlag;

    const OCTETS: [u8; 13] = [0x4F, 0x00, 0x00, 0x00, 0x09, 0x01, 0x61, 0x02, 0x62, 0x63, 0x05, 0x01, 0x07];

    #[test]
    fn reads_fields() {
        let mut buffer = OCTETS;
        let metadata = MetadataMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap();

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
        let mut buffer = [0u8; 11];
        let metadata = MetadataMut::new(&mut buffer, LargeFileFlag::LargeFile).unwrap();

        assert_eq!(metadata.source_file_name().unwrap().value(), &[]);
        assert_eq!(metadata.destination_file_name().unwrap().value(), &[]);
        assert_eq!(metadata.options().unwrap().count(), 0);
        assert_eq!(metadata.validate(), Ok(()));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let cases: [(&mut [u8], MetadataError); 5] = [
            (&mut [0x80, 0, 0, 0, 0, 0, 0], MetadataError::InvalidReservedForFutureUse),
            (&mut [0x10, 0, 0, 0, 0, 0, 0], MetadataError::InvalidReservedForFutureUse),
            (&mut [0x00, 0, 0, 0, 0, 2, 0], MetadataError::InvalidLength),
            (&mut [0x00, 0, 0, 0, 0, 0, 1], MetadataError::InvalidLength),
            (&mut [0x00, 0, 0, 0, 0, 0, 0, 5], MetadataError::InvalidLength),
        ];

        for (buffer, expected) in cases {
            assert_eq!(MetadataMut::new(buffer, LargeFileFlag::SmallFile).unwrap().validate(), Err(expected));
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        assert_eq!(MetadataMut::new(&mut [0u8; 0], LargeFileFlag::SmallFile).err(), Some(MetadataError::InvalidLength));
        assert_eq!(MetadataMut::new(&mut [0u8; 6], LargeFileFlag::SmallFile).err(), Some(MetadataError::InvalidLength));
        assert_eq!(MetadataMut::new(&mut [0u8; 10], LargeFileFlag::LargeFile).err(), Some(MetadataError::InvalidLength));
    }

    #[test]
    fn writes_octets_in_place() {
        let mut buffer = [0u8; 13];
        let mut metadata = MetadataMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap();

        metadata.buffer_mut().copy_from_slice(&OCTETS);

        assert_eq!(metadata.buffer(), &OCTETS);
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn writes_fields() {
        let mut buffer = [0u8; 13];
        let mut metadata = MetadataMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap();

        metadata.set_closure_requested(ClosureRequested::Requested);
        assert_eq!(metadata.set_checksum_type(16), Err(MetadataError::InvalidChecksumType));
        assert_eq!(metadata.set_checksum_type(15), Ok(()));
        assert_eq!(metadata.file_size_mut().set_value(9), Ok(()));
        assert_eq!(metadata.set_source_file_name(&[0; 9]), Err(MetadataError::InvalidLength));
        assert_eq!(metadata.set_source_file_name(&[0; 256]), Err(MetadataError::InvalidLength));
        assert_eq!(metadata.set_source_file_name(b"x"), Ok(()));
        metadata.source_file_name_mut().unwrap().value_mut().copy_from_slice(b"a");
        assert_eq!(metadata.set_destination_file_name(b"xx"), Ok(()));
        metadata.destination_file_name_mut().unwrap().value_mut().copy_from_slice(b"bc");
        assert!(metadata.options_mut().unwrap().push(5, &[7]).is_ok());
        assert_eq!(buffer, OCTETS);
    }

    #[test]
    fn into_subfields_outlive_view() {
        {
            let mut buffer = OCTETS;
            let file_size = MetadataMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap().into_file_size_mut();
            let mut expected_buffer = OCTETS;

            assert_eq!(file_size.buffer(), MetadataMut::new(&mut expected_buffer, LargeFileFlag::SmallFile).unwrap().file_size().buffer());
        }

        {
            let mut buffer = OCTETS;
            let source_file_name = MetadataMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap().into_source_file_name_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(source_file_name.buffer(), MetadataMut::new(&mut expected_buffer, LargeFileFlag::SmallFile).unwrap().source_file_name().unwrap().buffer());
        }

        {
            let mut buffer = OCTETS;
            let destination_file_name = MetadataMut::new(&mut buffer, LargeFileFlag::SmallFile).unwrap().into_destination_file_name_mut().unwrap();
            let mut expected_buffer = OCTETS;

            assert_eq!(destination_file_name.buffer(), MetadataMut::new(&mut expected_buffer, LargeFileFlag::SmallFile).unwrap().destination_file_name().unwrap().buffer());
        }
    }
}
