use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_VERSION_2;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FRAME_HEADER_ERROR_CONTROL_LENGTH;

pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::ReplayFlag;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VirtualChannelFrameCountCycleUseFlag;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::frame_header_error_control::FrameHeaderErrorControl;

/// CCSDS 732.0-B-5 - 4.1.2 Transfer Frame Primary Header
pub struct TransferFramePrimaryHeader<'a> {
    buffer: &'a [u8],
}

impl<'a> TransferFramePrimaryHeader<'a> {
    /// CCSDS 732.0-B-5 - 4.1.2.1 General
    pub fn new(buffer: &'a [u8]) -> Result<Self, TransferFramePrimaryHeaderError> {
        if buffer.len() != TRANSFER_FRAME_PRIMARY_HEADER_LENGTH && buffer.len() != TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + FRAME_HEADER_ERROR_CONTROL_LENGTH {
            return Err(TransferFramePrimaryHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 4.1.2 Transfer Frame Primary Header
    pub fn buffer(&self) -> &'a [u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.2 Transfer Frame Primary Header
    pub fn validate(&self) -> Result<(), TransferFramePrimaryHeaderError> {
        if self.transfer_frame_version_number() != TRANSFER_FRAME_VERSION_NUMBER_VERSION_2 {
            return Err(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber);
        }

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 4.1.2.2 Master Channel Identifier
    pub fn master_channel_identifier(&self) -> u16 {
        let mut master_channel_identifier = 0u16;

        master_channel_identifier |= ((self.buffer[0] & 0b1100_0000) as u16) << 4;
        master_channel_identifier |= ((self.buffer[5] & 0b0011_0000) as u16) << 4;
        master_channel_identifier |= ((self.buffer[0] & 0b0011_1111) as u16) << 2;
        master_channel_identifier |= ((self.buffer[1] & 0b1100_0000) as u16) >> 6;

        master_channel_identifier
    }

    /// CCSDS 732.0-B-5 - 4.1.2.2.2 Transfer Frame Version Number
    pub fn transfer_frame_version_number(&self) -> u8 {
        let mut transfer_frame_version_number = 0u8;

        transfer_frame_version_number |= (self.buffer[0] & 0b1100_0000) >> 6;

        transfer_frame_version_number
    }

    /// CCSDS 732.0-B-5 - 4.1.2.2.3 Spacecraft Identifier
    pub fn spacecraft_identifier(&self) -> u16 {
        let mut spacecraft_identifier = 0u16;

        spacecraft_identifier |= ((self.buffer[5] & 0b0011_0000) as u16) << 4;
        spacecraft_identifier |= ((self.buffer[0] & 0b0011_1111) as u16) << 2;
        spacecraft_identifier |= ((self.buffer[1] & 0b1100_0000) as u16) >> 6;

        spacecraft_identifier
    }

    /// CCSDS 732.0-B-5 - 4.1.2.3 Virtual Channel Identifier
    pub fn virtual_channel_identifier(&self) -> u8 {
        let mut virtual_channel_identifier = 0u8;

        virtual_channel_identifier |= self.buffer[1] & 0b0011_1111;

        virtual_channel_identifier
    }

    /// CCSDS 732.0-B-5 - 4.1.2.4 Virtual Channel Frame Count
    pub fn virtual_channel_frame_count(&self) -> u32 {
        let mut virtual_channel_frame_count = 0u32;

        virtual_channel_frame_count |= (self.buffer[2] as u32) << 16;
        virtual_channel_frame_count |= (self.buffer[3] as u32) << 8;
        virtual_channel_frame_count |= self.buffer[4] as u32;

        virtual_channel_frame_count
    }

    /// CCSDS 732.0-B-5 - 4.1.2.5.2 Replay Flag
    pub fn replay_flag(&self) -> ReplayFlag {
        let mut replay_flag = 0u8;

        replay_flag |= (self.buffer[5] & 0b1000_0000) >> 7;

        match ReplayFlag::try_from(replay_flag) {
            Ok(replay_flag) => replay_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.2.5.3 Virtual Channel Frame Count Cycle Use Flag
    pub fn virtual_channel_frame_count_cycle_use_flag(&self) -> VirtualChannelFrameCountCycleUseFlag {
        let mut virtual_channel_frame_count_cycle_use_flag = 0u8;

        virtual_channel_frame_count_cycle_use_flag |= (self.buffer[5] & 0b0100_0000) >> 6;

        match VirtualChannelFrameCountCycleUseFlag::try_from(virtual_channel_frame_count_cycle_use_flag) {
            Ok(virtual_channel_frame_count_cycle_use_flag) => virtual_channel_frame_count_cycle_use_flag,
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.2.5.5 Virtual Channel Frame Count Cycle
    pub fn virtual_channel_frame_count_cycle(&self) -> u8 {
        let mut virtual_channel_frame_count_cycle = 0u8;

        virtual_channel_frame_count_cycle |= self.buffer[5] & 0b0000_1111;

        virtual_channel_frame_count_cycle
    }

    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn frame_header_error_control(&self) -> Option<FrameHeaderErrorControl<'a>> {
        if self.buffer.len() != TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + FRAME_HEADER_ERROR_CONTROL_LENGTH {
            return None;
        }

        let frame_header_error_control_start = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let frame_header_error_control_end = frame_header_error_control_start + FRAME_HEADER_ERROR_CONTROL_LENGTH;

        match FrameHeaderErrorControl::new(&self.buffer[frame_header_error_control_start..frame_header_error_control_end]) {
            Ok(frame_header_error_control) => Some(frame_header_error_control),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn into_frame_header_error_control(self) -> Option<FrameHeaderErrorControl<'a>> {
        if self.buffer.len() != TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + FRAME_HEADER_ERROR_CONTROL_LENGTH {
            return None;
        }

        let frame_header_error_control_start = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let frame_header_error_control_end = frame_header_error_control_start + FRAME_HEADER_ERROR_CONTROL_LENGTH;

        match FrameHeaderErrorControl::new(&self.buffer[frame_header_error_control_start..frame_header_error_control_end]) {
            Ok(frame_header_error_control) => Some(frame_header_error_control),
            Err(_) => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::ReplayFlag;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VirtualChannelFrameCountCycleUseFlag;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;

    #[test]
    fn decodes_fields() {
        let buffer = [0b0110_1010, 0b1001_0101, 0x12, 0x34, 0x56, 0b1110_1001];

        let transfer_frame_primary_header = match TransferFramePrimaryHeader::new(&buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => panic!("invalid transfer frame primary header"),
        };

        assert_eq!(transfer_frame_primary_header.transfer_frame_version_number(), 0b01);
        assert_eq!(transfer_frame_primary_header.spacecraft_identifier(), 0b10_1010_1010);
        assert_eq!(transfer_frame_primary_header.master_channel_identifier(), 0b0110_1010_1010);
        assert_eq!(transfer_frame_primary_header.virtual_channel_identifier(), 0b01_0101);
        assert_eq!(transfer_frame_primary_header.virtual_channel_frame_count(), 0x12_3456);
        assert_eq!(transfer_frame_primary_header.replay_flag(), ReplayFlag::ReplayTransferFrame);
        assert_eq!(transfer_frame_primary_header.virtual_channel_frame_count_cycle_use_flag(), VirtualChannelFrameCountCycleUseFlag::Used);
        assert_eq!(transfer_frame_primary_header.virtual_channel_frame_count_cycle(), 0b1001);
        assert!(transfer_frame_primary_header.frame_header_error_control().is_none());
        assert_eq!(transfer_frame_primary_header.validate(), Ok(()));
    }

    #[test]
    fn decodes_frame_header_error_control() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        match TransferFramePrimaryHeader::new(&buffer) {
            Ok(transfer_frame_primary_header) => match transfer_frame_primary_header.frame_header_error_control() {
                Some(frame_header_error_control) => assert_eq!(frame_header_error_control.frame_header_error_control(), 0xABCD),
                None => panic!("missing frame header error control"),
            },
            Err(_) => panic!("invalid transfer frame primary header"),
        }
    }

    #[test]
    fn validates_transfer_frame_version_number() {
        for (buffer, expected) in [([0x00u8, 0, 0, 0, 0, 0], Err(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber)), ([0x40, 0, 0, 0, 0, 0], Ok(())), ([0xC0, 0, 0, 0, 0, 0], Err(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber))] {
            match TransferFramePrimaryHeader::new(&buffer) {
                Ok(transfer_frame_primary_header) => assert_eq!(transfer_frame_primary_header.validate(), expected),
                Err(_) => panic!("invalid transfer frame primary header"),
            }
        }
    }

    #[test]
    fn rejects_invalid_lengths() {
        for length in [0usize, 5, 7, 9] {
            let buffer = [0u8; 9];

            assert!(matches!(TransferFramePrimaryHeader::new(&buffer[..length]), Err(TransferFramePrimaryHeaderError::InvalidLength)));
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
    fn into_subfields_outlive_transfer_frame_primary_header() {
        let buffer = [0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD];

        let frame_header_error_control = match TransferFramePrimaryHeader::new(&buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.into_frame_header_error_control(),
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        match frame_header_error_control {
            Some(frame_header_error_control) => assert_eq!(frame_header_error_control.buffer(), &[0xAB, 0xCD]),
            None => panic!("missing frame header error control"),
        }

        let frame_header_error_control = match TransferFramePrimaryHeader::new(&buffer[..TRANSFER_FRAME_PRIMARY_HEADER_LENGTH]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.into_frame_header_error_control(),
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        assert!(frame_header_error_control.is_none());
    }
}
