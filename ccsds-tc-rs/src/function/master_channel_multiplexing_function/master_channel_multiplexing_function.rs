use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::protocol_data_unit::tc_transfer_frame::tc_transfer_frame::TcTransferFrame;

pub use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;

/// CCSDS 232.0-B-4 - 4.3.7 Master Channel Multiplexing Function
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MasterChannelMultiplexingFunction<'c> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
}

impl<'c> MasterChannelMultiplexingFunction<'c> {
    /// CCSDS 232.0-B-4 - 4.3.7 Master Channel Multiplexing Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>) -> Result<Self, MasterChannelMultiplexingFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(MasterChannelMultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        Ok(Self { physical_channel })
    }

    /// CCSDS 232.0-B-4 - 4.3.7 Master Channel Multiplexing Function
    pub fn multiplex<'a>(&self, transfer_frame: &'a mut [u8]) -> Result<&'a mut [u8], MasterChannelMultiplexingFunctionError> {
        let tc_transfer_frame = match TcTransferFrame::new(transfer_frame, self.physical_channel.presence_of_frame_error_control) {
            Ok(tc_transfer_frame) => tc_transfer_frame,
            Err(tc_transfer_frame_error) => return Err(MasterChannelMultiplexingFunctionError::TcTransferFrameError(tc_transfer_frame_error)),
        };

        if let Err(tc_transfer_frame_error) = tc_transfer_frame.validate() {
            return Err(MasterChannelMultiplexingFunctionError::TcTransferFrameError(tc_transfer_frame_error));
        }

        let transfer_frame_version_number = tc_transfer_frame.transfer_frame_primary_header().transfer_frame_version_number();
        let spacecraft_identifier = tc_transfer_frame.transfer_frame_primary_header().spacecraft_identifier();

        if transfer_frame_version_number != self.physical_channel.transfer_frame_version_number || !self.physical_channel.valid_spacecraft_identifiers.contains(&spacecraft_identifier) {
            return Err(MasterChannelMultiplexingFunctionError::UnmanagedServiceAccessPoint);
        }

        if transfer_frame.len() > self.physical_channel.maximum_transfer_frame_length {
            return Err(MasterChannelMultiplexingFunctionError::InvalidTransferFrameLength);
        }

        Ok(transfer_frame)
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::ManagedParametersError;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::master_channel_multiplexing_function::MasterChannelMultiplexingFunctionError;
    use crate::function::master_channel_multiplexing_function::master_channel_multiplexing_function::MasterChannelMultiplexingFunction;
    use crate::function::test::transfer_frame;

    fn function() -> MasterChannelMultiplexingFunction<'static> {
        match MasterChannelMultiplexingFunction::new(physical_channel(true)) {
            Ok(function) => function,
            Err(error) => panic!("{:?}", error),
        }
    }

    #[test]
    fn validates_managed_parameters() {
        let mut invalid_physical_channel = physical_channel(true);

        invalid_physical_channel.transfer_frame_version_number = 1;

        assert_eq!(MasterChannelMultiplexingFunction::new(invalid_physical_channel), Err(MasterChannelMultiplexingFunctionError::ManagedParametersError(ManagedParametersError::InvalidTransferFrameVersionNumber)));
    }

    #[test]
    fn multiplexes_transfer_frames() {
        let function = function();
        let mut managed_transfer_frame = transfer_frame::<8>(0x2A, 9, true);
        let expected = managed_transfer_frame;

        match function.multiplex(&mut managed_transfer_frame) {
            Ok(transfer_frame) => assert_eq!(transfer_frame, &expected[..]),
            Err(error) => panic!("{:?}", error),
        }
    }

    #[test]
    fn rejects_unmanaged_transfer_frames() {
        let function = function();
        let mut unmanaged_spacecraft = transfer_frame::<8>(0x2B, 1, true);

        assert_eq!(function.multiplex(&mut unmanaged_spacecraft), Err(MasterChannelMultiplexingFunctionError::UnmanagedServiceAccessPoint));
    }
}
