pub use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;

use crate::function::OnlyIdleDataTransferFrameGeneration;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service::MasterChannelIdentifier;

/// CCSDS 732.0-B-5 - 4.2.5 Virtual Channel Multiplexing Function
pub struct VirtualChannelMultiplexingFunction<'c, 'b> {
    master_channel_identifier: MasterChannelIdentifier,
    transfer_frame_length: usize,
    valid_virtual_channel_identifiers: &'c [u8],
    only_idle_data_transfer_frame_generation: Option<OnlyIdleDataTransferFrameGeneration>,
    buffer: &'b mut [u8],
}

impl<'c, 'b> VirtualChannelMultiplexingFunction<'c, 'b> {
    /// CCSDS 732.0-B-5 - 4.2.5.4 Virtual Channel Multiplexing Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channel: MasterChannelManagedParameters<'c>, only_master_channel: bool, buffer: &'b mut [u8]) -> Result<Self, VirtualChannelMultiplexingFunctionError> {
        for validated in [physical_channel.validate(), master_channel.validate()] {
            if let Err(managed_parameters_error) = validated {
                return Err(VirtualChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        let master_channel_identifier = master_channel.master_channel_identifier();

        if !physical_channel.matches(&master_channel_identifier) {
            return Err(VirtualChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier);
        }

        let only_idle_data_transfer_frame_generation = if only_master_channel {
            let only_idle_data_transfer_frame_generation = match OnlyIdleDataTransferFrameGeneration::new(&physical_channel, master_channel_identifier) {
                Ok(only_idle_data_transfer_frame_generation) => only_idle_data_transfer_frame_generation,
                Err(managed_parameters_error) => return Err(VirtualChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error)),
            };

            if buffer.len() != only_idle_data_transfer_frame_generation.transfer_frame_length() {
                return Err(VirtualChannelMultiplexingFunctionError::InvalidBufferLength);
            }

            Some(only_idle_data_transfer_frame_generation)
        } else {
            None
        };

        Ok(Self { master_channel_identifier, transfer_frame_length: physical_channel.transfer_frame_length, valid_virtual_channel_identifiers: master_channel.valid_virtual_channel_identifiers, only_idle_data_transfer_frame_generation, buffer })
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        self.master_channel_identifier == *master_channel_identifier
    }

    /// CCSDS 732.0-B-5 - 4.2.5.2 Virtual Channel Multiplexing Function
    pub fn multiplex<'a>(&'a mut self, transfer_frame: Option<&'a [u8]>) -> Result<Option<&'a [u8]>, VirtualChannelMultiplexingFunctionError> {
        match transfer_frame {
            Some(transfer_frame) => {
                if transfer_frame.len() != self.transfer_frame_length {
                    return Err(VirtualChannelMultiplexingFunctionError::InvalidTransferFrameLength);
                }

                let transfer_frame_primary_header_start = 0usize;
                let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

                let transfer_frame_primary_header = match TransferFramePrimaryHeader::new(&transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
                    Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
                    Err(transfer_frame_primary_header_error) => return Err(VirtualChannelMultiplexingFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
                };

                if MasterChannelIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header) != self.master_channel_identifier {
                    return Err(VirtualChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier);
                }

                if !self.valid_virtual_channel_identifiers.contains(&transfer_frame_primary_header.virtual_channel_identifier()) {
                    return Err(VirtualChannelMultiplexingFunctionError::InvalidVirtualChannelIdentifier);
                }

                Ok(Some(transfer_frame))
            },
            None => match &mut self.only_idle_data_transfer_frame_generation {
                Some(only_idle_data_transfer_frame_generation) => match only_idle_data_transfer_frame_generation.generate(self.buffer) {
                    Ok(transfer_frame) => Ok(Some(transfer_frame)),
                    Err(transfer_frame_primary_header_error) => Err(VirtualChannelMultiplexingFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
                },
                None => Ok(None),
            },
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;
    use crate::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
    use crate::service::test::master_channel_identifier;

    #[test]
    fn rejects_invalid_managed_parameters() {
        let mut buffer = [0u8; 16];

        assert!(VirtualChannelMultiplexingFunction::new(physical_channel(16), master_channel(1), true, &mut buffer).is_ok());
        assert!(VirtualChannelMultiplexingFunction::new(physical_channel(16), master_channel(1), false, &mut []).is_ok());
        assert!(matches!(VirtualChannelMultiplexingFunction::new(physical_channel(16), master_channel(1), true, &mut buffer[..15]), Err(VirtualChannelMultiplexingFunctionError::InvalidBufferLength)));
        assert!(matches!(VirtualChannelMultiplexingFunction::new(physical_channel(16), master_channel(3), false, &mut []), Err(VirtualChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier)));
    }

    #[test]
    fn multiplexes_transfer_frames() {
        let mut buffer = [0u8; 16];

        let mut virtual_channel_multiplexing_function = match VirtualChannelMultiplexingFunction::new(physical_channel(16), master_channel(1), true, &mut buffer) {
            Ok(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
            Err(virtual_channel_multiplexing_function_error) => panic!("invalid virtual channel multiplexing function: {:?}", virtual_channel_multiplexing_function_error),
        };

        let mut transfer_frame = [0u8; 16];

        transfer_frame[0] = 0x40;
        transfer_frame[1] = 0x41;

        assert!(virtual_channel_multiplexing_function.matches(&master_channel_identifier(1)));
        assert!(!virtual_channel_multiplexing_function.matches(&master_channel_identifier(2)));
        assert_eq!(virtual_channel_multiplexing_function.multiplex(Some(&transfer_frame)), Ok(Some(&transfer_frame[..])));
        assert_eq!(virtual_channel_multiplexing_function.multiplex(Some(&transfer_frame[..15])), Err(VirtualChannelMultiplexingFunctionError::InvalidTransferFrameLength));

        transfer_frame[1] = 0x44;

        assert_eq!(virtual_channel_multiplexing_function.multiplex(Some(&transfer_frame)), Err(VirtualChannelMultiplexingFunctionError::InvalidVirtualChannelIdentifier));

        transfer_frame[1] = 0x7F;

        assert_eq!(virtual_channel_multiplexing_function.multiplex(Some(&transfer_frame)), Err(VirtualChannelMultiplexingFunctionError::InvalidVirtualChannelIdentifier));

        transfer_frame[1] = 0x81;

        assert_eq!(virtual_channel_multiplexing_function.multiplex(Some(&transfer_frame)), Err(VirtualChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier));

        transfer_frame[0] = 0x00;
        transfer_frame[1] = 0x41;

        assert_eq!(virtual_channel_multiplexing_function.multiplex(Some(&transfer_frame)), Err(VirtualChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier));
    }

    #[test]
    fn creates_only_idle_data_transfer_frames() {
        let mut buffer = [0u8; 16];

        let mut virtual_channel_multiplexing_function = match VirtualChannelMultiplexingFunction::new(physical_channel(16), master_channel(1), true, &mut buffer) {
            Ok(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
            Err(virtual_channel_multiplexing_function_error) => panic!("invalid virtual channel multiplexing function: {:?}", virtual_channel_multiplexing_function_error),
        };

        assert_eq!(virtual_channel_multiplexing_function.multiplex(None), Ok(Some(&[0x40, 0x7F, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x6D, 0xB6, 0xD8, 0x61, 0x00, 0x00][..])));
        assert_eq!(virtual_channel_multiplexing_function.multiplex(None), Ok(Some(&[0x40, 0x7F, 0x00, 0x00, 0x00, 0x00, 0x45, 0x1F, 0x11, 0xF1, 0x97, 0x16, 0x72, 0x3C, 0x00, 0x00][..])));
    }

    #[test]
    fn creates_nothing_with_multiple_master_channels() {
        let mut virtual_channel_multiplexing_function = match VirtualChannelMultiplexingFunction::new(physical_channel(16), master_channel(1), false, &mut []) {
            Ok(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
            Err(virtual_channel_multiplexing_function_error) => panic!("invalid virtual channel multiplexing function: {:?}", virtual_channel_multiplexing_function_error),
        };

        assert_eq!(virtual_channel_multiplexing_function.multiplex(None), Ok(None));
    }
}
