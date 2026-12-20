pub use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunctionError;
pub use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingRoute;
pub use crate::function::master_channel_demultiplexing_function::MasterChannelFrameServiceAccessPoint;

use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service::MasterChannelIdentifier;

/// CCSDS 732.0-B-5 - 4.3.6 Master Channel Demultiplexing Function
pub struct MasterChannelDemultiplexingFunction<'c, 'b> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
    master_channel_frame_service_access_points: &'b mut [MasterChannelFrameServiceAccessPoint],
}

impl<'c, 'b> MasterChannelDemultiplexingFunction<'c, 'b> {
    /// CCSDS 732.0-B-5 - 4.3.6 Master Channel Demultiplexing Function
    pub fn new(physical_channel: PhysicalChannelManagedParameters<'c>, master_channel_frame_service_access_points: &'b mut [MasterChannelFrameServiceAccessPoint]) -> Result<Self, MasterChannelDemultiplexingFunctionError> {
        if let Err(managed_parameters_error) = physical_channel.validate() {
            return Err(MasterChannelDemultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        for master_channel_frame_service_access_point in master_channel_frame_service_access_points.iter() {
            if !physical_channel.matches(&master_channel_frame_service_access_point.master_channel_identifier) {
                return Err(MasterChannelDemultiplexingFunctionError::InvalidMasterChannelIdentifier);
            }
        }

        Ok(Self { physical_channel, master_channel_frame_service_access_points })
    }

    /// CCSDS 732.0-B-5 - 3.8 Master Channel Frame Service
    pub fn master_channel_frame_service_access_points(&self) -> &[MasterChannelFrameServiceAccessPoint] {
        self.master_channel_frame_service_access_points
    }

    /// CCSDS 732.0-B-5 - 4.3.6.2 Master Channel Demultiplexing Function
    pub fn demultiplex(&mut self, transfer_frame: &[u8]) -> Result<Option<MasterChannelDemultiplexingRoute>, MasterChannelDemultiplexingFunctionError> {
        if transfer_frame.len() != self.physical_channel.transfer_frame_length {
            return Err(MasterChannelDemultiplexingFunctionError::InvalidTransferFrameLength);
        }

        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        let transfer_frame_primary_header = match TransferFramePrimaryHeader::new(&transfer_frame[transfer_frame_primary_header_start..transfer_frame_primary_header_end]) {
            Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
            Err(transfer_frame_primary_header_error) => return Err(MasterChannelDemultiplexingFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
        };

        let master_channel_identifier = MasterChannelIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header);

        if !self.physical_channel.matches(&master_channel_identifier) {
            return Ok(None);
        }

        for master_channel_frame_service_access_point in self.master_channel_frame_service_access_points.iter_mut() {
            if master_channel_frame_service_access_point.master_channel_identifier == master_channel_identifier {
                let frame_loss_flag = master_channel_frame_service_access_point.frame_loss_flag;

                master_channel_frame_service_access_point.frame_loss_flag = false;

                return Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier, frame_loss_flag }));
            }
        }

        Ok(Some(MasterChannelDemultiplexingRoute::VirtualChannelDemultiplexing(master_channel_identifier)))
    }

    /// CCSDS 732.0-B-5 - 4.3.6.4 Master Channel Demultiplexing Function
    pub fn frame_loss_signal(&mut self) {
        for master_channel_frame_service_access_point in self.master_channel_frame_service_access_points.iter_mut() {
            master_channel_frame_service_access_point.frame_loss_flag = true;
        }
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunctionError;
    use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingRoute;
    use crate::function::master_channel_demultiplexing_function::MasterChannelFrameServiceAccessPoint;
    use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
    use crate::service::test::master_channel_identifier;

    fn transfer_frame(spacecraft_identifier: u8) -> [u8; 8] {
        [0x40 | (spacecraft_identifier >> 2), (spacecraft_identifier << 6) | 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
    }

    #[test]
    fn rejects_invalid_managed_parameters() {
        let mut master_channel_frame_service_access_points = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(3))];

        assert!(MasterChannelDemultiplexingFunction::new(physical_channel(8), &mut []).is_ok());
        assert!(matches!(MasterChannelDemultiplexingFunction::new(physical_channel(8), &mut master_channel_frame_service_access_points), Err(MasterChannelDemultiplexingFunctionError::InvalidMasterChannelIdentifier)));
        assert!(matches!(MasterChannelDemultiplexingFunction::new(physical_channel(7), &mut []), Err(MasterChannelDemultiplexingFunctionError::ManagedParametersError(_))));
    }

    #[test]
    fn demultiplexes_transfer_frames() {
        let mut master_channel_frame_service_access_points = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(2))];

        let mut master_channel_demultiplexing_function = match MasterChannelDemultiplexingFunction::new(physical_channel(8), &mut master_channel_frame_service_access_points) {
            Ok(master_channel_demultiplexing_function) => master_channel_demultiplexing_function,
            Err(master_channel_demultiplexing_function_error) => panic!("invalid master channel demultiplexing function: {:?}", master_channel_demultiplexing_function_error),
        };

        assert_eq!(master_channel_demultiplexing_function.master_channel_frame_service_access_points(), &[MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(2))]);
        assert_eq!(master_channel_demultiplexing_function.demultiplex(&transfer_frame(1)), Ok(Some(MasterChannelDemultiplexingRoute::VirtualChannelDemultiplexing(master_channel_identifier(1)))));
        assert_eq!(master_channel_demultiplexing_function.demultiplex(&transfer_frame(2)), Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier: master_channel_identifier(2), frame_loss_flag: false })));
        assert_eq!(master_channel_demultiplexing_function.demultiplex(&transfer_frame(3)), Ok(None));
        assert_eq!(master_channel_demultiplexing_function.demultiplex(&transfer_frame(1)[..7]), Err(MasterChannelDemultiplexingFunctionError::InvalidTransferFrameLength));

        let mut invalid_transfer_frame_version_number = transfer_frame(1);

        invalid_transfer_frame_version_number[0] = 0x00;

        assert_eq!(master_channel_demultiplexing_function.demultiplex(&invalid_transfer_frame_version_number), Ok(None));
    }

    #[test]
    fn delivers_frame_loss_flag_after_frame_loss_signal() {
        let mut master_channel_frame_service_access_points = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(1)), MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(2))];

        let mut master_channel_demultiplexing_function = match MasterChannelDemultiplexingFunction::new(physical_channel(8), &mut master_channel_frame_service_access_points) {
            Ok(master_channel_demultiplexing_function) => master_channel_demultiplexing_function,
            Err(master_channel_demultiplexing_function_error) => panic!("invalid master channel demultiplexing function: {:?}", master_channel_demultiplexing_function_error),
        };

        master_channel_demultiplexing_function.frame_loss_signal();

        assert_eq!(master_channel_demultiplexing_function.demultiplex(&transfer_frame(1)), Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier: master_channel_identifier(1), frame_loss_flag: true })));
        assert_eq!(master_channel_demultiplexing_function.demultiplex(&transfer_frame(1)), Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier: master_channel_identifier(1), frame_loss_flag: false })));
        assert_eq!(master_channel_demultiplexing_function.demultiplex(&transfer_frame(2)), Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier: master_channel_identifier(2), frame_loss_flag: true })));
    }
}
