use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::BypassSequenceControlFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::EndOfFramePrimaryHeaderFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::ProtocolControlCommandFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::RESERVE_SPARES;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::SourceOrDestinationIdentifier;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_VERSION_4;

pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

/// CCSDS 732.1-B-3 - 4.1.2 Transfer Frame Primary Header
pub struct TransferFramePrimaryHeader<'a> {
    buffer: &'a [u8],
}

impl<'a> TransferFramePrimaryHeader<'a> {
    /// CCSDS 732.1-B-3 - 4.1.2.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, TransferFramePrimaryHeaderError> {
        if buffer.len() < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM || buffer.len() > TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MAXIMUM {
            return Err(TransferFramePrimaryHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.1-B-3 - 4.1.2 Transfer Frame Primary Header
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - 4.1.2 Transfer Frame Primary Header
    pub fn validate(&self) -> Result<(), TransferFramePrimaryHeaderError> {
        if self.transfer_frame_version_number() != TRANSFER_FRAME_VERSION_NUMBER_VERSION_4 {
            return Err(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber);
        }

        if self.end_of_frame_primary_header_flag() != EndOfFramePrimaryHeaderFlag::NotTruncated {
            return Err(TransferFramePrimaryHeaderError::InvalidEndOfFramePrimaryHeaderFlag);
        }

        if self.bypass_sequence_control_flag() == BypassSequenceControlFlag::SequenceControlled && self.protocol_control_command_flag() == ProtocolControlCommandFlag::ProtocolControlInformation {
            return Err(TransferFramePrimaryHeaderError::ReservedFlagCombination);
        }

        if self.reserve_spares() != RESERVE_SPARES {
            return Err(TransferFramePrimaryHeaderError::InvalidReserveSpares);
        }

        if usize::from(self.virtual_channel_frame_count_length()) != self.buffer.len() - TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM {
            return Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelFrameCountLength);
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

    /// CCSDS 732.1-B-3 - 4.1.2.7 Frame Length
    pub fn frame_length(&self) -> u16 {
        let mut frame_length = 0u16;

        frame_length |= (self.buffer[4] as u16) << 8;
        frame_length |= self.buffer[5] as u16;

        frame_length
    }

    /// CCSDS 732.1-B-3 - 4.1.2.8.1 Bypass/Sequence Control Flag
    pub fn bypass_sequence_control_flag(&self) -> BypassSequenceControlFlag {
        let mut bypass_sequence_control_flag = 0u8;

        bypass_sequence_control_flag |= (self.buffer[6] & 0b1000_0000) >> 7;

        match BypassSequenceControlFlag::try_from(bypass_sequence_control_flag) {
            Ok(bypass_sequence_control_flag) => bypass_sequence_control_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.2.8.2 Protocol Control Command Flag
    pub fn protocol_control_command_flag(&self) -> ProtocolControlCommandFlag {
        let mut protocol_control_command_flag = 0u8;

        protocol_control_command_flag |= (self.buffer[6] & 0b0100_0000) >> 6;

        match ProtocolControlCommandFlag::try_from(protocol_control_command_flag) {
            Ok(protocol_control_command_flag) => protocol_control_command_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.1-B-3 - 4.1.2.9 Reserve Spares
    pub fn reserve_spares(&self) -> u8 {
        let mut reserve_spares = 0u8;

        reserve_spares |= (self.buffer[6] & 0b0011_0000) >> 4;

        reserve_spares
    }

    /// CCSDS 732.1-B-3 - 4.1.2.10 Operational Control Field Flag
    pub fn operational_control_field_flag(&self) -> bool {
        let mut operational_control_field_flag = 0u8;

        operational_control_field_flag |= self.buffer[6] & 0b0000_1000;

        operational_control_field_flag != 0
    }

    /// CCSDS 732.1-B-3 - 4.1.2.11 Virtual Channel Frame Count Length
    pub fn virtual_channel_frame_count_length(&self) -> u8 {
        let mut virtual_channel_frame_count_length = 0u8;

        virtual_channel_frame_count_length |= self.buffer[6] & 0b0000_0111;

        virtual_channel_frame_count_length
    }

    /// CCSDS 732.1-B-3 - 4.1.2.12 Virtual Channel Frame Count
    pub fn virtual_channel_frame_count(&self) -> u64 {
        let mut virtual_channel_frame_count = 0u64;

        for octet in self.buffer[TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM..].iter() {
            virtual_channel_frame_count = (virtual_channel_frame_count << 8) | (*octet as u64);
        }

        virtual_channel_frame_count
    }

    /// CCSDS 732.1-B-3 - 4.1.2 Transfer Frame Primary Header
    pub fn into_buffer(self) -> &'a [u8] {
        self.buffer
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::BypassSequenceControlFlag;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::EndOfFramePrimaryHeaderFlag;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::ProtocolControlCommandFlag;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::SourceOrDestinationIdentifier;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;

    const BUFFER: [u8; 9] = [0xC1, 0x23, 0x4D, 0x74, 0x01, 0x02, 0xCA, 0xAB, 0xCD];

    #[test]
    fn decodes_fields() {
        let transfer_frame_primary_header = match TransferFramePrimaryHeader::new(&BUFFER) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(error) => panic!("{error:?}"),
        };

        assert_eq!(transfer_frame_primary_header.validate(), Ok(()));
        assert_eq!(transfer_frame_primary_header.master_channel_identifier(), 0xC1234);
        assert_eq!(transfer_frame_primary_header.transfer_frame_version_number(), 0b1100);
        assert_eq!(transfer_frame_primary_header.spacecraft_identifier(), 0x1234);
        assert_eq!(transfer_frame_primary_header.source_or_destination_identifier(), SourceOrDestinationIdentifier::Destination);
        assert_eq!(transfer_frame_primary_header.virtual_channel_identifier(), 43);
        assert_eq!(transfer_frame_primary_header.multiplexer_access_point_identifier(), 10);
        assert_eq!(transfer_frame_primary_header.end_of_frame_primary_header_flag(), EndOfFramePrimaryHeaderFlag::NotTruncated);
        assert_eq!(transfer_frame_primary_header.frame_length(), 0x0102);
        assert_eq!(transfer_frame_primary_header.bypass_sequence_control_flag(), BypassSequenceControlFlag::Expedited);
        assert_eq!(transfer_frame_primary_header.protocol_control_command_flag(), ProtocolControlCommandFlag::ProtocolControlInformation);
        assert_eq!(transfer_frame_primary_header.reserve_spares(), 0);
        assert!(transfer_frame_primary_header.operational_control_field_flag());
        assert_eq!(transfer_frame_primary_header.virtual_channel_frame_count_length(), 2);
        assert_eq!(transfer_frame_primary_header.virtual_channel_frame_count(), 0xABCD);
    }

    #[test]
    fn rejects_invalid_buffer_lengths() {
        assert!(matches!(TransferFramePrimaryHeader::new(&BUFFER[..6]), Err(TransferFramePrimaryHeaderError::InvalidLength)));
        assert!(matches!(TransferFramePrimaryHeader::new(&[0u8; 15]), Err(TransferFramePrimaryHeaderError::InvalidLength)));
        assert!(TransferFramePrimaryHeader::new(&[0u8; 14]).is_ok());
    }

    #[test]
    fn validates_fields() {
        let mut buffer = BUFFER;

        buffer[0] = 0xB1;
        assert_eq!(TransferFramePrimaryHeader { buffer: &buffer }.validate(), Err(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber));

        buffer = BUFFER;
        buffer[3] |= 0b1;
        assert_eq!(TransferFramePrimaryHeader { buffer: &buffer }.validate(), Err(TransferFramePrimaryHeaderError::InvalidEndOfFramePrimaryHeaderFlag));

        buffer = BUFFER;
        buffer[6] = 0x4A;
        assert_eq!(TransferFramePrimaryHeader { buffer: &buffer }.validate(), Err(TransferFramePrimaryHeaderError::ReservedFlagCombination));

        buffer = BUFFER;
        buffer[6] |= 0b0001_0000;
        assert_eq!(TransferFramePrimaryHeader { buffer: &buffer }.validate(), Err(TransferFramePrimaryHeaderError::InvalidReserveSpares));

        buffer = BUFFER;
        buffer[6] = 0xCB;
        assert_eq!(TransferFramePrimaryHeader { buffer: &buffer }.validate(), Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelFrameCountLength));
    }

    #[test]
    fn exposes_octets_that_outlive_view() {
        let buffer = [0xFFu8; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM];

        let octets = match TransferFramePrimaryHeader::new(&buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.buffer(),
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        assert_eq!(octets, &buffer);
    }

    #[test]
    fn into_buffer_outlives_transfer_frame_primary_header() {
        let buffer = [0xFFu8; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM];

        let octets = match TransferFramePrimaryHeader::new(&buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.into_buffer(),
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        assert_eq!(octets, &buffer);
    }
}
