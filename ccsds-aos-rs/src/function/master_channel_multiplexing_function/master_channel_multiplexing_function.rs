pub use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;

use crate::function::OnlyIdleDataTransferFrameGeneration;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service::MasterChannelIdentifier;

/// CCSDS 732.0-B-5 - 4.2.6 Master Channel Multiplexing Function
pub struct MasterChannelMultiplexingFunction<'c, 'b> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
    only_idle_data_transfer_frame_generation: OnlyIdleDataTransferFrameGeneration,
    buffer: &'b mut [u8],
}

impl<'c, 'b> MasterChannelMultiplexingFunction<'c, 'b> {
    /// CCSDS 732.0-B-5 - 4.2.6.4 Master Channel Multiplexing Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, only_idle_data_master_channel: MasterChannelManagedParameters<'c>, buffer: &'b mut [u8]) -> Result<Self, MasterChannelMultiplexingFunctionError> {
        for validated in [physical_channel.validate(), only_idle_data_master_channel.validate()] {
            if let Err(managed_parameters_error) = validated {
                return Err(MasterChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        let master_channel_identifier = only_idle_data_master_channel.master_channel_identifier();

        if !physical_channel.matches(&master_channel_identifier) {
            return Err(MasterChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier);
        }

        let only_idle_data_transfer_frame_generation = match OnlyIdleDataTransferFrameGeneration::new(&physical_channel, master_channel_identifier) {
            Ok(only_idle_data_transfer_frame_generation) => only_idle_data_transfer_frame_generation,
            Err(managed_parameters_error) => return Err(MasterChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error)),
        };

        if buffer.len() != only_idle_data_transfer_frame_generation.transfer_frame_length() {
            return Err(MasterChannelMultiplexingFunctionError::InvalidBufferLength);
        }

        Ok(Self { physical_channel, only_idle_data_transfer_frame_generation, buffer })
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        self.physical_channel.matches(master_channel_identifier)
    }

    /// CCSDS 732.0-B-5 - 4.2.6.2 Master Channel Multiplexing Function
    pub fn multiplex<'a>(&'a mut self, transfer_frame: Option<&'a [u8]>) -> Result<&'a [u8], MasterChannelMultiplexingFunctionError> {
        match transfer_frame {
            Some(transfer_frame) => {
                if transfer_frame.len() != self.physical_channel.transfer_frame_length {
                    return Err(MasterChannelMultiplexingFunctionError::InvalidTransferFrameLength);
                }

                let transfer_frame_primary_header_start = 0usize;
                let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

                let transfer_frame_primary_header = match TransferFramePrimaryHeader::new(&transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
                    Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
                    Err(transfer_frame_primary_header_error) => return Err(MasterChannelMultiplexingFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
                };

                if !self.physical_channel.matches(&MasterChannelIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header)) {
                    return Err(MasterChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier);
                }

                Ok(transfer_frame)
            },
            None => match self.only_idle_data_transfer_frame_generation.generate(self.buffer) {
                Ok(transfer_frame) => Ok(transfer_frame),
                Err(transfer_frame_primary_header_error) => Err(MasterChannelMultiplexingFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
            },
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;
    use crate::function::master_channel_multiplexing_function::master_channel_multiplexing_function::MasterChannelMultiplexingFunction;
    use crate::service::test::master_channel_identifier;

    #[test]
    fn rejects_invalid_managed_parameters() {
        let mut buffer = [0u8; 16];

        assert!(MasterChannelMultiplexingFunction::new(physical_channel(16), master_channel(2), &mut buffer).is_ok());
        assert!(matches!(MasterChannelMultiplexingFunction::new(physical_channel(16), master_channel(2), &mut buffer[..15]), Err(MasterChannelMultiplexingFunctionError::InvalidBufferLength)));
        assert!(matches!(MasterChannelMultiplexingFunction::new(physical_channel(16), master_channel(3), &mut buffer), Err(MasterChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier)));
    }

    #[test]
    fn multiplexes_transfer_frames() {
        let mut buffer = [0u8; 16];

        let mut master_channel_multiplexing_function = match MasterChannelMultiplexingFunction::new(physical_channel(16), master_channel(2), &mut buffer) {
            Ok(master_channel_multiplexing_function) => master_channel_multiplexing_function,
            Err(master_channel_multiplexing_function_error) => panic!("invalid master channel multiplexing function: {:?}", master_channel_multiplexing_function_error),
        };

        let mut transfer_frame = [0u8; 16];

        transfer_frame[0] = 0x40;
        transfer_frame[1] = 0x41;

        assert!(master_channel_multiplexing_function.matches(&master_channel_identifier(1)));
        assert!(master_channel_multiplexing_function.matches(&master_channel_identifier(2)));
        assert!(!master_channel_multiplexing_function.matches(&master_channel_identifier(3)));
        assert_eq!(master_channel_multiplexing_function.multiplex(Some(&transfer_frame)), Ok(&transfer_frame[..]));
        assert_eq!(master_channel_multiplexing_function.multiplex(Some(&transfer_frame[..15])), Err(MasterChannelMultiplexingFunctionError::InvalidTransferFrameLength));

        transfer_frame[1] = 0xC1;

        assert_eq!(master_channel_multiplexing_function.multiplex(Some(&transfer_frame)), Err(MasterChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier));
    }

    #[test]
    fn creates_only_idle_data_transfer_frames() {
        let mut buffer = [0u8; 16];

        let mut master_channel_multiplexing_function = match MasterChannelMultiplexingFunction::new(physical_channel(16), master_channel(2), &mut buffer) {
            Ok(master_channel_multiplexing_function) => master_channel_multiplexing_function,
            Err(master_channel_multiplexing_function_error) => panic!("invalid master channel multiplexing function: {:?}", master_channel_multiplexing_function_error),
        };

        assert_eq!(master_channel_multiplexing_function.multiplex(None), Ok(&[0x40, 0xBF, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x6D, 0xB6, 0xD8, 0x61, 0x00, 0x00][..]));
    }
}
