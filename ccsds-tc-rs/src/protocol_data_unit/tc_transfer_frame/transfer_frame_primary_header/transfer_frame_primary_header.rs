use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::bypass_flag;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::control_command_flag;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::frame_length;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::spacecraft_identifier;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::validate_transfer_frame_primary_header;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::virtual_channel_identifier;

pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::BypassFlag;
pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::ControlCommandFlag;
pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;

/// CCSDS 232.0-B-4 - 4.1.2 Transfer Frame Primary Header
pub struct TransferFramePrimaryHeader<'a> {
    pub buffer: &'a [u8],
}

impl<'a> TransferFramePrimaryHeader<'a> {
    /// CCSDS 232.0-B-4 - 4.1.2 Transfer Frame Primary Header
    pub fn new(buffer: &'a [u8]) -> Result<Self, TransferFramePrimaryHeaderError> {
        if let Err(transfer_frame_primary_header_error) = validate_transfer_frame_primary_header(buffer) {
            return Err(transfer_frame_primary_header_error);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 232.0-B-4 - 4.1.2.2 Transfer Frame Version Number
    pub fn transfer_frame_version_number(&self) -> u8 {
        (self.buffer[0] & 0b1100_0000) >> 6
    }

    /// CCSDS 232.0-B-4 - 4.1.2.3.1 Bypass Flag
    pub fn bypass_flag(&self) -> BypassFlag {
        bypass_flag(self.buffer)
    }

    /// CCSDS 232.0-B-4 - 4.1.2.3.2 Control Command Flag
    pub fn control_command_flag(&self) -> ControlCommandFlag {
        control_command_flag(self.buffer)
    }

    /// CCSDS 232.0-B-4 - 4.1.2.3.3 Combined States of the Bypass Flag and Control Command Flag
    pub fn transfer_frame_type(&self) -> TransferFrameType {
        match TransferFrameType::new(self.bypass_flag(), self.control_command_flag()) {
            Ok(transfer_frame_type) => transfer_frame_type,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.2.5 Spacecraft Identifier
    pub fn spacecraft_identifier(&self) -> u16 {
        spacecraft_identifier(self.buffer)
    }

    /// CCSDS 232.0-B-4 - 4.1.2.6 Virtual Channel Identifier
    pub fn virtual_channel_identifier(&self) -> u8 {
        virtual_channel_identifier(self.buffer)
    }

    /// CCSDS 232.0-B-4 - 4.1.2.7 Frame Length
    pub fn frame_length(&self) -> u16 {
        frame_length(self.buffer)
    }

    /// CCSDS 232.0-B-4 - 4.1.2.8 Frame Sequence Number
    pub fn frame_sequence_number(&self) -> u8 {
        self.buffer[4]
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::BypassFlag;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::ControlCommandFlag;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFrameType;

    #[test]
    fn decodes_fields() {
        let buffer = [0b0011_0010, 0b1010_1010, 0b1010_1001, 0b0101_0101, 0x7E];

        let transfer_frame_primary_header = match TransferFramePrimaryHeader::new(&buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => panic!("invalid transfer frame primary header"),
        };

        assert_eq!(transfer_frame_primary_header.transfer_frame_version_number(), 0);
        assert_eq!(transfer_frame_primary_header.bypass_flag(), BypassFlag::TypeB);
        assert_eq!(transfer_frame_primary_header.control_command_flag(), ControlCommandFlag::TypeC);
        assert_eq!(transfer_frame_primary_header.transfer_frame_type(), TransferFrameType::TypeBC);
        assert_eq!(transfer_frame_primary_header.spacecraft_identifier(), 0x2AA);
        assert_eq!(transfer_frame_primary_header.virtual_channel_identifier(), 0x2A);
        assert_eq!(transfer_frame_primary_header.frame_length(), 0x155);
        assert_eq!(transfer_frame_primary_header.frame_sequence_number(), 0x7E);
    }

    #[test]
    fn rejects_reserved_flags() {
        let buffer = [0b0001_0000, 0, 0, 0, 0];

        assert!(matches!(TransferFramePrimaryHeader::new(&buffer), Err(TransferFramePrimaryHeaderError::ReservedBypassFlagAndControlCommandFlag)));
    }
}
