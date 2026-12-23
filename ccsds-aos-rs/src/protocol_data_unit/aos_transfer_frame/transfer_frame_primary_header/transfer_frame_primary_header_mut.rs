use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::SPACECRAFT_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_VERSION_NUMBER_VERSION_2;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_FRAME_COUNT_CYCLE_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_FRAME_COUNT_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::CODEWORD_SYMBOLS;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FRAME_HEADER_ERROR_CONTROL_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::SYSTEMATIC_SYMBOLS;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::reed_solomon_code::ReedSolomonCode;

pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::ReplayFlag;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TransferFramePrimaryHeaderError;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::VirtualChannelFrameCountCycleUseFlag;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FrameHeaderErrorControlError;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::frame_header_error_control::FrameHeaderErrorControl;
pub use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::frame_header_error_control_mut::FrameHeaderErrorControlMut;

/// CCSDS 732.0-B-5 - 4.1.2 Transfer Frame Primary Header
pub struct TransferFramePrimaryHeaderMut<'a> {
    buffer: &'a mut [u8],
}

impl<'a> TransferFramePrimaryHeaderMut<'a> {
    /// CCSDS 732.0-B-5 - 4.1.2.1 General
    pub fn new(buffer: &'a mut [u8]) -> Result<Self, TransferFramePrimaryHeaderError> {
        if buffer.len() != TRANSFER_FRAME_PRIMARY_HEADER_LENGTH && buffer.len() != TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + FRAME_HEADER_ERROR_CONTROL_LENGTH {
            return Err(TransferFramePrimaryHeaderError::InvalidLength);
        }

        Ok(Self { buffer })
    }

    /// CCSDS 732.0-B-5 - 4.1.2 Transfer Frame Primary Header
    pub fn buffer(&self) -> &[u8] {
        self.buffer
    }

