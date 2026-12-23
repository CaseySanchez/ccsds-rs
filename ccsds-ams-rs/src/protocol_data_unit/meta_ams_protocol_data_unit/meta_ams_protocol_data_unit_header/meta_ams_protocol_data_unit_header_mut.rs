pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitHeaderError;
pub use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;

use ccsds_time_code_rs::ccsds_unsegmented_time_code::ccsds_unsegmented_time_code::CcsdsUnsegmentedTimeCode;
use ccsds_time_code_rs::ccsds_unsegmented_time_code::ccsds_unsegmented_time_code_mut::CcsdsUnsegmentedTimeCodeMut;

use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::LENGTH_OF_SUPPLEMENTARY_DATA_MAXIMUM;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::META_AMS_PROTOCOL_DATA_UNIT_TYPE_MAXIMUM;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::TIME_TAG_START;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::VERSION_NUMBER_MAXIMUM;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::VERSION_NUMBER_META_AMS;
use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitHeader;

/// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
pub struct MetaAmsProtocolDataUnitHeaderMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> MetaAmsProtocolDataUnitHeaderMut<'a> {
    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, MetaAmsProtocolDataUnitHeaderError> {
        match MetaAmsProtocolDataUnitHeader::length(buffer) {
            Ok(length) if length == buffer.len() => Ok(Self { buffer }),
            Ok(_) => Err(MetaAmsProtocolDataUnitHeaderError::InvalidLength),
            Err(meta_ams_protocol_data_unit_header_error) => Err(meta_ams_protocol_data_unit_header_error),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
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
    pub fn time_tag(&self) -> Result<CcsdsUnsegmentedTimeCode<'_>, MetaAmsProtocolDataUnitHeaderError> {
        let time_tag_start = TIME_TAG_START;
        let time_tag_end = self.buffer.len();

        match CcsdsUnsegmentedTimeCode::new(&self.buffer[time_tag_start..time_tag_end]) {
            Ok(time_tag) => Ok(time_tag),
            Err(ccsds_unsegmented_time_code_error) => Err(MetaAmsProtocolDataUnitHeaderError::CcsdsUnsegmentedTimeCodeError(ccsds_unsegmented_time_code_error)),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn time_tag_mut(&mut self) -> Result<CcsdsUnsegmentedTimeCodeMut<'_>, MetaAmsProtocolDataUnitHeaderError> {
        let time_tag_start = TIME_TAG_START;
        let time_tag_end = self.buffer.len();

        match CcsdsUnsegmentedTimeCodeMut::new(&mut self.buffer[time_tag_start..time_tag_end]) {
            Ok(time_tag) => Ok(time_tag),
            Err(ccsds_unsegmented_time_code_error) => Err(MetaAmsProtocolDataUnitHeaderError::CcsdsUnsegmentedTimeCodeError(ccsds_unsegmented_time_code_error)),
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn set_version_number(&mut self, version_number: u8) -> Result<(), MetaAmsProtocolDataUnitHeaderError> {
        if version_number > VERSION_NUMBER_MAXIMUM {
            return Err(MetaAmsProtocolDataUnitHeaderError::InvalidVersionNumber);
        }

        self.buffer[0] &= !0b1100_0000;
        self.buffer[0] |= (version_number << 6) & 0b1100_0000;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn set_checksum_flag(&mut self, checksum_flag: bool) {
        if checksum_flag {
            self.buffer[0] |= 0b0010_0000;
        } else {
            self.buffer[0] &= !0b0010_0000;
        }
    }

    /// CCSDS 735.1-B-1 - 5.1.2 Meta-AMS Protocol Data Unit Types
    pub fn set_meta_ams_protocol_data_unit_type(&mut self, meta_ams_protocol_data_unit_type: MetaAmsProtocolDataUnitType) -> Result<(), MetaAmsProtocolDataUnitHeaderError> {
        let meta_ams_protocol_data_unit_type = u8::from(meta_ams_protocol_data_unit_type);

        if meta_ams_protocol_data_unit_type > META_AMS_PROTOCOL_DATA_UNIT_TYPE_MAXIMUM {
            return Err(MetaAmsProtocolDataUnitHeaderError::InvalidMetaAmsProtocolDataUnitType);
        }

        self.buffer[0] &= !0b0001_1111;
        self.buffer[0] |= meta_ams_protocol_data_unit_type & 0b0001_1111;

        Ok(())
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn set_senders_venture_number(&mut self, senders_venture_number: u8) {
        self.buffer[1] = senders_venture_number;
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn set_senders_unit_number(&mut self, senders_unit_number: u16) {
        self.buffer[2] = (senders_unit_number >> 8) as u8;
        self.buffer[3] = senders_unit_number as u8;
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn set_senders_role_number(&mut self, senders_role_number: u8) {
        self.buffer[4] = senders_role_number;
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn set_length_of_digital_signature(&mut self, length_of_digital_signature: u8) {
        self.buffer[5] = length_of_digital_signature;
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn set_length_of_supplementary_data(&mut self, length_of_supplementary_data: u16) {
        self.buffer[6] = (length_of_supplementary_data >> 8) as u8;
        self.buffer[7] = length_of_supplementary_data as u8;
    }

    /// CCSDS 735.1-B-1 - 5.1.3 Meta-AMS Reference Values
    pub fn set_reference(&mut self, reference: u32) {
        self.buffer[8] = (reference >> 24) as u8;
        self.buffer[9] = (reference >> 16) as u8;
        self.buffer[10] = (reference >> 8) as u8;
        self.buffer[11] = reference as u8;
    }

    /// CCSDS 735.1-B-1 - 5.1.1 Meta-AMS Protocol Data Unit Format
    pub fn into_time_tag_mut(self) -> Result<CcsdsUnsegmentedTimeCodeMut<'a>, MetaAmsProtocolDataUnitHeaderError> {
        let time_tag_start = TIME_TAG_START;
        let buffer = self.buffer;

        let time_tag_end = buffer.len();

        match CcsdsUnsegmentedTimeCodeMut::new(&mut buffer[time_tag_start..time_tag_end]) {
            Ok(time_tag) => Ok(time_tag),
            Err(ccsds_unsegmented_time_code_error) => Err(MetaAmsProtocolDataUnitHeaderError::CcsdsUnsegmentedTimeCodeError(ccsds_unsegmented_time_code_error)),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitHeaderError;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::MetaAmsProtocolDataUnitType;
    use crate::protocol_data_unit::meta_ams_protocol_data_unit::meta_ams_protocol_data_unit_header::meta_ams_protocol_data_unit_header_mut::MetaAmsProtocolDataUnitHeaderMut;

    const HEADER: [u8; 14] = [0b0000_0001, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0b0001_0000, 0x2A];

    #[test]
    fn writes_each_field() {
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

        assert_eq!(meta_ams_protocol_data_unit_header_mut.version_number(), 0);
        assert!(meta_ams_protocol_data_unit_header_mut.checksum_flag());
        assert_eq!(meta_ams_protocol_data_unit_header_mut.meta_ams_protocol_data_unit_type(), MetaAmsProtocolDataUnitType::ModuleStatus);
        assert_eq!(meta_ams_protocol_data_unit_header_mut.senders_venture_number(), 0x12);
        assert_eq!(meta_ams_protocol_data_unit_header_mut.senders_unit_number(), 0x3456);
        assert_eq!(meta_ams_protocol_data_unit_header_mut.senders_role_number(), 0x78);
        assert_eq!(meta_ams_protocol_data_unit_header_mut.length_of_digital_signature(), 0xFF);
        assert_eq!(meta_ams_protocol_data_unit_header_mut.length_of_supplementary_data(), 4095);
        assert_eq!(meta_ams_protocol_data_unit_header_mut.reference(), 0x9ABC_DEF0);
    }

    #[test]
    fn rejects_out_of_range_values() {
        let mut buffer = HEADER;
        let mut meta_ams_protocol_data_unit_header_mut = MetaAmsProtocolDataUnitHeaderMut::new(&mut buffer).unwrap();

        assert_eq!(meta_ams_protocol_data_unit_header_mut.set_version_number(4), Err(MetaAmsProtocolDataUnitHeaderError::InvalidVersionNumber));
        assert_eq!(meta_ams_protocol_data_unit_header_mut.set_meta_ams_protocol_data_unit_type(MetaAmsProtocolDataUnitType::Reserved(32)), Err(MetaAmsProtocolDataUnitHeaderError::InvalidMetaAmsProtocolDataUnitType));
    }

    #[test]
    fn writes_time_tag() {
        let mut buffer = HEADER;
        let mut meta_ams_protocol_data_unit_header_mut = MetaAmsProtocolDataUnitHeaderMut::new(&mut buffer).unwrap();

        meta_ams_protocol_data_unit_header_mut.time_tag_mut().unwrap().time_specification_field_mut().set_basic_time_unit(7).unwrap();

        assert_eq!(meta_ams_protocol_data_unit_header_mut.time_tag().unwrap().time_specification_field().basic_time_unit(), 7);
    }

    #[test]
    fn rejects_invalid_length() {
        let mut buffer = [0u8; 15];

        assert_eq!(MetaAmsProtocolDataUnitHeaderMut::new(&mut buffer).err(), Some(MetaAmsProtocolDataUnitHeaderError::InvalidLength));
    }

    #[test]
    fn returns_buffer() {
        let mut buffer = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0b0001_1101, 0, 0, 0, 0, 0];
        let expected = buffer;
        let mut meta_ams_protocol_data_unit_header_mut = MetaAmsProtocolDataUnitHeaderMut::new(&mut buffer).unwrap();

        assert_eq!(meta_ams_protocol_data_unit_header_mut.buffer(), &expected[..]);

        meta_ams_protocol_data_unit_header_mut.buffer_mut()[0] = 0xFF;

        assert_eq!(meta_ams_protocol_data_unit_header_mut.buffer()[0], 0xFF);
    }

    #[test]
    fn into_subfields_outlive_meta_ams_protocol_data_unit_header_mut() {
        let mut buffer = HEADER;
        let mut time_tag = MetaAmsProtocolDataUnitHeaderMut::new(&mut buffer).unwrap().into_time_tag_mut().unwrap();

        time_tag.time_specification_field_mut().set_basic_time_unit(7).unwrap();

        assert_eq!(buffer, [0b0000_0001, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0b0001_0000, 7]);
    }
}
