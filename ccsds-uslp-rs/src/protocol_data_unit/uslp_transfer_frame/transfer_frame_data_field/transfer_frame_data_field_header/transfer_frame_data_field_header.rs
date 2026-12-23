use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;

pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataFieldHeaderError;

/// CCSDS 732.1-B-3 - 4.1.4.2 Transfer Frame Data Field Header
pub struct TransferFrameDataFieldHeader<'a> {
    buffer: &'a [u8],
}

impl<'a> TransferFrameDataFieldHeader<'a> {
    /// CCSDS 732.1-B-3 - 4.1.4.2.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, TransferFrameDataFieldHeaderError> {
        if buffer.len() != TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM && buffer.len() != TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MAXIMUM {
            return Err(TransferFrameDataFieldHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2 Transfer Frame Data Field Header
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2 Transfer Frame Data Field Header
    pub fn validate(&self) -> Result<(), TransferFrameDataFieldHeaderError> {
        if self.transfer_frame_data_zone_construction_rules().transfer_frame_data_field_header_length() != self.buffer.len() {
            return Err(TransferFrameDataFieldHeaderError::InvalidFirstHeaderOrLastValidOctetPointerPresence);
        }

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2.2 TFDZ Construction Rules
    pub fn transfer_frame_data_zone_construction_rules(&self) -> TransferFrameDataZoneConstructionRules {
        let mut transfer_frame_data_zone_construction_rules = 0u8;

        transfer_frame_data_zone_construction_rules |= (self.buffer[0] & 0b1110_0000) >> 5;

        match TransferFrameDataZoneConstructionRules::try_from(transfer_frame_data_zone_construction_rules) {
            Ok(transfer_frame_data_zone_construction_rules) => transfer_frame_data_zone_construction_rules,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2.3 USLP Protocol Identifier
    pub fn unified_space_data_link_protocol_identifier(&self) -> u8 {
        let mut unified_space_data_link_protocol_identifier = 0u8;

        unified_space_data_link_protocol_identifier |= self.buffer[0] & 0b0001_1111;

        unified_space_data_link_protocol_identifier
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2.4 First Header/Last Valid Octet Pointer
    pub fn first_header_or_last_valid_octet_pointer(&self) -> Option<u16> {
        if self.buffer.len() != TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MAXIMUM {
            return None;
        }

        let mut first_header_or_last_valid_octet_pointer = 0u16;

        first_header_or_last_valid_octet_pointer |= (self.buffer[1] as u16) << 8;
        first_header_or_last_valid_octet_pointer |= self.buffer[2] as u16;

        Some(first_header_or_last_valid_octet_pointer)
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2 Transfer Frame Data Field Header
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataFieldHeaderError;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::transfer_frame_data_field_header::TransferFrameDataFieldHeader;

    #[test]
    fn decodes_fields() {
        let buffer = [0b0010_0101, 0x01, 0x23];

        let transfer_frame_data_field_header = match TransferFrameDataFieldHeader::new(&buffer) {
            Ok(transfer_frame_data_field_header) => transfer_frame_data_field_header,
            Err(error) => panic!("{error:?}"),
        };

        assert_eq!(transfer_frame_data_field_header.validate(), Ok(()));
        assert_eq!(transfer_frame_data_field_header.transfer_frame_data_zone_construction_rules(), TransferFrameDataZoneConstructionRules::StartOfAccessServiceDataUnit);
        assert_eq!(transfer_frame_data_field_header.unified_space_data_link_protocol_identifier(), 5);
        assert_eq!(transfer_frame_data_field_header.first_header_or_last_valid_octet_pointer(), Some(0x0123));
    }

    #[test]
    fn validates_pointer_presence() {
        assert_eq!(TransferFrameDataFieldHeader { buffer: &[0b1110_0000] }.validate(), Ok(()));
        assert_eq!(TransferFrameDataFieldHeader { buffer: &[0b1110_0000] }.first_header_or_last_valid_octet_pointer(), None);
        assert_eq!(TransferFrameDataFieldHeader { buffer: &[0b0000_0000] }.validate(), Err(TransferFrameDataFieldHeaderError::InvalidFirstHeaderOrLastValidOctetPointerPresence));
        assert_eq!(TransferFrameDataFieldHeader { buffer: &[0b0110_0000, 0x00, 0x00] }.validate(), Err(TransferFrameDataFieldHeaderError::InvalidFirstHeaderOrLastValidOctetPointerPresence));
        assert!(matches!(TransferFrameDataFieldHeader::new(&[0u8; 2]), Err(TransferFrameDataFieldHeaderError::InvalidLength)));
    }

    #[test]
    fn converts_construction_rules() {
        for transfer_frame_data_zone_construction_rules in 0u8..8 {
            match TransferFrameDataZoneConstructionRules::try_from(transfer_frame_data_zone_construction_rules) {
                Ok(value) => assert_eq!(u8::from(value), transfer_frame_data_zone_construction_rules),
                Err(error) => panic!("{error:?}"),
            }
        }

        assert_eq!(TransferFrameDataZoneConstructionRules::try_from(8), Err(8));
        assert_eq!(TransferFrameDataZoneConstructionRules::PacketsSpanningMultipleFrames.transfer_frame_data_field_header_length(), 3);
        assert_eq!(TransferFrameDataZoneConstructionRules::OctetStream.transfer_frame_data_field_header_length(), 1);
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM];

        let octets = match TransferFrameDataFieldHeader::new(&buffer) {
            Ok(transfer_frame_data_field_header) => transfer_frame_data_field_header.buffer(),
            Err(transfer_frame_data_field_header_error) => panic!("invalid transfer frame data field header: {:?}", transfer_frame_data_field_header_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_transfer_frame_data_field_header() {
        let buffer = [0xFFu8; TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM];

        let octets = match TransferFrameDataFieldHeader::new(&buffer) {
            Ok(transfer_frame_data_field_header) => transfer_frame_data_field_header.into_buffer(),
            Err(transfer_frame_data_field_header_error) => panic!("invalid transfer frame data field header: {:?}", transfer_frame_data_field_header_error),
        };

        assert_eq!(octets, &buffer);
    }
}
