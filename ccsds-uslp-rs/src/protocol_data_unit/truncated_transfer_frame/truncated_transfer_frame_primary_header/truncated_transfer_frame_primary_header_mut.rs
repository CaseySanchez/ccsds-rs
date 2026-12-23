use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::EndOfFramePrimaryHeaderFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::SourceOrDestinationIdentifier;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_VERSION_4;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM;

pub use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TruncatedTransferFramePrimaryHeaderError;

/// CCSDS 732.1-B-3 - D1.3 Truncated Transfer Frame Primary Header
pub struct TruncatedTransferFramePrimaryHeaderMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TruncatedTransferFramePrimaryHeaderMut<'a> {
    /// CCSDS 732.1-B-3 - D1.3.1 Truncated Transfer Frame Primary Header
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TruncatedTransferFramePrimaryHeaderError> {
        if buffer.len() != TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH {
            return Err(TruncatedTransferFramePrimaryHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.1-B-3 - D1.3 Truncated Transfer Frame Primary Header
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - D1.3 Truncated Transfer Frame Primary Header
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - D1.3 Truncated Transfer Frame Primary Header
    pub fn validate(&self) -> Result<(), TruncatedTransferFramePrimaryHeaderError> {
        if self.transfer_frame_version_number() != TRANSFER_FRAME_VERSION_NUMBER_VERSION_4 {
            return Err(TruncatedTransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber);
        }

        if self.end_of_frame_primary_header_flag() != EndOfFramePrimaryHeaderFlag::Truncated {
            return Err(TruncatedTransferFramePrimaryHeaderError::InvalidEndOfFramePrimaryHeaderFlag);
        }

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.1.2.2 Master Channel Identifier
    pub fn master_channel_identifier(&self) -> u32 {
        let mut master_channel_identifier = 0u32;

        master_channel_identifier |= (self.buffer[0] as u32) << 12;
        master_channel_identifier |= (self.buffer[1] as u32) << 4;
        master_channel_identifier |= ((self.buffer[2] & 0b1111_0000) as u32) >> 4;

        master_channel_identifier
    }

    /// CCSDS 732.1-B-3 - 4.1.2.2.2 Transfer Frame Version Number
    pub fn transfer_frame_version_number(&self) -> u8 {
        let mut transfer_frame_version_number = 0u8;

        transfer_frame_version_number |= (self.buffer[0] & 0b1111_0000) >> 4;

        transfer_frame_version_number
    }

    /// CCSDS 732.1-B-3 - 4.1.2.2.3 Spacecraft Identifier
    pub fn spacecraft_identifier(&self) -> u16 {
        let mut spacecraft_identifier = 0u16;

        spacecraft_identifier |= ((self.buffer[0] & 0b0000_1111) as u16) << 12;
        spacecraft_identifier |= (self.buffer[1] as u16) << 4;
        spacecraft_identifier |= ((self.buffer[2] & 0b1111_0000) as u16) >> 4;

        spacecraft_identifier
    }

    /// CCSDS 732.1-B-3 - 4.1.2.3 Source-or-Destination Identifier
    pub fn source_or_destination_identifier(&self) -> SourceOrDestinationIdentifier {
        let mut source_or_destination_identifier = 0u8;

        source_or_destination_identifier |= (self.buffer[2] & 0b0000_1000) >> 3;

        match SourceOrDestinationIdentifier::try_from(source_or_destination_identifier) {
            Ok(source_or_destination_identifier) => source_or_destination_identifier,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.2.4 Virtual Channel Identifier
    pub fn virtual_channel_identifier(&self) -> u8 {
        let mut virtual_channel_identifier = 0u8;

        virtual_channel_identifier |= (self.buffer[2] & 0b0000_0111) << 3;
        virtual_channel_identifier |= (self.buffer[3] & 0b1110_0000) >> 5;

        virtual_channel_identifier
    }

    /// CCSDS 732.1-B-3 - 4.1.2.5 Multiplexer Access Point Identifier
    pub fn multiplexer_access_point_identifier(&self) -> u8 {
        let mut multiplexer_access_point_identifier = 0u8;

        multiplexer_access_point_identifier |= (self.buffer[3] & 0b0001_1110) >> 1;

        multiplexer_access_point_identifier
    }

    /// CCSDS 732.1-B-3 - 4.1.2.6 End of Frame Primary Header Flag
    pub fn end_of_frame_primary_header_flag(&self) -> EndOfFramePrimaryHeaderFlag {
        let mut end_of_frame_primary_header_flag = 0u8;

        end_of_frame_primary_header_flag |= self.buffer[3] & 0b0000_0001;

        match EndOfFramePrimaryHeaderFlag::try_from(end_of_frame_primary_header_flag) {
            Ok(end_of_frame_primary_header_flag) => end_of_frame_primary_header_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.2.2.2 Transfer Frame Version Number
    pub fn set_transfer_frame_version_number(&mut self, transfer_frame_version_number: u8) -> Result<(), TruncatedTransferFramePrimaryHeaderError> {
        if transfer_frame_version_number > TRANSFER_FRAME_VERSION_NUMBER_MAXIMUM {
            return Err(TruncatedTransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber);
        }

        self.buffer[0] = (self.buffer[0] & 0b0000_1111) | (transfer_frame_version_number << 4);

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.1.2.2.3 Spacecraft Identifier
    pub fn set_spacecraft_identifier(&mut self, spacecraft_identifier: u16) {
        self.buffer[0] = (self.buffer[0] & 0b1111_0000) | ((spacecraft_identifier >> 12) as u8);
        self.buffer[1] = (spacecraft_identifier >> 4) as u8;
        self.buffer[2] = (self.buffer[2] & 0b0000_1111) | (((spacecraft_identifier & 0b1111) as u8) << 4);
    }

    /// CCSDS 732.1-B-3 - 4.1.2.3 Source-or-Destination Identifier
    pub fn set_source_or_destination_identifier(&mut self, source_or_destination_identifier: SourceOrDestinationIdentifier) {
        self.buffer[2] = (self.buffer[2] & 0b1111_0111) | (u8::from(source_or_destination_identifier) << 3);
    }

    /// CCSDS 732.1-B-3 - 4.1.2.4 Virtual Channel Identifier
    pub fn set_virtual_channel_identifier(&mut self, virtual_channel_identifier: u8) -> Result<(), TruncatedTransferFramePrimaryHeaderError> {
        if virtual_channel_identifier > VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM {
            return Err(TruncatedTransferFramePrimaryHeaderError::InvalidVirtualChannelIdentifier);
        }

        self.buffer[2] = (self.buffer[2] & 0b1111_1000) | (virtual_channel_identifier >> 3);
        self.buffer[3] = (self.buffer[3] & 0b0001_1111) | ((virtual_channel_identifier & 0b111) << 5);

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.1.2.5 Multiplexer Access Point Identifier
    pub fn set_multiplexer_access_point_identifier(&mut self, multiplexer_access_point_identifier: u8) -> Result<(), TruncatedTransferFramePrimaryHeaderError> {
        if multiplexer_access_point_identifier > MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM {
            return Err(TruncatedTransferFramePrimaryHeaderError::InvalidMultiplexerAccessPointIdentifier);
        }

        self.buffer[3] = (self.buffer[3] & 0b1110_0001) | (multiplexer_access_point_identifier << 1);

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.1.2.6 End of Frame Primary Header Flag
    pub fn set_end_of_frame_primary_header_flag(&mut self, end_of_frame_primary_header_flag: EndOfFramePrimaryHeaderFlag) {
        self.buffer[3] = (self.buffer[3] & 0b1111_1110) | u8::from(end_of_frame_primary_header_flag);
    }

    /// CCSDS 732.1-B-3 - D1.3 Truncated Transfer Frame Primary Header
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
    use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TruncatedTransferFramePrimaryHeaderError;
    use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::truncated_transfer_frame_primary_header_mut::TruncatedTransferFramePrimaryHeaderMut;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::EndOfFramePrimaryHeaderFlag;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::SourceOrDestinationIdentifier;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8; 4];

        let mut truncated_transfer_frame_primary_header = match TruncatedTransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(truncated_transfer_frame_primary_header) => truncated_transfer_frame_primary_header,
            Err(error) => panic!("{error:?}"),
        };

        assert_eq!(truncated_transfer_frame_primary_header.set_transfer_frame_version_number(0b1100), Ok(()));
        truncated_transfer_frame_primary_header.set_spacecraft_identifier(0x1234);
        truncated_transfer_frame_primary_header.set_source_or_destination_identifier(SourceOrDestinationIdentifier::Destination);
        assert_eq!(truncated_transfer_frame_primary_header.set_virtual_channel_identifier(43), Ok(()));
        assert_eq!(truncated_transfer_frame_primary_header.set_multiplexer_access_point_identifier(10), Ok(()));
        truncated_transfer_frame_primary_header.set_end_of_frame_primary_header_flag(EndOfFramePrimaryHeaderFlag::Truncated);
        assert_eq!(truncated_transfer_frame_primary_header.validate(), Ok(()));
        assert_eq!(truncated_transfer_frame_primary_header.master_channel_identifier(), 0xC1234);
        assert_eq!(truncated_transfer_frame_primary_header.transfer_frame_version_number(), 0b1100);
        assert_eq!(truncated_transfer_frame_primary_header.spacecraft_identifier(), 0x1234);
        assert_eq!(truncated_transfer_frame_primary_header.source_or_destination_identifier(), SourceOrDestinationIdentifier::Destination);
        assert_eq!(truncated_transfer_frame_primary_header.virtual_channel_identifier(), 43);
        assert_eq!(truncated_transfer_frame_primary_header.multiplexer_access_point_identifier(), 10);
        assert_eq!(truncated_transfer_frame_primary_header.end_of_frame_primary_header_flag(), EndOfFramePrimaryHeaderFlag::Truncated);
        assert_eq!(buffer, [0xC1, 0x23, 0x4D, 0x75]);
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8; 4];

        let mut truncated_transfer_frame_primary_header = match TruncatedTransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(truncated_transfer_frame_primary_header) => truncated_transfer_frame_primary_header,
            Err(error) => panic!("{error:?}"),
        };

        assert_eq!(truncated_transfer_frame_primary_header.set_transfer_frame_version_number(0b1_0000), Err(TruncatedTransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber));
        assert_eq!(truncated_transfer_frame_primary_header.set_virtual_channel_identifier(64), Err(TruncatedTransferFramePrimaryHeaderError::InvalidVirtualChannelIdentifier));
        assert_eq!(truncated_transfer_frame_primary_header.set_multiplexer_access_point_identifier(16), Err(TruncatedTransferFramePrimaryHeaderError::InvalidMultiplexerAccessPointIdentifier));
        assert!(matches!(TruncatedTransferFramePrimaryHeaderMut::new(&mut [0u8; 5]), Err(TruncatedTransferFramePrimaryHeaderError::InvalidLength)));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH];

        let mut truncated_transfer_frame_primary_header = match TruncatedTransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(truncated_transfer_frame_primary_header) => truncated_transfer_frame_primary_header,
            Err(truncated_transfer_frame_primary_header_error) => panic!("invalid truncated transfer frame primary header: {:?}", truncated_transfer_frame_primary_header_error),
        };

        assert_eq!(truncated_transfer_frame_primary_header.buffer(), &[0u8; TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH]);

        truncated_transfer_frame_primary_header.buffer_mut().fill(0xFF);

        assert_eq!(truncated_transfer_frame_primary_header.buffer(), &[0xFF; TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH]);
        assert_eq!(buffer, [0xFF; TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH]);
    }

    #[test]
    fn into_buffer_mut_outlives_truncated_transfer_frame_primary_header_mut() {
        let mut buffer = [0u8; TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH];

        let octets = match TruncatedTransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(truncated_transfer_frame_primary_header) => truncated_transfer_frame_primary_header.into_buffer_mut(),
            Err(truncated_transfer_frame_primary_header_error) => panic!("invalid truncated transfer frame primary header: {:?}", truncated_transfer_frame_primary_header_error),
        };

        octets.fill(0xFF);

        assert_eq!(buffer, [0xFF; TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH]);
    }
}
