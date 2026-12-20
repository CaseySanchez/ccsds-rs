pub use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunctionError;
pub use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingRoute;
pub use crate::function::master_channel_demultiplexing_function::MasterChannelFrameServiceAccessPoint;

use crate::function::managed_parameters::PhysicalChannelManagedParameters;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service::MasterChannelIdentifier;

/// CCSDS 132.0-B-3 - 4.3.6 Master Channel Demultiplexing Function
pub struct MasterChannelDemultiplexingFunction<'c, 'b> {
    physical_channel: PhysicalChannelManagedParameters<'c>,
    master_channel_frame_service_access_points: &'b mut [MasterChannelFrameServiceAccessPoint],
}

impl<'c, 'b> MasterChannelDemultiplexingFunction<'c, 'b> {
    /// CCSDS 132.0-B-3 - 4.3.6 Master Channel Demultiplexing Function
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

    /// CCSDS 132.0-B-3 - 4.3.6.2 Master Channel Demultiplexing Function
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

        let master_channel_frame_count = transfer_frame_primary_header.master_channel_frame_count();

        for master_channel_frame_service_access_point in self.master_channel_frame_service_access_points.iter_mut() {
            if master_channel_frame_service_access_point.master_channel_identifier == master_channel_identifier {
                let frame_loss_flag = match master_channel_frame_service_access_point.master_channel_frame_count {
                    Some(previous_master_channel_frame_count) => master_channel_frame_count != previous_master_channel_frame_count.wrapping_add(1),
                    None => false,
                };

                master_channel_frame_service_access_point.master_channel_frame_count = Some(master_channel_frame_count);

                return Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier, frame_loss_flag }));
            }
        }

        Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelReception(master_channel_identifier)))
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::PhysicalChannelManagedParameters;
    use crate::function::managed_parameters::test::physical_channel;
    use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunctionError;
    use crate::function::master_channel_demultiplexing_function::MasterChannelDemultiplexingRoute;
    use crate::function::master_channel_demultiplexing_function::MasterChannelFrameServiceAccessPoint;
    use crate::function::master_channel_demultiplexing_function::master_channel_demultiplexing_function::MasterChannelDemultiplexingFunction;
    use crate::service::test::master_channel_identifier;

    const VALID_SPACECRAFT_IDENTIFIERS: [u16; 2] = [1, 2];

    fn transfer_frame(spacecraft_identifier: u8, master_channel_frame_count: u8) -> [u8; 8] {
        [0x00, spacecraft_identifier << 4, master_channel_frame_count, 0x00, 0x18, 0x00, 0x00, 0x00]
    }

    #[test]
    fn rejects_invalid_managed_parameters() {
        let mut master_channel_frame_service_access_points = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(2))];

        assert!(MasterChannelDemultiplexingFunction::new(physical_channel(8), &mut []).is_ok());
        assert!(matches!(MasterChannelDemultiplexingFunction::new(physical_channel(8), &mut master_channel_frame_service_access_points), Err(MasterChannelDemultiplexingFunctionError::InvalidMasterChannelIdentifier)));
        assert!(matches!(MasterChannelDemultiplexingFunction::new(physical_channel(7), &mut []), Err(MasterChannelDemultiplexingFunctionError::ManagedParametersError(_))));
    }

    #[test]
    fn demultiplexes_transfer_frames() {
        let mut master_channel_frame_service_access_points = [MasterChannelFrameServiceAccessPoint::new(master_channel_identifier(2))];
        let physical_channel = PhysicalChannelManagedParameters { valid_spacecraft_identifiers: &VALID_SPACECRAFT_IDENTIFIERS, ..physical_channel(8) };

        let mut master_channel_demultiplexing_function = match MasterChannelDemultiplexingFunction::new(physical_channel, &mut master_channel_frame_service_access_points) {
            Ok(master_channel_demultiplexing_function) => master_channel_demultiplexing_function,
            Err(master_channel_demultiplexing_function_error) => panic!("invalid master channel demultiplexing function: {:?}", master_channel_demultiplexing_function_error),
        };

        assert_eq!(master_channel_demultiplexing_function.demultiplex(&transfer_frame(1, 0)), Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelReception(master_channel_identifier(1)))));
        assert_eq!(master_channel_demultiplexing_function.demultiplex(&transfer_frame(2, 255)), Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier: master_channel_identifier(2), frame_loss_flag: false })));
        assert_eq!(master_channel_demultiplexing_function.demultiplex(&transfer_frame(2, 0)), Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier: master_channel_identifier(2), frame_loss_flag: false })));
        assert_eq!(master_channel_demultiplexing_function.demultiplex(&transfer_frame(2, 2)), Ok(Some(MasterChannelDemultiplexingRoute::MasterChannelFrameService { master_channel_identifier: master_channel_identifier(2), frame_loss_flag: true })));
        assert_eq!(master_channel_demultiplexing_function.demultiplex(&transfer_frame(3, 0)), Ok(None));
        assert_eq!(master_channel_demultiplexing_function.demultiplex(&transfer_frame(1, 0)[..7]), Err(MasterChannelDemultiplexingFunctionError::InvalidTransferFrameLength));

        let mut invalid_transfer_frame_version_number = transfer_frame(1, 0);

        invalid_transfer_frame_version_number[0] = 0x40;

        assert_eq!(master_channel_demultiplexing_function.demultiplex(&invalid_transfer_frame_version_number), Ok(None));
    }
}
