use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;

pub use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;

/// CCSDS 232.0-B-4 - 4.3.6 Virtual Channel Multiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualChannelMultiplexingFunction<'c> {
    master_channel_identifier: MasterChannelIdentifier,
    master_channel: MasterChannelManagedParameters<'c>,
    presence_of_frame_error_control: bool,
}

impl<'c> VirtualChannelMultiplexingFunction<'c> {
    /// CCSDS 232.0-B-4 - 4.3.6 Virtual Channel Multiplexing Function
    pub fn new(physical_channel: &PhysicalChannelManagedParameters<'_>, master_channel: MasterChannelManagedParameters<'c>) -> Result<Self, VirtualChannelMultiplexingFunctionError> {
        if let Err(managed_parameters_error) = master_channel.validate() {
            return Err(VirtualChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let master_channel_identifier = MasterChannelIdentifier { transfer_frame_version_number: physical_channel.transfer_frame_version_number, spacecraft_identifier: master_channel.spacecraft_identifier };

        Ok(Self { master_channel_identifier, master_channel, presence_of_frame_error_control: physical_channel.presence_of_frame_error_control })
    }

    /// CCSDS 232.0-B-4 - 2.1.3 Addressing
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        self.master_channel_identifier == *master_channel_identifier
    }

    /// CCSDS 232.0-B-4 - 4.3.6 Virtual Channel Multiplexing Function
    pub fn multiplex<'a>(&self, transfer_frame: &'a mut [u8]) -> Result<&'a mut [u8], VirtualChannelMultiplexingFunctionError> {
        let tc_transfer_frame = match TcTransferFrame::new(transfer_frame, self.presence_of_frame_error_control) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(tc_transfer_frame_error) => return Err(VirtualChannelMultiplexingFunctionError::TcTransferFrameError(tc_transfer_frame_error)),
        };

        if let Err(tc_transfer_frame_error) = tc_transfer_frame.validate() {
            return Err(VirtualChannelMultiplexingFunctionError::TcTransferFrameError(tc_transfer_frame_error));
        }

        let global_virtual_channel_identifier = GlobalVirtualChannelIdentifier::from_transfer_frame_primary_header(&tc_transfer_frame.transfer_frame_primary_header());

        if global_virtual_channel_identifier.master_channel_identifier != self.master_channel_identifier || !self.master_channel.valid_virtual_channel_identifiers.contains(&global_virtual_channel_identifier.virtual_channel_identifier) {
            return Err(VirtualChannelMultiplexingFunctionError::UnmanagedServiceAccessPoint);
        }

        if transfer_frame.len() > self.master_channel.maximum_transfer_frame_length {
            return Err(VirtualChannelMultiplexingFunctionError::InvalidTransferFrameLength);
        }

        Ok(transfer_frame)
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::test::transfer_frame;
    use crate::function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunctionError;
    use crate::function::virtual_channel_multiplexing_function::virtual_channel_multiplexing_function::VirtualChannelMultiplexingFunction;
    use crate::protocol_data_unit::tc_transfer_frame::TcTransferFrameError;
    use crate::service::MasterChannelIdentifier;

    fn function() -> VirtualChannelMultiplexingFunction<'static> {
        match VirtualChannelMultiplexingFunction::new(&physical_channel(true), master_channel()) {
            Ok(function) => function,
            Err(error) => panic!("{:?}", error),
        }
    }

    #[test]
    fn validates_managed_parameters() {
        let mut invalid_master_channel = master_channel();

        invalid_master_channel.spacecraft_identifier = 0x400;

        assert_eq!(VirtualChannelMultiplexingFunction::new(&physical_channel(true), invalid_master_channel), Err(VirtualChannelMultiplexingFunctionError::ManagedParametersError(ManagedParametersError::InvalidSpacecraftIdentifier)));
    }

    #[test]
    fn matches_master_channel_identifier() {
        let function = function();

        assert!(function.matches(&MasterChannelIdentifier { transfer_frame_version_number: 0, spacecraft_identifier: 0x2A }));
        assert!(!function.matches(&MasterChannelIdentifier { transfer_frame_version_number: 0, spacecraft_identifier: 0x2B }));
    }

    #[test]
    fn multiplexes_transfer_frames() {
        let function = function();
        let mut managed_transfer_frame = transfer_frame::<8>(0x2A, 4, true);
        let expected = managed_transfer_frame;

        match function.multiplex(&mut managed_transfer_frame) {
            Ok(transfer_frame) => assert_eq!(transfer_frame, &expected[..]),
            Err(error) => panic!("{:?}", error),
        }
    }

    #[test]
    fn rejects_unmanaged_transfer_frames() {
        let function = function();
        let mut unmanaged_virtual_channel = transfer_frame::<8>(0x2A, 9, true);
        let mut unmanaged_spacecraft = transfer_frame::<8>(0x2B, 4, true);
        let mut inconsistent_frame_length = transfer_frame::<8>(0x2A, 4, true);

        inconsistent_frame_length[3] = 0x09;

        assert_eq!(function.multiplex(&mut unmanaged_virtual_channel), Err(VirtualChannelMultiplexingFunctionError::UnmanagedServiceAccessPoint));
        assert_eq!(function.multiplex(&mut unmanaged_spacecraft), Err(VirtualChannelMultiplexingFunctionError::UnmanagedServiceAccessPoint));
        assert!(matches!(function.multiplex(&mut inconsistent_frame_length), Err(VirtualChannelMultiplexingFunctionError::TcTransferFrameError(TcTransferFrameError::InvalidFrameLength))));
    }
}
