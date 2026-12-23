use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::MASTER_CHANNEL_IDENTIFIER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::TRANSFER_FRAME_VERSION_NUMBER_VERSION_1;

pub use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::MasterChannelIdentifierError;

/// CCSDS 132.0-B-3 - 4.1.2.2 Master Channel Identifier
pub struct MasterChannelIdentifier<'a> {
    buffer: &'a [u8],
}

impl<'a> MasterChannelIdentifier<'a> {
    /// CCSDS 132.0-B-3 - 4.1.2.2.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, MasterChannelIdentifierError> {
        if buffer.len() != MASTER_CHANNEL_IDENTIFIER_LENGTH {
            return Err(MasterChannelIdentifierError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 132.0-B-3 - 4.1.2.2 Master Channel Identifier
    pub fn buffer(&self) -> &'a [u8] {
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

    /// CCSDS 132.0-B-3 - 4.1.2.2.3 Spacecraft Identifier
    pub fn spacecraft_identifier(&self) -> u16 {
        let mut spacecraft_identifier = 0u16;

        spacecraft_identifier |= ((self.buffer[0] & 0b0011_1111) as u16) << 4;
        spacecraft_identifier |= ((self.buffer[1] & 0b1111_0000) as u16) >> 4;

        spacecraft_identifier
    }

    /// CCSDS 132.0-B-3 - 4.1.2.2 Master Channel Identifier
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::MASTER_CHANNEL_IDENTIFIER_LENGTH;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::MasterChannelIdentifierError;
    use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::master_channel_identifier::MasterChannelIdentifier;

    #[test]
    fn decodes_fields() {
        let buffer = [0b0011_1111, 0b1111_0101];

        let master_channel_identifier = match MasterChannelIdentifier::new(&buffer) {
            Ok(master_channel_identifier) => master_channel_identifier,
            Err(_) => panic!("invalid master channel identifier"),
        };

        assert_eq!(master_channel_identifier.transfer_frame_version_number(), 0);
        assert_eq!(master_channel_identifier.spacecraft_identifier(), 0x3FF);
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(MasterChannelIdentifier::new(&[0u8; 1]), Err(MasterChannelIdentifierError::InvalidLength)));
        assert!(matches!(MasterChannelIdentifier::new(&[0u8; 3]), Err(MasterChannelIdentifierError::InvalidLength)));
    }

    #[test]
    fn validates_fields() {
        let cases = [([0b0000_0000, 0b0001_0000], Ok(())), ([0b0100_0000, 0b0001_0000], Err(MasterChannelIdentifierError::InvalidTransferFrameVersionNumber))];

        for (buffer, expected) in cases {
            match MasterChannelIdentifier::new(&buffer) {
                Ok(master_channel_identifier) => assert_eq!(master_channel_identifier.validate(), expected),
                Err(_) => panic!("invalid master channel identifier"),
            }
        }
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; MASTER_CHANNEL_IDENTIFIER_LENGTH];

        let octets = match MasterChannelIdentifier::new(&buffer) {
            Ok(master_channel_identifier) => master_channel_identifier.buffer(),
            Err(master_channel_identifier_error) => panic!("invalid master channel identifier: {:?}", master_channel_identifier_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_master_channel_identifier() {
        let buffer = [0b0011_1111, 0b1111_0101];

        let octets = match MasterChannelIdentifier::new(&buffer) {
            Ok(master_channel_identifier) => master_channel_identifier.into_buffer(),
            Err(master_channel_identifier_error) => panic!("invalid master channel identifier: {:?}", master_channel_identifier_error),
        };

        assert_eq!(octets, &[0b0011_1111, 0b1111_0101]);
    }
}
