pub use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunctionError;
pub use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingRoute;
pub use crate::function::master_channel_demultiplexing_function::MasterChannelFrameServiceAccessPoint;

use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::function::transfer_frame_address;

/// CCSDS 732.1-B-3 - 4.3.10 Master Channel Demultiplexing Function
pub struct MasterChannelDemultiplexingFunction<'c, 'b> {
    master_channels: &'c [MasterChannelManagedParameters<'c>],
    master_channel_frame_service_access_points: &'b mut [MasterChannelFrameServiceAccessPoint],
}

impl<'c, 'b> MasterChannelDemultiplexingFunction<'c, 'b> {
    /// CCSDS 732.1-B-3 - 4.3.10 Master Channel Demultiplexing Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channels: &'c [MasterChannelManagedParameters<'c>], master_channel_frame_service_access_points: &'b mut [MasterChannelFrameServiceAccessPoint]) -> Result<Self, MasterChannelDemultiplexingFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(MasterChannelDemultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        for master_channel in master_channels {
            if let Err(managed_parameters_error) = master_channel.validate(&physical_channel) {
                return Err(MasterChannelDemultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
            }
        }

        for master_channel_frame_service_access_point in master_channel_frame_service_access_points.iter() {
            if !master_channels.iter().any(|master_channel| master_channel.master_channel_identifier() == master_channel_frame_service_access_point.master_channel_identifier) {
                return Err(MasterChannelDemultiplexingFunctionError::InvalidMasterChannelIdentifier);
            }
        }

        Ok(Self { master_channels, master_channel_frame_service_access_points })
    }

    /// CCSDS 732.1-B-3 - 3.10 Master Channel Frame Service
    pub fn master_channel_frame_service_access_points(&self) -> &[MasterChannelFrameServiceAccessPoint] {
        self.master_channel_frame_service_access_points
    }

    /// CCSDS 732.1-B-3 - 4.3.10.2 Master Channel Demultiplexing Function
    pub fn demultiplex(&mut self, transfer_frame: &[u8]) -> Result<Option<MasterChannelDemultiplexingRoute>, MasterChannelDemultiplexingFunctionError> {
        let transfer_frame_address = match transfer_frame_address(transfer_frame) {
            Some(transfer_frame_address) => transfer_frame_address,
            None => return Err(MasterChannelDemultiplexingFunctionError::InvalidTransferFrameLength),
        };

        let master_channel_identifier = transfer_frame_address.global_multiplexer_access_point_identifier.global_virtual_channel_identifier.master_channel_identifier;

        if !self.master_channels.iter().any(|master_channel| master_channel.master_channel_identifier() == master_channel_identifier) {
            return Ok(None);
        }

        for master_channel_frame_service_access_point in self.master_channel_frame_service_access_points.iter_mut() {
            if master_channel_frame_service_access_point.master_channel_identifier == master_channel_identifier {
                let frame_loss_flag = master_channel_frame_service_access_point.frame_loss_flag;

                master_channel_frame_service_access_point.frame_loss_flag = false;

                return Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier, frame_loss_flag }));
            }
        }

        Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelReception(master_channel_identifier)))
    }

    /// CCSDS 732.1-B-3 - 4.3.10.3 Master Channel Demultiplexing Function
    pub fn frame_loss_signal(&mut self) {
        for master_channel_frame_service_access_point in self.master_channel_frame_service_access_points.iter_mut() {
            master_channel_frame_service_access_point.frame_loss_flag = true;
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::TransferFrameType;
    use crate::function::managed_parameters::test::SPACECRAFT_IDENTIFIER;
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunctionError;
    use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingRoute;
    use crate::function::master_channel_demultiplexing_function::MasterChannelFrameServiceAccessPoint;
    use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
    use crate::service::test::master_channel_identifier;

    const TRANSFER_FRAME: [u8; 8] = [0xC1, 0x23, 0x40, 0x20, 0x00, 0x07, 0x80, 0x00];

    #[test]
    fn rejects_unmanaged_access_points() {
        let master_channels = [master_channel(TransferFrameType::VariableLength, false)];
        let mut master_channel_frame_service_access_points = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(0x1235))];

        assert!(matches!(MasterChannelDemultiplexingFunction::new(physical_channel(TransferFrameType::VariableLength, 16, false), &master_channels, &mut master_channel_frame_service_access_points), Err(MasterChannelDemultiplexingFunctionError::InvalidMasterChannelIdentifier)));
    }

    #[test]
    fn demultiplexes_transfer_frames() {
        let master_channels = [master_channel(TransferFrameType::VariableLength, false)];

        let mut master_channel_demultiplexing_function = match MasterChannelDemultiplexingFunction::new(physical_channel(TransferFrameType::VariableLength, 16, false), &master_channels, &mut []) {
            Ok(master_channel_demultiplexing_function) => master_channel_demultiplexing_function,
            Err(master_channel_demultiplexing_function_error) => panic!("invalid master channel demultiplexing function: {:?}", master_channel_demultiplexing_function_error),
        };

        let mut transfer_frame = TRANSFER_FRAME;

        assert_eq!(master_channel_demultiplexing_function.demultiplex(&transfer_frame), Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelReception(master_channel_identifier(SPACECRAFT_IDENTIFIER)))));
        assert_eq!(master_channel_demultiplexing_function.demultiplex(&transfer_frame[..3]), Err(MasterChannelDemultiplexingFunctionError::InvalidTransferFrameLength));

        transfer_frame[1] = 0x24;

        assert_eq!(master_channel_demultiplexing_function.demultiplex(&transfer_frame), Ok(None));
    }

    #[test]
    fn delivers_frame_loss_flags() {
        let master_channels = [master_channel(TransferFrameType::VariableLength, false)];
        let mut master_channel_frame_service_access_points = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(SPACECRAFT_IDENTIFIER))];

        let mut master_channel_demultiplexing_function = match MasterChannelDemultiplexingFunction::new(physical_channel(TransferFrameType::VariableLength, 16, false), &master_channels, &mut master_channel_frame_service_access_points) {
            Ok(master_channel_demultiplexing_function) => master_channel_demultiplexing_function,
            Err(master_channel_demultiplexing_function_error) => panic!("invalid master channel demultiplexing function: {:?}", master_channel_demultiplexing_function_error),
        };

        assert_eq!(master_channel_demultiplexing_function.demultiplex(&TRANSFER_FRAME), Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier: master_channel_identifier(SPACECRAFT_IDENTIFIER), frame_loss_flag: false })));

        master_channel_demultiplexing_function.frame_loss_signal();

        assert!(master_channel_demultiplexing_function.master_channel_frame_service_access_points()[0].frame_loss_flag);
        assert_eq!(master_channel_demultiplexing_function.demultiplex(&TRANSFER_FRAME), Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier: master_channel_identifier(SPACECRAFT_IDENTIFIER), frame_loss_flag: true })));
        assert_eq!(master_channel_demultiplexing_function.demultiplex(&TRANSFER_FRAME), Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier: master_channel_identifier(SPACECRAFT_IDENTIFIER), frame_loss_flag: false })));
    }
}