    /// CCSDS 732.0-B-5 - 4.1.2 Transfer Frame Primary Header
    pub fn buffer_mut(&mut self) -> &mut [u8] {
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
    pub fn frame_header_error_control(&self) -> Option<FrameHeaderErrorControl<'_>> {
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

    /// CCSDS 732.0-B-5 - 4.1.2.2.2 Transfer Frame Version Number
    pub fn set_transfer_frame_version_number(&mut self, transfer_frame_version_number: u8) -> Result<(), TransferFramePrimaryHeaderError> {
        if transfer_frame_version_number > TRANSFER_FRAME_VERSION_NUMBER_MAXIMUM {
            return Err(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber);
        }

        self.buffer[0] &= !0b1100_0000;
        self.buffer[0] |= transfer_frame_version_number << 6;

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 4.1.2.2.3 Spacecraft Identifier
    pub fn set_spacecraft_identifier(&mut self, spacecraft_identifier: u16) -> Result<(), TransferFramePrimaryHeaderError> {
        if spacecraft_identifier > SPACECRAFT_IDENTIFIER_MAXIMUM {
            return Err(TransferFramePrimaryHeaderError::InvalidSpacecraftIdentifier);
        }

        self.buffer[0] &= !0b0011_1111;
        self.buffer[0] |= ((spacecraft_identifier >> 2) as u8) & 0b0011_1111;
        self.buffer[1] &= !0b1100_0000;
        self.buffer[1] |= ((spacecraft_identifier << 6) as u8) & 0b1100_0000;
        self.buffer[5] &= !0b0011_0000;
        self.buffer[5] |= ((spacecraft_identifier >> 4) as u8) & 0b0011_0000;

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 4.1.2.3 Virtual Channel Identifier
    pub fn set_virtual_channel_identifier(&mut self, virtual_channel_identifier: u8) -> Result<(), TransferFramePrimaryHeaderError> {
        if virtual_channel_identifier > VIRTUAL_CHANNEL_IDENTIFIER_MAXIMUM {
            return Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelIdentifier);
        }

        self.buffer[1] &= !0b0011_1111;
        self.buffer[1] |= virtual_channel_identifier;

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 4.1.2.4 Virtual Channel Frame Count
    pub fn set_virtual_channel_frame_count(&mut self, virtual_channel_frame_count: u32) -> Result<(), TransferFramePrimaryHeaderError> {
        if virtual_channel_frame_count > VIRTUAL_CHANNEL_FRAME_COUNT_MAXIMUM {
            return Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelFrameCount);
        }

        self.buffer[2] = (virtual_channel_frame_count >> 16) as u8;
        self.buffer[3] = (virtual_channel_frame_count >> 8) as u8;
        self.buffer[4] = virtual_channel_frame_count as u8;

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 4.1.2.5.2 Replay Flag
    pub fn set_replay_flag(&mut self, replay_flag: ReplayFlag) {
        let replay_flag = u8::from(replay_flag);

        self.buffer[5] &= !0b1000_0000;
        self.buffer[5] |= replay_flag << 7;
    }

    /// CCSDS 732.0-B-5 - 4.1.2.5.3 Virtual Channel Frame Count Cycle Use Flag
    pub fn set_virtual_channel_frame_count_cycle_use_flag(&mut self, virtual_channel_frame_count_cycle_use_flag: VirtualChannelFrameCountCycleUseFlag) {
        let virtual_channel_frame_count_cycle_use_flag = u8::from(virtual_channel_frame_count_cycle_use_flag);

        self.buffer[5] &= !0b0100_0000;
        self.buffer[5] |= virtual_channel_frame_count_cycle_use_flag << 6;
    }

    /// CCSDS 732.0-B-5 - 4.1.2.5.5 Virtual Channel Frame Count Cycle
    pub fn set_virtual_channel_frame_count_cycle(&mut self, virtual_channel_frame_count_cycle: u8) -> Result<(), TransferFramePrimaryHeaderError> {
        if virtual_channel_frame_count_cycle > VIRTUAL_CHANNEL_FRAME_COUNT_CYCLE_MAXIMUM {
            return Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelFrameCountCycle);
        }

        self.buffer[5] &= !0b0000_1111;
        self.buffer[5] |= virtual_channel_frame_count_cycle;

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn frame_header_error_control_mut(&mut self) -> Option<FrameHeaderErrorControlMut<'_>> {
        if self.buffer.len() != TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + FRAME_HEADER_ERROR_CONTROL_LENGTH {
            return None;
        }

        let frame_header_error_control_start = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let frame_header_error_control_end = frame_header_error_control_start + FRAME_HEADER_ERROR_CONTROL_LENGTH;

        match FrameHeaderErrorControlMut::new(&mut self.buffer[frame_header_error_control_start..frame_header_error_control_end]) {
            Ok(frame_header_error_control) => Some(frame_header_error_control),
            Err(_) => unreachable!(),
        }
    }

    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn frame_header_error_control_encoding_procedure(&mut self) -> Result<(), TransferFramePrimaryHeaderError> {
        if self.buffer.len() != TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + FRAME_HEADER_ERROR_CONTROL_LENGTH {
            return Err(TransferFramePrimaryHeaderError::InvalidLength);
        }

        let codeword = self.codeword();
        let mut systematic_symbols = [0u8; SYSTEMATIC_SYMBOLS];

        systematic_symbols.copy_from_slice(&codeword[..SYSTEMATIC_SYMBOLS]);

        let parity_symbols = ReedSolomonCode::encode(&systematic_symbols);

        self.buffer[6] = (parity_symbols[0] << 4) | parity_symbols[1];
        self.buffer[7] = (parity_symbols[2] << 4) | parity_symbols[3];

        Ok(())
    }

    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn frame_header_error_control_decoding_procedure(&mut self) -> Result<usize, TransferFramePrimaryHeaderError> {
        if self.buffer.len() != TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + FRAME_HEADER_ERROR_CONTROL_LENGTH {
            return Err(TransferFramePrimaryHeaderError::InvalidLength);
        }

        let mut codeword = self.codeword();

        let number_of_corrected_symbols = match ReedSolomonCode::decode(&mut codeword) {
            Ok(number_of_corrected_symbols) => number_of_corrected_symbols,
            Err(frame_header_error_control_error) => return Err(TransferFramePrimaryHeaderError::FrameHeaderErrorControlError(frame_header_error_control_error)),
        };

        self.buffer[0] = (codeword[0] << 4) | codeword[1];
        self.buffer[1] = (codeword[2] << 4) | codeword[3];
        self.buffer[5] = (codeword[4] << 4) | codeword[5];
        self.buffer[6] = (codeword[6] << 4) | codeword[7];
        self.buffer[7] = (codeword[8] << 4) | codeword[9];

        Ok(number_of_corrected_symbols)
    }

    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    fn codeword(&self) -> [u8; CODEWORD_SYMBOLS] {
        let mut codeword = [0u8; CODEWORD_SYMBOLS];
        let octets = [self.buffer[0], self.buffer[1], self.buffer[5], self.buffer[6], self.buffer[7]];

        for (index, octet) in octets.iter().enumerate() {
            codeword[2 * index] = octet >> 4;
            codeword[2 * index + 1] = octet & 0b1111;
        }

        codeword
    }

    /// CCSDS 732.0-B-5 - 4.1.2.6 Frame Header Error Control
    pub fn into_frame_header_error_control_mut(self) -> Option<FrameHeaderErrorControlMut<'a>> {
        let buffer = self.buffer;

        if buffer.len() != TRANSFER_FRAME_PRIMARY_HEADER_LENGTH + FRAME_HEADER_ERROR_CONTROL_LENGTH {
            return None;
        }

        let frame_header_error_control_start = TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
        let frame_header_error_control_end = frame_header_error_control_start + FRAME_HEADER_ERROR_CONTROL_LENGTH;

        match FrameHeaderErrorControlMut::new(&mut buffer[frame_header_error_control_start..frame_header_error_control_end]) {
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
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::frame_header_error_control::FrameHeaderErrorControlError;
    use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header_mut::TransferFramePrimaryHeaderMut;

    fn encoded_header() -> [u8; 8] {
        let mut buffer = [0u8; 8];

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => panic!("invalid transfer frame primary header"),
        };

        assert_eq!(transfer_frame_primary_header.set_transfer_frame_version_number(0b01), Ok(()));
        assert_eq!(transfer_frame_primary_header.set_spacecraft_identifier(0b10_1010_1010), Ok(()));
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_identifier(0b01_0101), Ok(()));
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_frame_count(0x12_3456), Ok(()));
        transfer_frame_primary_header.set_replay_flag(ReplayFlag::ReplayTransferFrame);
        transfer_frame_primary_header.set_virtual_channel_frame_count_cycle_use_flag(VirtualChannelFrameCountCycleUseFlag::Used);
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_frame_count_cycle(0b1001), Ok(()));
        assert_eq!(transfer_frame_primary_header.frame_header_error_control_encoding_procedure(), Ok(()));

