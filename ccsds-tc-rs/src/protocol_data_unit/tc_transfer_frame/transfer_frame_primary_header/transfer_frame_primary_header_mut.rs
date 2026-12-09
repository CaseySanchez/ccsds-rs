use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::FRAME_LENGTH_MAXIMUM;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::SPACECRAFT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::validate_transfer_frame_primary_header;

pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;

/// CCSDS 232.0-B-4 - 4.1.2 Transfer Frame Primary Header
pub struct TransferFramePrimaryHeaderMut<'a> {
    pub buffer: &'a mut [u8],
}

impl<'a> TransferFramePrimaryHeaderMut<'a> {
    /// CCSDS 232.0-B-4 - 4.1.2 Transfer Frame Primary Header
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TransferFramePrimaryHeaderError> {
        if let Err(transfer_frame_primary_header_error) = validate_transfer_frame_primary_header(buffer) {
            return Err(transfer_frame_primary_header_error);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 232.0-B-4 - 4.1.2 Transfer Frame Primary Header
    pub fn transfer_frame_primary_header(&self) -> TransferFramePrimaryHeader<'_> {
        TransferFramePrimaryHeader { buffer: self.buffer }
    }

    /// CCSDS 232.0-B-4 - 4.1.2.3.3 Combined States of the Bypass Flag and Control Command Flag
    pub fn set_transfer_frame_type(&mut self, transfer_frame_type: TransferFrameType) {
        let bypass_flag = u8::from(transfer_frame_type.bypass_flag());
        let control_command_flag = u8::from(transfer_frame_type.control_command_flag());

        self.buffer[0] &= !0b0011_0000;
        self.buffer[0] |= (bypass_flag << 5) & 0b0010_0000;
        self.buffer[0] |= (control_command_flag << 4) & 0b0001_0000;
    }

    /// CCSDS 232.0-B-4 - 4.1.2.5 Spacecraft Identifier
    pub fn set_spacecraft_identifier(&mut self, spacecraft_identifier: u16) -> Result<(), TransferFramePrimaryHeaderError> {
        if spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM {
            return Err(TransferFramePrimaryHeaderError::InvalidSpacecraftIdentifier);
        }

        self.buffer[0] &= !0b0000_0011;
        self.buffer[0] |= ((spacecraft_identifier >> 8) as u8) & 0b0000_0011;
        self.buffer[1] = spacecraft_identifier as u8;

        Ok(())
    }

    /// CCSDS 232.0-B-4 - 4.1.2.6 Virtual Channel Identifier
    pub fn set_virtual_channel_identifier(&mut self, virtual_channel_identifier: u8) -> Result<(), TransferFramePrimaryHeaderError> {
        if virtual_channel_identifier > VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM {
            return Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelIdentifier);
        }

        self.buffer[2] &= !0b1111_1100;
        self.buffer[2] |= (virtual_channel_identifier << 2) & 0b1111_1100;

        Ok(())
    }

    /// CCSDS 232.0-B-4 - 4.1.2.7 Frame Length
    pub fn set_frame_length(&mut self, frame_length: u16) -> Result<(), TransferFramePrimaryHeaderError> {
        if frame_length > FRAME_LENGTH_MAXIMUM {
            return Err(TransferFramePrimaryHeaderError::InvalidFrameLength);
        }

        self.buffer[2] &= !0b0000_0011;
        self.buffer[2] |= ((frame_length >> 8) as u8) & 0b0000_0011;
        self.buffer[3] = frame_length as u8;

        Ok(())
    }

    /// CCSDS 232.0-B-4 - 4.1.2.8 Frame Sequence Number
    pub fn set_frame_sequence_number(&mut self, frame_sequence_number: u8) {
        self.buffer[4] = frame_sequence_number;
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderError;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFrameType;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8; 5];

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => panic!("invalid transfer frame primary header"),
        };

        transfer_frame_primary_header.set_transfer_frame_type(TransferFrameType::TypeBC);

        assert_eq!(transfer_frame_primary_header.set_spacecraft_identifier(0x2AA), Ok(()));
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_identifier(0x2A), Ok(()));
        assert_eq!(transfer_frame_primary_header.set_frame_length(0x155), Ok(()));

        transfer_frame_primary_header.set_frame_sequence_number(0x7E);

        assert_eq!(transfer_frame_primary_header.transfer_frame_primary_header().transfer_frame_type(), TransferFrameType::TypeBC);
        assert_eq!(buffer, [0b0011_0010, 0b1010_1010, 0b1010_1001, 0b0101_0101, 0x7E]);
    }

    #[test]
    fn rejects_out_of_range_fields() {
        let mut buffer = [0u8; 5];

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => panic!("invalid transfer frame primary header"),
        };

        assert_eq!(transfer_frame_primary_header.set_spacecraft_identifier(0x400), Err(TransferFramePrimaryHeaderError::InvalidSpacecraftIdentifier));
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_identifier(64), Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelIdentifier));
        assert_eq!(transfer_frame_primary_header.set_frame_length(0x400), Err(TransferFramePrimaryHeaderError::InvalidFrameLength));
    }
}
