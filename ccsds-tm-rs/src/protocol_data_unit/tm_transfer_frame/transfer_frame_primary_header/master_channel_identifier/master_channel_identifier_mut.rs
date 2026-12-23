use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::MASTER_CHANNEL_IDENTIFIER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::SPACECRAFT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::TRANSFER_FRAME_VERSION_NUMBER_MAXIMUM;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::TRANSFER_FRAME_VERSION_NUMBER_VERSION_1;

pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::MasterChannelIdentifierError;

/// CCSDS 132.0-B-3 - 4.1.2.2 Master Channel Identifier
pub struct MasterChannelIdentifierMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> MasterChannelIdentifierMut<'a> {
    /// CCSDS 132.0-B-3 - 4.1.2.2.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, MasterChannelIdentifierError> {
        if buffer.len() != MASTER_CHANNEL_IDENTIFIER_LENGTH {
            return Err(MasterChannelIdentifierError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 132.0-B-3 - 4.1.2.2 Master Channel Identifier
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 4.1.2.2 Master Channel Identifier
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 132.0-B-3 - 4.1.2.2 Master Channel Identifier
    pub fn validate(&self) -> Result<(), MasterChannelIdentifierError> {
        if self.transfer_frame_version_number() != TRANSFER_FRAME_VERSION_NUMBER_VERSION_1 {
            return Err(MasterChannelIdentifierError::InvalidTransferFrameVersionNumber);
        }

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 4.1.2.2.2 Transfer Frame Version Number
    pub fn transfer_frame_version_number(&self) -> u8 {
        let mut transfer_frame_version_number = 0u8;

        transfer_frame_version_number |= (self.buffer[0] & 0b1100_0000) >> 6;

        transfer_frame_version_number
    }

    /// CCSDS 132.0-B-3 - 4.1.2.2.2 Transfer Frame Version Number
    pub fn set_transfer_frame_version_number(&mut self, transfer_frame_version_number: u8) -> Result<(), MasterChannelIdentifierError> {
        if transfer_frame_version_number > TRANSFER_FRAME_VERSION_NUMBER_MAXIMUM {
            return Err(MasterChannelIdentifierError::InvalidTransferFrameVersionNumber);
        }

        self.buffer[0] &= !0b1100_0000;
        self.buffer[0] |= transfer_frame_version_number << 6;

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 4.1.2.2.3 Spacecraft Identifier
    pub fn spacecraft_identifier(&self) -> u16 {
        let mut spacecraft_identifier = 0u16;

        spacecraft_identifier |= ((self.buffer[0] & 0b0011_1111) as u16) << 4;
        spacecraft_identifier |= ((self.buffer[1] & 0b1111_0000) as u16) >> 4;

        spacecraft_identifier
    }

    /// CCSDS 132.0-B-3 - 4.1.2.2.3 Spacecraft Identifier
    pub fn set_spacecraft_identifier(&mut self, spacecraft_identifier: u16) -> Result<(), MasterChannelIdentifierError> {
        if spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM {
            return Err(MasterChannelIdentifierError::InvalidSpacecraftIdentifier);
        }

        self.buffer[0] &= !0b0011_1111;
        self.buffer[0] |= (spacecraft_identifier >> 4) as u8;
        self.buffer[1] &= !0b1111_0000;
        self.buffer[1] |= ((spacecraft_identifier << 4) as u8) & 0b1111_0000;

        Ok(())
    }

    /// CCSDS 132.0-B-3 - 4.1.2.2 Master Channel Identifier
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::MASTER_CHANNEL_IDENTIFIER_LENGTH;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::MasterChannelIdentifierError;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::master_channel_identifier_mut::MasterChannelIdentifierMut;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0b0000_0000, 0b0000_1111];

        let mut master_channel_identifier = match MasterChannelIdentifierMut::new(&mut buffer) {
            Ok(master_channel_identifier) => master_channel_identifier,
            Err(_) => panic!("invalid master channel identifier"),
        };

        assert_eq!(master_channel_identifier.set_transfer_frame_version_number(0b01), Ok(()));
        assert_eq!(master_channel_identifier.set_spacecraft_identifier(0x2A5), Ok(()));
        assert_eq!(master_channel_identifier.transfer_frame_version_number(), 0b01);
        assert_eq!(master_channel_identifier.spacecraft_identifier(), 0x2A5);
        assert_eq!(master_channel_identifier.validate(), Err(MasterChannelIdentifierError::InvalidTransferFrameVersionNumber));
        assert_eq!(buffer, [0b0110_1010, 0b0101_1111]);
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8; 2];

        let mut master_channel_identifier = match MasterChannelIdentifierMut::new(&mut buffer) {
            Ok(master_channel_identifier) => master_channel_identifier,
            Err(_) => panic!("invalid master channel identifier"),
        };

        assert_eq!(master_channel_identifier.set_transfer_frame_version_number(0b100), Err(MasterChannelIdentifierError::InvalidTransferFrameVersionNumber));
        assert_eq!(master_channel_identifier.set_spacecraft_identifier(0x400), Err(MasterChannelIdentifierError::InvalidSpacecraftIdentifier));
        assert!(matches!(MasterChannelIdentifierMut::new(&mut [0u8; 3]), Err(MasterChannelIdentifierError::InvalidLength)));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; MASTER_CHANNEL_IDENTIFIER_LENGTH];

        let mut master_channel_identifier = match MasterChannelIdentifierMut::new(&mut buffer) {
            Ok(master_channel_identifier) => master_channel_identifier,
            Err(master_channel_identifier_error) => panic!("invalid master channel identifier: {:?}", master_channel_identifier_error),
        };

        assert_eq!(master_channel_identifier.buffer(), &[0u8; MASTER_CHANNEL_IDENTIFIER_LENGTH]);

        master_channel_identifier.buffer_mut().fill(0xFF);

        assert_eq!(master_channel_identifier.buffer(), &[0xFF; MASTER_CHANNEL_IDENTIFIER_LENGTH]);
        assert_eq!(buffer, [0xFF; MASTER_CHANNEL_IDENTIFIER_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_master_channel_identifier_mut() {
        let mut buffer = [0u8; 2];

        let octets = match MasterChannelIdentifierMut::new(&mut buffer) {
            Ok(master_channel_identifier) => master_channel_identifier.into_buffer_mut(),
            Err(master_channel_identifier_error) => panic!("invalid master channel identifier: {:?}", master_channel_identifier_error),
        };

        octets.copy_from_slice(&[0b0110_1010, 0b0101_1111]);

        assert_eq!(buffer, [0b0110_1010, 0b0101_1111]);
    }
}
