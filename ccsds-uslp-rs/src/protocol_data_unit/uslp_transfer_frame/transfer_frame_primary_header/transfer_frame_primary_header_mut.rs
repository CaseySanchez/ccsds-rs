use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::BypassSequenceControlFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::EndOfFramePrimaryHeaderFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::ProtocolControlCommandFlag;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::RESERVE_SPARES;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::SourceOrDestinationIdentifier;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_VERSION_4;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_FRAME_COUNT_LENGTH_MAXIMUM;
use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM;

pub use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;

/// CCSDS 732.1-B-3 - 4.1.2 Transfer Frame Primary Header
pub struct TransferFramePrimaryHeaderMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TransferFramePrimaryHeaderMut<'a> {
    /// CCSDS 732.1-B-3 - 4.1.2.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TransferFramePrimaryHeaderError> {
        if buffer.len() < TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM || buffer.len() > TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MAXIMUM {
            return Err(TransferFramePrimaryHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.1-B-3 - 4.1.2 Transfer Frame Primary Header
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.1-B-3 - 4.1.2 Transfer Frame Primary Header
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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

    /// CCSDS 732.1-B-3 - 4.1.2.2.2 Transfer Frame Version Number
    pub fn set_transfer_frame_version_number(&mut self, transfer_frame_version_number: u8) -> Result<(), TransferFramePrimaryHeaderError> {
        if transfer_frame_version_number > TRANSFER_FRAME_VERSION_NUMBER_MAXIMUM {
            return Err(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber);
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
    pub fn set_virtual_channel_identifier(&mut self, virtual_channel_identifier: u8) -> Result<(), TransferFramePrimaryHeaderError> {
        if virtual_channel_identifier > VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM {
            return Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelIdentifier);
        }

        self.buffer[2] = (self.buffer[2] & 0b1111_1000) | (virtual_channel_identifier >> 3);
        self.buffer[3] = (self.buffer[3] & 0b0001_1111) | ((virtual_channel_identifier & 0b111) << 5);

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.1.2.5 Multiplexer Access Point Identifier
    pub fn set_multiplexer_access_point_identifier(&mut self, multiplexer_access_point_identifier: u8) -> Result<(), TransferFramePrimaryHeaderError> {
        if multiplexer_access_point_identifier > MULTIPLEXER_ACCESS_POINT_IDENTIFIER_MAXIMUM {
            return Err(TransferFramePrimaryHeaderError::InvalidMultiplexerAccessPointIdentifier);
        }

        self.buffer[3] = (self.buffer[3] & 0b1110_0001) | (multiplexer_access_point_identifier << 1);

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.1.2.6 End of Frame Primary Header Flag
    pub fn set_end_of_frame_primary_header_flag(&mut self, end_of_frame_primary_header_flag: EndOfFramePrimaryHeaderFlag) {
        self.buffer[3] = (self.buffer[3] & 0b1111_1110) | u8::from(end_of_frame_primary_header_flag);
    }

    /// CCSDS 732.1-B-3 - 4.1.2.7 Frame Length
    pub fn set_frame_length(&mut self, frame_length: u16) {
        self.buffer[4] = (frame_length >> 8) as u8;
        self.buffer[5] = frame_length as u8;
    }

    /// CCSDS 732.1-B-3 - 4.1.2.8.1 Bypass/Sequence Control Flag
    pub fn set_bypass_sequence_control_flag(&mut self, bypass_sequence_control_flag: BypassSequenceControlFlag) {
        self.buffer[6] = (self.buffer[6] & 0b0111_1111) | (u8::from(bypass_sequence_control_flag) << 7);
    }

    /// CCSDS 732.1-B-3 - 4.1.2.8.2 Protocol Control Command Flag
    pub fn set_protocol_control_command_flag(&mut self, protocol_control_command_flag: ProtocolControlCommandFlag) {
        self.buffer[6] = (self.buffer[6] & 0b1011_1111) | (u8::from(protocol_control_command_flag) << 6);
    }

    /// CCSDS 732.1-B-3 - 4.1.2.9 Reserve Spares
    pub fn set_reserve_spares(&mut self) {
        self.buffer[6] = (self.buffer[6] & 0b1100_1111) | (RESERVE_SPARES << 4);
    }

    /// CCSDS 732.1-B-3 - 4.1.2.10 Operational Control Field Flag
    pub fn set_operational_control_field_flag(&mut self, operational_control_field_flag: bool) {
        self.buffer[6] = (self.buffer[6] & 0b1111_0111) | (u8::from(operational_control_field_flag) << 3);
    }

    /// CCSDS 732.1-B-3 - 4.1.2.11 Virtual Channel Frame Count Length
    pub fn set_virtual_channel_frame_count_length(&mut self, virtual_channel_frame_count_length: u8) -> Result<(), TransferFramePrimaryHeaderError> {
        if virtual_channel_frame_count_length > VIRTUAL_CHANNEL_FRAME_COUNT_LENGTH_MAXIMUM {
            return Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelFrameCountLength);
        }

        self.buffer[6] = (self.buffer[6] & 0b1111_1000) | virtual_channel_frame_count_length;

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.1.2.12 Virtual Channel Frame Count
    pub fn set_virtual_channel_frame_count(&mut self, virtual_channel_frame_count: u64) -> Result<(), TransferFramePrimaryHeaderError> {
        let virtual_channel_frame_count_start = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM;
        let virtual_channel_frame_count_end = self.buffer.len();
        let virtual_channel_frame_count_length = virtual_channel_frame_count_end - virtual_channel_frame_count_start;

        if virtual_channel_frame_count_length < 8 && virtual_channel_frame_count >> (8 * virtual_channel_frame_count_length) != 0 {
            return Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelFrameCount);
        }

        for (index, octet) in self.buffer[virtual_channel_frame_count_start..virtual_channel_frame_count_end].iter_mut().enumerate() {
            *octet = (virtual_channel_frame_count >> (8 * (virtual_channel_frame_count_length - 1 - index))) as u8;
        }

        Ok(())
    }

    /// CCSDS 732.1-B-3 - 4.1.2 Transfer Frame Primary Header
    pub fn into_buffer_mut(self) -> &'a mut [u8] {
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
    use crate::protocol_data_unit::uslp_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;

    #[test]
    fn encodes_fields() {
        let mut buffer = [0u8; 9];

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(error) => panic!("{error:?}"),
        };

        assert_eq!(transfer_frame_primary_header.set_transfer_frame_version_number(0b1100), Ok(()));
        transfer_frame_primary_header.set_spacecraft_identifier(0x1234);
        transfer_frame_primary_header.set_source_or_destination_identifier(SourceOrDestinationIdentifier::Destination);
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_identifier(43), Ok(()));
        assert_eq!(transfer_frame_primary_header.set_multiplexer_access_point_identifier(10), Ok(()));
        transfer_frame_primary_header.set_end_of_frame_primary_header_flag(EndOfFramePrimaryHeaderFlag::NotTruncated);
        transfer_frame_primary_header.set_frame_length(0x0102);
        transfer_frame_primary_header.set_bypass_sequence_control_flag(BypassSequenceControlFlag::Expedited);
        transfer_frame_primary_header.set_protocol_control_command_flag(ProtocolControlCommandFlag::ProtocolControlInformation);
        transfer_frame_primary_header.set_reserve_spares();
        transfer_frame_primary_header.set_operational_control_field_flag(true);
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_frame_count_length(2), Ok(()));
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_frame_count(0xABCD), Ok(()));
        assert_eq!(transfer_frame_primary_header.validate(), Ok(()));
        assert_eq!(transfer_frame_primary_header.master_channel_identifier(), 0xC1234);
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
        assert_eq!(buffer, [0xC1, 0x23, 0x4D, 0x74, 0x01, 0x02, 0xCA, 0xAB, 0xCD]);
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8; 8];

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(error) => panic!("{error:?}"),
        };

        assert_eq!(transfer_frame_primary_header.set_transfer_frame_version_number(0b1_0000), Err(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber));
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_identifier(64), Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelIdentifier));
        assert_eq!(transfer_frame_primary_header.set_multiplexer_access_point_identifier(16), Err(TransferFramePrimaryHeaderError::InvalidMultiplexerAccessPointIdentifier));
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_frame_count_length(8), Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelFrameCountLength));
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_frame_count(0x100), Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelFrameCount));
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_frame_count(0xFF), Ok(()));
        assert!(matches!(TransferFramePrimaryHeaderMut::new(&mut [0u8; 6]), Err(TransferFramePrimaryHeaderError::InvalidLength)));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM];

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        assert_eq!(transfer_frame_primary_header.buffer(), &[0u8; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM]);

        transfer_frame_primary_header.buffer_mut().fill(0xFF);

        assert_eq!(transfer_frame_primary_header.buffer(), &[0xFF; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM]);
        assert_eq!(buffer, [0xFF; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM]);
    }

    #[test]
    fn into_buffer_mut_outlives_transfer_frame_primary_header_mut() {
        let mut buffer = [0u8; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM];

        let octets = match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.into_buffer_mut(),
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        octets.fill(0xFF);

        assert_eq!(buffer, [0xFF; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH_MINIMUM]);
    }
}
