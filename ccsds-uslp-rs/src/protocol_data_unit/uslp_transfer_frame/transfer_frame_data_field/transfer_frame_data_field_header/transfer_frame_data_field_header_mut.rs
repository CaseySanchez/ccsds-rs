use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER_MAXIMUM;

pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataFieldHeaderError;

/// CCSDS 732.1-B-3 - 4.1.4.2 Transfer Frame Data Field Header
pub struct TransferFrameDataFieldHeaderMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TransferFrameDataFieldHeaderMut<'a> {
    /// CCSDS 732.1-B-3 - 4.1.4.2.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TransferFrameDataFieldHeaderError> {
        if buffer.len() != TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM && buffer.len() != TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MAXIMUM {
            return Err(TransferFrameDataFieldHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2 Transfer Frame Data Field Header
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2 Transfer Frame Data Field Header
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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

    /// CCSDS 732.1-B-3 - 4.1.4.2.2 TFDZ Construction Rules
    pub fn set_transfer_frame_data_zone_construction_rules(&mut self, transfer_frame_data_zone_construction_rules: TransferFrameDataZoneConstructionRules) {
        self.buffer[0] = (self.buffer[0] & 0b0001_1111) | (u8::from(transfer_frame_data_zone_construction_rules) << 5);
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2.3 USLP Protocol Identifier
    pub fn set_unified_space_data_link_protocol_identifier(&mut self, unified_space_data_link_protocol_identifier: u8) -> Result<(), TransferFrameDataFieldHeaderError> {
        if unified_space_data_link_protocol_identifier > UNIFIED_SPACE_DATA_LINK_PROTOCOL_IDENTIFIER_MAXIMUM {
            return Err(TransferFrameDataFieldHeaderError::InvalidUnifiedSpaceDataLinkProtocolIdentifier);
        }

        self.buffer[0] = (self.buffer[0] & 0b1110_0000) | unified_space_data_link_protocol_identifier;

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2.4 First Header/Last Valid Octet Pointer
    pub fn set_first_header_or_last_valid_octet_pointer(&mut self, first_header_or_last_valid_octet_pointer: u16) -> Result<(), TransferFrameDataFieldHeaderError> {
        if self.buffer.len() != TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MAXIMUM {
            return Err(TransferFrameDataFieldHeaderError::InvalidFirstHeaderOrLastValidOctetPointerPresence);
        }

        self.buffer[1] = (first_header_or_last_valid_octet_pointer >> 8) as u8;
        self.buffer[2] = first_header_or_last_valid_octet_pointer as u8;

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.1.4.2 Transfer Frame Data Field Header
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataFieldHeaderError;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::TransferFrameDataZoneConstructionRules;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_data_field::transfer_frame_data_field_header::transfer_frame_data_field_header_mut::TransferFrameDataFieldHeaderMut;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8; 3];

        let mut transfer_frame_data_field_header = match TransferFrameDataFieldHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_data_field_header) => transfer_frame_data_field_header,
            Err(error) => panic!("{error:?}"),
        };

        transfer_frame_data_field_header.set_transfer_frame_data_zone_construction_rules(TransferFrameDataZoneConstructionRules::StartOfAccessServiceDataUnit);
        assert_eq!(transfer_frame_data_field_header.set_unified_space_data_link_protocol_identifier(5), Ok(()));
        assert_eq!(transfer_frame_data_field_header.set_first_header_or_last_valid_octet_pointer(0x0123), Ok(()));
        assert_eq!(transfer_frame_data_field_header.validate(), Ok(()));
        assert_eq!(transfer_frame_data_field_header.transfer_frame_data_zone_construction_rules(), TransferFrameDataZoneConstructionRules::StartOfAccessServiceDataUnit);
        assert_eq!(transfer_frame_data_field_header.unified_space_data_link_protocol_identifier(), 5);
        assert_eq!(transfer_frame_data_field_header.first_header_or_last_valid_octet_pointer(), Some(0x0123));
        assert_eq!(buffer, [0b0010_0101, 0x01, 0x23]);
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8; 1];

        let mut transfer_frame_data_field_header = match TransferFrameDataFieldHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_data_field_header) => transfer_frame_data_field_header,
            Err(error) => panic!("{error:?}"),
        };

        assert_eq!(transfer_frame_data_field_header.set_unified_space_data_link_protocol_identifier(32), Err(TransferFrameDataFieldHeaderError::InvalidUnifiedSpaceDataLinkProtocolIdentifier));
        assert_eq!(transfer_frame_data_field_header.set_first_header_or_last_valid_octet_pointer(0), Err(TransferFrameDataFieldHeaderError::InvalidFirstHeaderOrLastValidOctetPointerPresence));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM];

        let mut transfer_frame_data_field_header = match TransferFrameDataFieldHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_data_field_header) => transfer_frame_data_field_header,
            Err(transfer_frame_data_field_header_error) => panic!("invalid transfer frame data field header: {:?}", transfer_frame_data_field_header_error),
        };

        assert_eq!(transfer_frame_data_field_header.buffer(), &[0u8; TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM]);

        transfer_frame_data_field_header.buffer_mut().fill(0xFF);

        assert_eq!(transfer_frame_data_field_header.buffer(), &[0xFF; TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM]);
        assert_eq!(buffer, [0xFF; TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM]);
    }

    #[test]
    fn into_buffer_mut_outlives_transfer_frame_data_field_header_mut() {
        let mut buffer = [0u8; TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM];

        let octets = match TransferFrameDataFieldHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_data_field_header) => transfer_frame_data_field_header.into_buffer_mut(),
            Err(transfer_frame_data_field_header_error) => panic!("invalid transfer frame data field header: {:?}", transfer_frame_data_field_header_error),
        };

        octets.fill(0xFF);

        assert_eq!(buffer, [0xFF; TRANSFER_FRAME_DATA_FIELD_HEADER_LENGTH_MINIMUM]);
    }
}
