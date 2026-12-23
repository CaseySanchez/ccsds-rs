use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::RESERVED_SPARE;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_VERSION_1;

pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::BypassFlag;
pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::ControlCommandFlag;
pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
pub use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TransferFrameType;

/// CCSDS 232.0-B-4 - 4.1.2 Transfer Frame Primary Header
pub struct TransferFramePrimaryHeader<'a> {
    buffer: &'a [u8],
}

impl<'a> TransferFramePrimaryHeader<'a> {
    /// CCSDS 232.0-B-4 - 4.1.2 Transfer Frame Primary Header
    pub fn new(buffer: &'a [u8]) -> Result<Self, TransferFramePrimaryHeaderError> {
        if buffer.len() != TRANSFER_FRAME_PRIMARY_HEADER_LENGTH {
            return Err(TransferFramePrimaryHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 232.0-B-4 - 4.1.2 Transfer Frame Primary Header
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 232.0-B-4 - 4.1.2 Transfer Frame Primary Header
    pub fn validate(&self) -> Result<(), TransferFramePrimaryHeaderError> {
        if self.transfer_frame_version_number() != TRANSFER_FRAME_VERSION_NUMBER_VERSION_1 {
            return Err(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber);
        }

        if let Err(transfer_frame_primary_header_error) = self.transfer_frame_type() {
            return Err(transfer_frame_primary_header_error);
        }

        if self.reserved_spare() != RESERVED_SPARE {
            return Err(TransferFramePrimaryHeaderError::InvalidReservedSpare);
        }

        Ok(())
    }

    /// CCSDS 232.0-B-4 - 4.1.2.2 Transfer Frame Version Number
    pub fn transfer_frame_version_number(&self) -> u8 {
        let mut transfer_frame_version_number = 0u8;

        transfer_frame_version_number |= (self.buffer[0] & 0b1100_0000) >> 6;

        transfer_frame_version_number
    }

    /// CCSDS 232.0-B-4 - 4.1.2.3.1 Bypass Flag
    pub fn bypass_flag(&self) -> BypassFlag {
        let mut bypass_flag = 0u8;

        bypass_flag |= (self.buffer[0] & 0b0010_0000) >> 5;

        match BypassFlag::try_from(bypass_flag) {
            Ok(bypass_flag) => bypass_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.2.3.2 Control Command Flag
    pub fn control_command_flag(&self) -> ControlCommandFlag {
        let mut control_command_flag = 0u8;

        control_command_flag |= (self.buffer[0] & 0b0001_0000) >> 4;

        match ControlCommandFlag::try_from(control_command_flag) {
            Ok(control_command_flag) => control_command_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 232.0-B-4 - 4.1.2.3.3 Combined States of the Bypass Flag and Control Command Flag
    pub fn transfer_frame_type(&self) -> Result<TransferFrameType, TransferFramePrimaryHeaderError> {
        TransferFrameType::new(self.bypass_flag(), self.control_command_flag())
    }

    /// CCSDS 232.0-B-4 - 4.1.2.4 Reserved Spare
    pub fn reserved_spare(&self) -> u8 {
        let mut reserved_spare = 0u8;

        reserved_spare |= (self.buffer[0] & 0b0000_1100) >> 2;

        reserved_spare
    }

    /// CCSDS 232.0-B-4 - 4.1.2.5 Spacecraft Identifier
    pub fn spacecraft_identifier(&self) -> u16 {
        let mut spacecraft_identifier = 0u16;

        spacecraft_identifier |= ((self.buffer[0] & 0b0000_0011) as u16) << 8;
        spacecraft_identifier |= self.buffer[1] as u16;

        spacecraft_identifier
    }

    /// CCSDS 232.0-B-4 - 4.1.2.6 Virtual Channel Identifier
    pub fn virtual_channel_identifier(&self) -> u8 {
        let mut virtual_channel_identifier = 0u8;

        virtual_channel_identifier |= (self.buffer[2] & 0b1111_1100) >> 2;

        virtual_channel_identifier
    }

    /// CCSDS 232.0-B-4 - 4.1.2.7 Frame Length
    pub fn frame_length(&self) -> u16 {
        let mut frame_length = 0u16;

        frame_length |= ((self.buffer[2] & 0b0000_0011) as u16) << 8;
        frame_length |= self.buffer[3] as u16;

        frame_length
    }

    /// CCSDS 232.0-B-4 - 4.1.2.8 Frame Sequence Number
    pub fn frame_sequence_number(&self) -> u8 {
        self.buffer[4]
    }

    /// CCSDS 232.0-B-4 - 4.1.2 Transfer Frame Primary Header
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tc_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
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
        assert_eq!(transfer_frame_primary_header.reserved_spare(), 0);
        assert_eq!(transfer_frame_primary_header.transfer_frame_type(), Ok(TransferFrameType::TypeBC));
        assert_eq!(transfer_frame_primary_header.validate(), Ok(()));
        assert_eq!(transfer_frame_primary_header.spacecraft_identifier(), 0x2AA);
        assert_eq!(transfer_frame_primary_header.virtual_channel_identifier(), 0x2A);
        assert_eq!(transfer_frame_primary_header.frame_length(), 0x155);
        assert_eq!(transfer_frame_primary_header.frame_sequence_number(), 0x7E);
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(TransferFramePrimaryHeader::new(&[0u8; 4]), Err(TransferFramePrimaryHeaderError::InvalidLength)));
        assert!(matches!(TransferFramePrimaryHeader::new(&[0u8; 6]), Err(TransferFramePrimaryHeaderError::InvalidLength)));
    }

    #[test]
    fn rejects_invalid_fields() {
        let cases = [
            ([0b0100_0000, 0, 0, 0, 0], Err(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber)),
            ([0b0001_0000, 0, 0, 0, 0], Err(TransferFramePrimaryHeaderError::ReservedBypassFlagAndControlCommandFlag)),
            ([0b0000_0100, 0, 0, 0, 0], Err(TransferFramePrimaryHeaderError::InvalidReservedSpare)),
            ([0b0011_0011, 0xFF, 0xFF, 0xFF, 0xFF], Ok(())),
        ];

        for (buffer, expected) in cases {
            let transfer_frame_primary_header = match TransferFramePrimaryHeader::new(&buffer) {
                Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
                Err(_) => panic!("invalid transfer frame primary header length"),
            };

            assert_eq!(transfer_frame_primary_header.validate(), expected);
        }
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH];

        let octets = match TransferFramePrimaryHeader::new(&buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.buffer(),
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_transfer_frame_primary_header() {
        let buffer = [0b0011_0010, 0b1010_1010, 0b1010_1001, 0b0101_0101, 0x7E];

        let octets = match TransferFramePrimaryHeader::new(&buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.into_buffer(),
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        assert_eq!(octets, &buffer);
    }
}