        buffer
    }

    #[test]
    fn encodes_fields() {
        let buffer = encoded_header();

        assert_eq!(buffer[..6], [0b0110_1010, 0b1001_0101, 0x12, 0x34, 0x56, 0b1110_1001]);

        let mut buffer = buffer;

        match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => {
                assert_eq!(transfer_frame_primary_header.transfer_frame_version_number(), 0b01);
                assert_eq!(transfer_frame_primary_header.spacecraft_identifier(), 0b10_1010_1010);
                assert_eq!(transfer_frame_primary_header.master_channel_identifier(), 0b0110_1010_1010);
                assert_eq!(transfer_frame_primary_header.virtual_channel_identifier(), 0b01_0101);
                assert_eq!(transfer_frame_primary_header.virtual_channel_frame_count(), 0x12_3456);
                assert_eq!(transfer_frame_primary_header.replay_flag(), ReplayFlag::ReplayTransferFrame);
                assert_eq!(transfer_frame_primary_header.virtual_channel_frame_count_cycle_use_flag(), VirtualChannelFrameCountCycleUseFlag::Used);
                assert_eq!(transfer_frame_primary_header.virtual_channel_frame_count_cycle(), 0b1001);
                assert_eq!(transfer_frame_primary_header.validate(), Ok(()));
            },
            Err(_) => panic!("invalid transfer frame primary header"),
        }
    }

    #[test]
    fn corrects_frame_header_errors() {
        let expected = encoded_header();

        for (corrupted_octets, corrected_symbols) in [([0usize, 0], 1usize), ([1, 5], 2), ([5, 7], 2)] {
            let mut buffer = expected;

            buffer[corrupted_octets[0]] ^= 0x01;

            if corrupted_octets[1] != corrupted_octets[0] {
                buffer[corrupted_octets[1]] ^= 0x10;
            }

            match TransferFramePrimaryHeaderMut::new(&mut buffer) {
                Ok(mut transfer_frame_primary_header) => assert_eq!(transfer_frame_primary_header.frame_header_error_control_decoding_procedure(), Ok(corrected_symbols)),
                Err(_) => panic!("invalid transfer frame primary header"),
            }

            assert_eq!(buffer, expected);
        }
    }

    #[test]
    fn leaves_virtual_channel_frame_count_unprotected() {
        let mut buffer = encoded_header();

        buffer[2] ^= 0xFF;

        match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(mut transfer_frame_primary_header) => assert_eq!(transfer_frame_primary_header.frame_header_error_control_decoding_procedure(), Ok(0)),
            Err(_) => panic!("invalid transfer frame primary header"),
        }
    }

    #[test]
    fn rejects_uncorrectable_frame_header() {
        let mut buffer = encoded_header();

        buffer[0] ^= 0x11;
        buffer[1] ^= 0x11;

        match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(mut transfer_frame_primary_header) => assert!(matches!(transfer_frame_primary_header.frame_header_error_control_decoding_procedure(), Ok(_) | Err(TransferFramePrimaryHeaderError::FrameHeaderErrorControlError(FrameHeaderErrorControlError::UncorrectableErrors)))),
            Err(_) => panic!("invalid transfer frame primary header"),
        }
    }

    #[test]
    fn rejects_absent_frame_header_error_control() {
        let mut buffer = [0u8; 6];

        match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(mut transfer_frame_primary_header) => {
                assert!(transfer_frame_primary_header.frame_header_error_control_mut().is_none());
                assert_eq!(transfer_frame_primary_header.frame_header_error_control_encoding_procedure(), Err(TransferFramePrimaryHeaderError::InvalidLength));
                assert_eq!(transfer_frame_primary_header.frame_header_error_control_decoding_procedure(), Err(TransferFramePrimaryHeaderError::InvalidLength));
            },
            Err(_) => panic!("invalid transfer frame primary header"),
        }
    }

    #[test]
    fn rejects_invalid_values() {
        let mut buffer = [0u8; 6];

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(_) => panic!("invalid transfer frame primary header"),
        };

        assert_eq!(transfer_frame_primary_header.set_transfer_frame_version_number(0b100), Err(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber));
        assert_eq!(transfer_frame_primary_header.set_spacecraft_identifier(0x400), Err(TransferFramePrimaryHeaderError::InvalidSpacecraftIdentifier));
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_identifier(64), Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelIdentifier));
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_frame_count(0x100_0000), Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelFrameCount));
        assert_eq!(transfer_frame_primary_header.set_virtual_channel_frame_count_cycle(16), Err(TransferFramePrimaryHeaderError::InvalidVirtualChannelFrameCountCycle));
        assert_eq!(transfer_frame_primary_header.validate(), Err(TransferFramePrimaryHeaderError::InvalidTransferFrameVersionNumber));
        assert!(matches!(TransferFramePrimaryHeaderMut::new(&mut [0u8; 7]), Err(TransferFramePrimaryHeaderError::InvalidLength)));
    }

    #[test]
    fn reads_and_writes_octets_in_place() {
        let mut buffer = [0u8; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH];

        let mut transfer_frame_primary_header = match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        assert_eq!(transfer_frame_primary_header.buffer(), &[0u8; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH]);

        transfer_frame_primary_header.buffer_mut().fill(0xFF);

        assert_eq!(transfer_frame_primary_header.buffer(), &[0xFF; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH]);
        assert_eq!(buffer, [0xFF; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH]);
    }

    #[test]
    fn into_subfields_outlive_transfer_frame_primary_header_mut() {
        let mut buffer = [0u8; 8];

        let frame_header_error_control = match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.into_frame_header_error_control_mut(),
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        match frame_header_error_control {
            Some(mut frame_header_error_control) => frame_header_error_control.set_frame_header_error_control(0xABCD),
            None => panic!("missing frame header error control"),
        }

        assert_eq!(buffer, [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAB, 0xCD]);

        let mut buffer = [0u8; TRANSFER_FRAME_PRIMARY_HEADER_LENGTH];

        let frame_header_error_control = match TransferFramePrimaryHeaderMut::new(&mut buffer) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header.into_frame_header_error_control_mut(),
            Err(transfer_frame_primary_header_error) => panic!("invalid transfer frame primary header: {:?}", transfer_frame_primary_header_error),
        };

        assert!(frame_header_error_control.is_none());
    }
}
