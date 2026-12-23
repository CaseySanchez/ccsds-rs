pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitHeaderError;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;

use core::unreachable;

use ccsds_time_code_rs::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCodeError;
use ccsds_time_code_rs::ccsds_unsegmented_time_code::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCode;
use ccsds_time_code_rs::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM;
use ccsds_time_code_rs::ccsds_unsegmented_time_code::time_code_preamble_field::TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM;
use ccsds_time_code_rs::ccsds_unsegmented_time_code::time_code_preamble_field::time_code_preamble_field::TimeCodePreambleField;
use ccsds_time_code_rs::time_code_field::time_code_preamble_field::TimeCodePreambleFieldExtension;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::LENGTH_OF_SUPPLEMENTARY_DATA_MAXIMUM;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::TIME_TAG_START;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::VERSION_NUMBER_META_AMS;

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetaAmsProtocolDataUnitHeader<'a> {
    buffer: &'a [u8],
}

impl<'a> MetaAmsProtocolDataUnitHeader<'a> {
    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn new(buffer: &'a [u8]) -> Result<Self, MetaAmsProtocolDataUnitHeaderError> {
        match Self::length(buffer) {
            Ok(length) if length == buffer.len() => Ok(Self { buffer }),
            Ok(_) => Err(MetaAmsProtocolDataUnitHeaderError::InvalidLength),
            Err(meta_ams_protocol_data_unit_header_error) => Err(meta_ams_protocol_data_unit_header_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn length(buffer: &[u8]) -> Result<usize, MetaAmsProtocolDataUnitHeaderError> {
        let time_code_preamble_field = match buffer.get(TIME_TAG_START..) {
            Some(time_code_preamble_field) if !time_code_preamble_field.is_empty() => time_code_preamble_field,
            _ => return Err(MetaAmsProtocolDataUnitHeaderError::InvalidLength),
        };

        let mut time_code_preamble_field_extension = 0u8;

        time_code_preamble_field_extension |= (time_code_preamble_field[0] & 0b1000_0000) >> 7;

        let time_code_preamble_field_length = match TimeCodePreambleFieldExtension::try_from(time_code_preamble_field_extension) {
            Ok(TimeCodePreambleFieldExtension::NotExtended) => TIME_CODE_PREAMBLE_FIELD_LENGTH_MINIMUM,
            Ok(TimeCodePreambleFieldExtension::Extended) => TIME_CODE_PREAMBLE_FIELD_LENGTH_MAXIMUM,
            Err(_) => unreachable!(),
        };

        let time_code_preamble_field = match time_code_preamble_field.get(..time_code_preamble_field_length) {
            Some(time_code_preamble_field) => time_code_preamble_field,
            None => return Err(MetaAmsProtocolDataUnitHeaderError::InvalidLength),
        };

        let time_code_preamble_field = match TimeCodePreambleField::new(time_code_preamble_field) {
            Ok(time_code_preamble_field) => time_code_preamble_field,
            Err(time_code_preamble_field_error) => return Err(MetaAmsProtocolDataUnitHeaderError::CcsdsUnsegmentedTimeCodeError(CcsdsUnsegmentedTimeCodeError::TimeCodePreambleFieldError(time_code_preamble_field_error))),
        };

        Ok(TIME_TAG_START + time_code_preamble_field_length + time_code_preamble_field.basic_time_unit_length() + time_code_preamble_field.fractional_time_unit_length())
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn validate(&self) -> Result<(), MetaAmsProtocolDataUnitHeaderError> {
        if self.version_number() != VERSION_NUMBER_META_AMS {
            return Err(MetaAmsProtocolDataUnitHeaderError::InvalidVersionNumber);
        }

        if let MetaAmsProtocolDataUnitType::Reserved(_) = self.meta_ams_protocol_data_unit_type() {
            return Err(MetaAmsProtocolDataUnitHeaderError::InvalidMetaAmsProtocolDataUnitType);
        }

        if self.length_of_supplementary_data() > LENGTH_OF_SUPPLEMENTARY_DATA_MAXIMUM {
            return Err(MetaAmsProtocolDataUnitHeaderError::InvalidLengthOfSupplementaryData);
        }

        let time_tag = match self.time_tag() {
            Ok(time_tag) => time_tag,
            Err(meta_ams_protocol_data_unit_header_error) => return Err(meta_ams_protocol_data_unit_header_error),
        };

        if let Err(ccsds_unsegmented_time_code_error) = time_tag.validate() {
            return Err(MetaAmsProtocolDataUnitHeaderError::CcsdsUnsegmentedTimeCodeError(ccsds_unsegmented_time_code_error));
        }

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn version_number(&self) -> u8 {
        let mut version_number = 0u8;

        version_number |= (self.buffer[0] & 0b1100_0000) >> 6;

        version_number
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn checksum_flag(&self) -> bool {
        let mut checksum_flag = 0u8;

        checksum_flag |= self.buffer[0] & 0b0010_0000;

        checksum_flag != 0
    }

    /// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
    pub fn meta_ams_protocol_data_unit_type(&self) -> MetaAmsProtocolDataUnitType {
        let mut meta_ams_protocol_data_unit_type = 0u8;

        meta_ams_protocol_data_unit_type |= self.buffer[0] & 0b0001_1111;

        MetaAmsProtocolDataUnitType::from(meta_ams_protocol_data_unit_type)
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn senders_venture_number(&self) -> u8 {
        let mut senders_venture_number = 0u8;

        senders_venture_number |= self.buffer[1];

        senders_venture_number
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn senders_unit_number(&self) -> u16 {
        let mut senders_unit_number = 0u16;

        senders_unit_number |= (self.buffer[2] as u16) << 8;
        senders_unit_number |= self.buffer[3] as u16;

        senders_unit_number
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn senders_role_number(&self) -> u8 {
        let mut senders_role_number = 0u8;

        senders_role_number |= self.buffer[4];

        senders_role_number
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn length_of_digital_signature(&self) -> u8 {
        let mut length_of_digital_signature = 0u8;

        length_of_digital_signature |= self.buffer[5];

        length_of_digital_signature
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn length_of_supplementary_data(&self) -> u16 {
        let mut length_of_supplementary_data = 0u16;

        length_of_supplementary_data |= (self.buffer[6] as u16) << 8;
        length_of_supplementary_data |= self.buffer[7] as u16;

        length_of_supplementary_data
    }

    /// CCSDS 735.1-B-1 - 5.1.3 Meta-AMS Reference Values
    pub fn reference(&self) -> u32 {
        let mut reference = 0u32;

        reference |= (self.buffer[8] as u32) << 24;
        reference |= (self.buffer[9] as u32) << 16;
        reference |= (self.buffer[10] as u32) << 8;
        reference |= self.buffer[11] as u32;

        reference
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn time_tag(&self) -> Result<CcsdsUnsegmentedTimeCode<'a>, MetaAmsProtocolDataUnitHeaderError> {
        let time_tag_start = TIME_TAG_START;
        let time_tag_end = self.buffer.len();

        match CcsdsUnsegmentedTimeCode::new(&self.buffer[time_tag_start..time_tag_end]) {
            Ok(time_tag) => Ok(time_tag),
            Err(ccsds_unsegmented_time_code_error) => Err(MetaAmsProtocolDataUnitHeaderError::CcsdsUnsegmentedTimeCodeError(ccsds_unsegmented_time_code_error)),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn into_time_tag(self) -> Result<CcsdsUnsegmentedTimeCode<'a>, MetaAmsProtocolDataUnitHeaderError> {
        let time_tag_start = TIME_TAG_START;
        let time_tag_end = self.buffer.len();

        match CcsdsUnsegmentedTimeCode::new(&self.buffer[time_tag_start..time_tag_end]) {
            Ok(time_tag) => Ok(time_tag),
            Err(ccsds_unsegmented_time_code_error) => Err(MetaAmsProtocolDataUnitHeaderError::CcsdsUnsegmentedTimeCodeError(ccsds_unsegmented_time_code_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use ccsds_time_code_rs::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCodeError;
    use ccsds_time_code_rs::ccsds_unsegmented_time_code::time_code_preamble_field::TimeCodePreambleFieldError;

    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitHeaderError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitHeader;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::meta_ams_protocol_data_unit_header_mut::MetaAmsProtocolDataUnitHeaderMut;

    const HEADER: [u8; 14] = [0b0000_0001, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0b0001_0000, 0x2A];

    #[test]
    fn reads_each_field() {
        let mut buffer = HEADER;
        let mut meta_ams_protocol_data_unit_header_mut = MetaAmsProtocolDataUnitHeaderMut::new(&mut buffer).unwrap();

        assert_eq!(meta_ams_protocol_data_unit_header_mut.set_version_number(0), Ok(()));
        meta_ams_protocol_data_unit_header_mut.set_checksum_flag(true);
        assert_eq!(meta_ams_protocol_data_unit_header_mut.set_meta_ams_protocol_data_unit_type(MetaAmsProtocolDataUnitType::ModuleStatus), Ok(()));
        meta_ams_protocol_data_unit_header_mut.set_senders_venture_number(0x12);
        meta_ams_protocol_data_unit_header_mut.set_senders_unit_number(0x3456);
        meta_ams_protocol_data_unit_header_mut.set_senders_role_number(0x78);
        meta_ams_protocol_data_unit_header_mut.set_length_of_digital_signature(0xFF);
        meta_ams_protocol_data_unit_header_mut.set_length_of_supplementary_data(4095);
        meta_ams_protocol_data_unit_header_mut.set_reference(0x9ABC_DEF0);

        let meta_ams_protocol_data_unit_header = MetaAmsProtocolDataUnitHeader::new(&buffer).unwrap();

        assert_eq!(meta_ams_protocol_data_unit_header.version_number(), 0);
        assert!(meta_ams_protocol_data_unit_header.checksum_flag());
        assert_eq!(meta_ams_protocol_data_unit_header.meta_ams_protocol_data_unit_type(), MetaAmsProtocolDataUnitType::ModuleStatus);
        assert_eq!(meta_ams_protocol_data_unit_header.senders_venture_number(), 0x12);
        assert_eq!(meta_ams_protocol_data_unit_header.senders_unit_number(), 0x3456);
        assert_eq!(meta_ams_protocol_data_unit_header.senders_role_number(), 0x78);
        assert_eq!(meta_ams_protocol_data_unit_header.length_of_digital_signature(), 0xFF);
        assert_eq!(meta_ams_protocol_data_unit_header.length_of_supplementary_data(), 4095);
        assert_eq!(meta_ams_protocol_data_unit_header.reference(), 0x9ABC_DEF0);
        assert_eq!(meta_ams_protocol_data_unit_header.time_tag().unwrap().time_specification_field().basic_time_unit(), 0x2A);
        assert_eq!(meta_ams_protocol_data_unit_header.validate(), Ok(()));
    }

    #[test]
    fn computes_length_from_time_tag() {
        let extended = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0b1001_1101, 0b0010_0000, 0, 0, 0, 0, 0, 0, 0, 0];

        assert_eq!(MetaAmsProtocolDataUnitHeader::length(&HEADER), Ok(14));
        assert_eq!(MetaAmsProtocolDataUnitHeader::length(&[HEADER.as_slice(), &[0xFF]].concat()), Ok(14));
        assert_eq!(MetaAmsProtocolDataUnitHeader::length(&extended), Ok(20));
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(MetaAmsProtocolDataUnitHeader::new(&HEADER[..12]).err(), Some(MetaAmsProtocolDataUnitHeaderError::InvalidLength));
        assert_eq!(MetaAmsProtocolDataUnitHeader::new(&HEADER[..13]).err(), Some(MetaAmsProtocolDataUnitHeaderError::InvalidLength));
        assert_eq!(MetaAmsProtocolDataUnitHeader::new(&[0u8; 15]).err(), Some(MetaAmsProtocolDataUnitHeaderError::InvalidLength));
        assert_eq!(MetaAmsProtocolDataUnitHeader::new(&[0u8; 13][..13]).err(), Some(MetaAmsProtocolDataUnitHeaderError::InvalidLength));
    }

    #[test]
    fn rejects_nonconforming_fields() {
        let mut version_number = HEADER;
        version_number[0] |= 0b0100_0000;
        assert_eq!(MetaAmsProtocolDataUnitHeader::new(&version_number).unwrap().validate(), Err(MetaAmsProtocolDataUnitHeaderError::InvalidVersionNumber));

        let mut meta_ams_protocol_data_unit_type = HEADER;
        meta_ams_protocol_data_unit_type[0] = 0b0000_1011;
        assert_eq!(MetaAmsProtocolDataUnitHeader::new(&meta_ams_protocol_data_unit_type).unwrap().validate(), Err(MetaAmsProtocolDataUnitHeaderError::InvalidMetaAmsProtocolDataUnitType));

        let mut length_of_supplementary_data = HEADER;
        length_of_supplementary_data[6] = 0x10;
        assert_eq!(MetaAmsProtocolDataUnitHeader::new(&length_of_supplementary_data).unwrap().validate(), Err(MetaAmsProtocolDataUnitHeaderError::InvalidLengthOfSupplementaryData));

        let mut time_code_identification = HEADER;
        time_code_identification[12] = 0b0111_0000;
        assert_eq!(MetaAmsProtocolDataUnitHeader::new(&time_code_identification).unwrap().validate(), Err(MetaAmsProtocolDataUnitHeaderError::CcsdsUnsegmentedTimeCodeError(CcsdsUnsegmentedTimeCodeError::TimeCodePreambleFieldError(TimeCodePreambleFieldError::InvalidTimeCodeIdentification))));
    }

    #[test]
    fn returns_buffer() {
        let buffer = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0b0001_1101, 0, 0, 0, 0, 0];

        assert_eq!(MetaAmsProtocolDataUnitHeader::new(&buffer).unwrap().buffer(), &buffer[..]);
    }

    #[test]
    fn into_subfields_outlive_meta_ams_protocol_data_unit_header() {
        let buffer = HEADER;
        let time_tag = MetaAmsProtocolDataUnitHeader::new(&buffer).unwrap().into_time_tag().unwrap();

        assert_eq!(time_tag.buffer(), &[0b0001_0000, 0x2A][..]);
    }
}
