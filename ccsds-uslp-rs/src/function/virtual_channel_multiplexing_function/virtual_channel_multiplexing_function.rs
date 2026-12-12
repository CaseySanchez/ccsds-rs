pub use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;

use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::transfer_frame_address;
use crate::function::valid_transfer_frame_length;
use crate::service::MasterChannelIdentifier;

/// CCSDS 732.1-B-3 - 4.2.8 Virtual Channel Multiplexing Function
pub struct VirtualChannelMultiplexingFunction<'c> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
    master_channel: MasterChannelManagedParameters<'c>,
}

impl<'c> VirtualChannelMultiplexingFunction<'c> {
    /// CCSDS 732.1-B-3 - 4.2.8 Virtual Channel Multiplexing Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channel: MasterChannelManagedParameters<'c>) -> Result<Self, VirtualChannelMultiplexingFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(VirtualChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        if let Err(managed_parameters_error) = master_channel.validate(&physical_channel) {
            return Err(VirtualChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        Ok(Self { physical_channel, master_channel })
    }

    /// CCSDS 732.1-B-3 - 2.1.3 Addressing
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        self.master_channel.master_channel_identifier() == *master_channel_identifier
    }

    /// CCSDS 732.1-B-3 - 4.2.8.2 Virtual Channel Multiplexing Function
    pub fn multiplex<'a>(&self, transfer_frame: &'a [u8]) -> Result<&'a [u8], VirtualChannelMultiplexingFunctionError> {
        let transfer_frame_address = match transfer_frame_address(transfer_frame) {
            Some(transfer_frame_address) => transfer_frame_address,
            None => return Err(VirtualChannelMultiplexingFunctionError::InvalidTransferFrameLength),
        };

        if !valid_transfer_frame_length(self.master_channel.master_channel_transfer_frame_type, self.physical_channel.transfer_frame_length, transfer_frame_address.end_of_frame_primary_header_flag, transfer_frame) {
            return Err(VirtualChannelMultiplexingFunctionError::InvalidTransferFrameLength);
        }

        let global_virtual_channel_identifier = transfer_frame_address.global_multiplexer_access_point_identifier.global_virtual_channel_identifier;

        if !self.matches(&global_virtual_channel_identifier.master_channel_identifier) {
            return Err(VirtualChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier);
        }

        if !self.master_channel.valid_virtual_channel_identifiers.contains(&global_virtual_channel_identifier.virtual_channel_identifier) {
            return Err(VirtualChannelMultiplexingFunctionError::InvalidVirtualChannelIdentifier);
        }

        Ok(transfer_frame)
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;
    use crate::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
    use crate::service::test::master_channel_identifier;

    fn virtual_channel_multiplexing_function(transfer_frame_type: TransferFrameType) -> VirtualChannelMultiplexingFunction<'static> {
        match VirtualChannelMultiplexingFunction::new(physical_channel(transfer_frame_type, 16, false), master_channel(transfer_frame_type, false)) {
            Ok(virtual_channel_multiplexing_function) => virtual_channel_multiplexing_function,
            Err(virtual_channel_multiplexing_function_error) => panic!("invalid virtual channel multiplexing function: {:?}", virtual_channel_multiplexing_function_error),
        }
    }

    #[test]
    fn rejects_invalid_managed_parameters() {
        assert!(matches!(VirtualChannelMultiplexingFunction::new(physical_channel(TransferFrameType::FixedLength, 16, false), master_channel(TransferFrameType::VariableLength, false)), Err(VirtualChannelMultiplexingFunctionError::ManagedParametersError(ManagedParametersError::InvalidTransferFrameType))));
        assert!(matches!(VirtualChannelMultiplexingFunction::new(physical_channel(TransferFrameType::FixedLength, 8, false), master_channel(TransferFrameType::FixedLength, false)), Err(VirtualChannelMultiplexingFunctionError::ManagedParametersError(ManagedParametersError::InvalidTransferFrameLength))));
    }

    #[test]
    fn multiplexes_fixed_length_transfer_frames() {
        let virtual_channel_multiplexing_function = virtual_channel_multiplexing_function(TransferFrameType::FixedLength);
        let mut transfer_frame = [0u8; 16];

        transfer_frame[..4].copy_from_slice(&[0xC1, 0x23, 0x40, 0x20]);

        assert!(virtual_channel_multiplexing_function.matches(&master_channel_identifier(SPACECRAFT_IDENTIFIER)));
        assert!(!virtual_channel_multiplexing_function.matches(&master_channel_identifier(0x1235)));
        assert_eq!(virtual_channel_multiplexing_function.multiplex(&transfer_frame), Ok(&transfer_frame[..]));
        assert_eq!(virtual_channel_multiplexing_function.multiplex(&transfer_frame[..15]), Err(VirtualChannelMultiplexingFunctionError::InvalidTransferFrameLength));
        assert_eq!(virtual_channel_multiplexing_function.multiplex(&transfer_frame[..3]), Err(VirtualChannelMultiplexingFunctionError::InvalidTransferFrameLength));

        transfer_frame[3] = 0x21;

        assert_eq!(virtual_channel_multiplexing_function.multiplex(&transfer_frame), Err(VirtualChannelMultiplexingFunctionError::InvalidTransferFrameLength));

        transfer_frame[2] = 0x40;
        transfer_frame[3] = 0x80;

        assert_eq!(virtual_channel_multiplexing_function.multiplex(&transfer_frame), Err(VirtualChannelMultiplexingFunctionError::InvalidVirtualChannelIdentifier));

        transfer_frame[2] = 0x47;
        transfer_frame[3] = 0xE0;

        assert_eq!(virtual_channel_multiplexing_function.multiplex(&transfer_frame), Err(VirtualChannelMultiplexingFunctionError::InvalidVirtualChannelIdentifier));

        transfer_frame[1] = 0x24;
        transfer_frame[2] = 0x40;
        transfer_frame[3] = 0x20;

        assert_eq!(virtual_channel_multiplexing_function.multiplex(&transfer_frame), Err(VirtualChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier));

        transfer_frame[0] = 0x01;
        transfer_frame[1] = 0x23;

        assert_eq!(virtual_channel_multiplexing_function.multiplex(&transfer_frame), Err(VirtualChannelMultiplexingFunctionError::InvalidMasterChannelIdentifier));
    }

    #[test]
    fn multiplexes_variable_length_transfer_frames() {
        let virtual_channel_multiplexing_function = virtual_channel_multiplexing_function(TransferFrameType::VariableLength);
        let mut transfer_frame = [0u8; 17];

        transfer_frame[..4].copy_from_slice(&[0xC1, 0x23, 0x40, 0x20]);

        assert_eq!(virtual_channel_multiplexing_function.multiplex(&transfer_frame[..16]), Ok(&transfer_frame[..16]));
        assert_eq!(virtual_channel_multiplexing_function.multiplex(&transfer_frame[..8]), Ok(&transfer_frame[..8]));
        assert_eq!(virtual_channel_multiplexing_function.multiplex(&transfer_frame[..7]), Err(VirtualChannelMultiplexingFunctionError::InvalidTransferFrameLength));
        assert_eq!(virtual_channel_multiplexing_function.multiplex(&transfer_frame), Err(VirtualChannelMultiplexingFunctionError::InvalidTransferFrameLength));

        transfer_frame[3] = 0x21;

        assert_eq!(virtual_channel_multiplexing_function.multiplex(&transfer_frame[..6]), Ok(&transfer_frame[..6]));
        assert_eq!(virtual_channel_multiplexing_function.multiplex(&transfer_frame[..5]), Err(VirtualChannelMultiplexingFunctionError::InvalidTransferFrameLength));
    }
}
