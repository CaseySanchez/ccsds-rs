use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::EndOfFramePrimaryHeaderFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::SourceOrDestinationIdentifier;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_VERSION_4;

pub use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TruncatedTransferFramePrimaryHeaderError;

/// CCSDS 732.1-B-3 - D1.3 Truncated Transfer Frame Primary Header
pub struct TruncatedTransferFramePrimaryHeader<'a> {
    buffer: &'a [u8],
}

impl<'a> TruncatedTransferFramePrimaryHeader<'a> {
    /// CCSDS 732.1-B-3 - D1.3.1 Truncated Transfer Frame Primary Header
    pub fn new(buffer: &'a [u8]) -> Result<Self, TruncatedTransferFramePrimaryHeaderError> {
        if buffer.len() != TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH {
            return Err(TruncatedTransferFramePrimaryHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.1-B-3 - D1.3 Truncated Transfer Frame Primary Header
    pub fn buffer(&self) -> &'a [u8] {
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

    /// CCSDS 732.1-B-3 - D1.3 Truncated Transfer Frame Primary Header
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
    use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::TruncatedTransferFramePrimaryHeaderError;
    use crate::protocol_data_unit::truncated_transfer_frame::truncated_transfer_frame_primary_header::truncated_transfer_frame_primary_header::TruncatedTransferFramePrimaryHeader;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::EndOfFramePrimaryHeaderFlag;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::SourceOrDestinationIdentifier;

    #[test]
    fn decodes_fields() {
        let buffer = [0xC1, 0x23, 0x4D, 0x75];

        let truncated_transfer_frame_primary_header = match TruncatedTransferFramePrimaryHeader::new(&buffer) {
            Ok(truncated_transfer_frame_primary_header) => truncated_transfer_frame_primary_header,
            Err(error) => panic!("{error:?}"),
        };

        assert_eq!(truncated_transfer_frame_primary_header.validate(), Ok(()));
        assert_eq!(truncated_transfer_frame_primary_header.master_channel_identifier(), 0xC1234);
        assert_eq!(truncated_transfer_frame_primary_header.transfer_frame_version_number(), 0b1100);
        assert_eq!(truncated_transfer_frame_primary_header.spacecraft_identifier(), 0x1234);
        assert_eq!(truncated_transfer_frame_primary_header.source_or_destination_identifier(), SourceOrDestinationIdentifier::Destination);
        assert_eq!(truncated_transfer_frame_primary_header.virtual_channel_identifier(), 43);
        assert_eq!(truncated_transfer_frame_primary_header.multiplexer_access_point_identifier(), 10);
        assert_eq!(truncated_transfer_frame_primary_header.end_of_frame_primary_header_flag(), EndOfFramePrimaryHeaderFlag::Truncated);
    }

    #[test]
    fn rejects_invalid_headers() {
        assert!(matches!(TruncatedTransferFramePrimaryHeader::new(&[0xC1, 0x23, 0x4D]), Err(TruncatedTransferFramePrimaryHeaderError::InvalidLength)));
        assert!(matches!(TruncatedTransferFramePrimaryHeader::new(&[0xC1, 0x23, 0x4D, 0x75, 0x00]), Err(TruncatedTransferFramePrimaryHeaderError::InvalidLength)));

        match TruncatedTransferFramePrimaryHeader::new(&[0x01, 0x23, 0x4D, 0x75]) {
            Ok(truncated_transfer_frame_primary_header) => assert_eq!(truncated_transfer_frame_primary_header.validate(), Err(TruncatedTransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber)),
            Err(error) => panic!("{error:?}"),
        }

        match TruncatedTransferFramePrimaryHeader::new(&[0xC1, 0x23, 0x4D, 0x74]) {
            Ok(truncated_transfer_frame_primary_header) => assert_eq!(truncated_transfer_frame_primary_header.validate(), Err(TruncatedTransferFramePrimaryHeaderError::InvalidEndOfFramePrimaryHeaderFlag)),
            Err(error) => panic!("{error:?}"),
        }
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH];

        let octets = match TruncatedTransferFramePrimaryHeader::new(&buffer) {
            Ok(truncated_transfer_frame_primary_header) => truncated_transfer_frame_primary_header.buffer(),
            Err(truncated_transfer_frame_primary_header_error) => panic!("invalid truncated transfer frame primary header: {:?}", truncated_transfer_frame_primary_header_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_truncated_transfer_frame_primary_header() {
        let buffer = [0xFFu8; TRUNCATED_TRANSFER_FRAME_PRIMARY_HEADER_LENGTH];

        let octets = match TruncatedTransferFramePrimaryHeader::new(&buffer) {
            Ok(truncated_transfer_frame_primary_header) => truncated_transfer_frame_primary_header.into_buffer(),
            Err(truncated_transfer_frame_primary_header_error) => panic!("invalid truncated transfer frame primary header: {:?}", truncated_transfer_frame_primary_header_error),
        };

        assert_eq!(octets, &buffer);
    }
}
