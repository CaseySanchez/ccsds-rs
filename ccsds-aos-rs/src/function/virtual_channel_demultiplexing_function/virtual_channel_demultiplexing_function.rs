pub use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunctionError;
pub use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingRoute;
pub use crate::function::virtual_channel_demultiplexing_function::VirtualChannelFrameServiceAccessPoint;

use crate::function::VirtualChannelFrameCount;
use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::aos_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;

/// CCSDS 732.0-B-5 - 4.3.5 Virtual Channel Demultiplexing Function
pub struct VirtualChannelDemultiplexingFunction<'c, 'b> {
    master_channel_identifier: MasterChannelIdentifier,
    valid_virtual_channel_identifiers: &'c [u8],
    virtual_channel_frame_service_access_points: &'b mut [VirtualChannelFrameServiceAccessPoint],
}

impl<'c, 'b> VirtualChannelDemultiplexingFunction<'c, 'b> {
    /// CCSDS 732.0-B-5 - 4.3.5 Virtual Channel Demultiplexing Function
    pub fn new(master_channel: MasterChannelManagedParameters<'c>, virtual_channel_frame_service_access_points: &'b mut [VirtualChannelFrameServiceAccessPoint]) -> Result<Self, VirtualChannelDemultiplexingFunctionError> {
        if let Err(managed_parameters_error) = master_channel.validate() {
            return Err(VirtualChannelDemultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let master_channel_identifier = master_channel.master_channel_identifier();

        for virtual_channel_frame_service_access_point in virtual_channel_frame_service_access_points.iter() {
            if virtual_channel_frame_service_access_point.global_virtual_channel_identifier.master_channel_identifier != master_channel_identifier || !master_channel.valid_virtual_channel_identifiers.contains(&virtual_channel_frame_service_access_point.global_virtual_channel_identifier.virtual_channel_identifier) {
                return Err(VirtualChannelDemultiplexingFunctionError::InvalidVirtualChannelIdentifier);
            }
        }

        Ok(Self { master_channel_identifier, valid_virtual_channel_identifiers: master_channel.valid_virtual_channel_identifiers, virtual_channel_frame_service_access_points })
    }

    /// CCSDS 732.0-B-5 - 2.1.3 Addressing
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        self.master_channel_identifier == *master_channel_identifier
    }

    /// CCSDS 732.0-B-5 - 3.7 Virtual Channel Frame Service
    pub fn virtual_channel_frame_service_access_points(&self) -> &[VirtualChannelFrameServiceAccessPoint] {
        self.virtual_channel_frame_service_access_points
    }

    /// CCSDS 732.0-B-5 - 4.3.5.2 Virtual Channel Demultiplexing Function
    pub fn demultiplex(&mut self, transfer_frame: &[u8]) -> Result<Option<VirtualChannelDemultiplexingRoute>, VirtualChannelDemultiplexingFunctionError> {
        let transfer_frame_primary_header_start = 0usize;
        let transfer_frame_primary_header_end = transfer_frame_primary_header_start + TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;

        let transfer_frame_primary_header = match transfer_frame.get(transfer_frame_primary_header_start..transfer_frame_primary_header_end) {
            Some(transfer_frame_primary_header) => match TransferFramePrimaryHeader::new(transfer_frame_primary_header) {
                Ok(transfer_frame_primary_header) => transfer_frame_primary_header,
                Err(transfer_frame_primary_header_error) => return Err(VirtualChannelDemultiplexingFunctionError::TransferFramePrimaryHeaderError(transfer_frame_primary_header_error)),
            },
            None => return Err(VirtualChannelDemultiplexingFunctionError::InvalidTransferFrameLength),
        };

        if MasterChannelIdentifier::from_transfer_frame_primary_header(&transfer_frame_primary_header) != self.master_channel_identifier {
            return Err(VirtualChannelDemultiplexingFunctionError::InvalidMasterChannelIdentifier);
        }

        let virtual_channel_identifier = transfer_frame_primary_header.virtual_channel_identifier();

        if !self.valid_virtual_channel_identifiers.contains(&virtual_channel_identifier) {
            return Ok(None);
        }

        let global_virtual_channel_identifier = GlobalVirtualChannelIdentifier { master_channel_identifier: self.master_channel_identifier, virtual_channel_identifier };
        let virtual_channel_frame_count = VirtualChannelFrameCount::from_transfer_frame_primary_header(&transfer_frame_primary_header);

        for virtual_channel_frame_service_access_point in self.virtual_channel_frame_service_access_points.iter_mut() {
            if virtual_channel_frame_service_access_point.global_virtual_channel_identifier == global_virtual_channel_identifier {
                let frame_loss_flag = match &virtual_channel_frame_service_access_point.virtual_channel_frame_count {
                    Some(previous_virtual_channel_frame_count) => !virtual_channel_frame_count.follows(previous_virtual_channel_frame_count),
                    None => false,
                };

                virtual_channel_frame_service_access_point.virtual_channel_frame_count = Some(virtual_channel_frame_count);

                return Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier, frame_loss_flag }));
            }
        }

        Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(global_virtual_channel_identifier)))
    }
}

#[cfg(test)]
mod test {
    use crate::function::managed_parameters::test::master_channel;
    use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunctionError;
    use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingRoute;
    use crate::function::virtual_channel_demultiplexing_function::VirtualChannelFrameServiceAccessPoint;
    use crate::function::virtual_channel_demultiplexing_function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunction;
    use crate::service::test::global_virtual_channel_identifier;
    use crate::service::test::master_channel_identifier;

    fn transfer_frame(virtual_channel_identifier: u8, virtual_channel_frame_count: u8, virtual_channel_frame_count_cycle: Option<u8>) -> [u8; 8] {
        let signaling_field = match virtual_channel_frame_count_cycle {
            Some(virtual_channel_frame_count_cycle) => 0x40 | virtual_channel_frame_count_cycle,
            None => 0x00,
        };

        [0x40, 0x40 | virtual_channel_identifier, 0x00, 0x00, virtual_channel_frame_count, signaling_field, 0x00, 0x00]
    }

    #[test]
    fn rejects_invalid_managed_parameters() {
        let mut valid_access_points = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(1, 2))];
        let mut invalid_virtual_channel_identifier = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(1, 4))];
        let mut invalid_master_channel_identifier = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(2, 2))];

        assert!(VirtualChannelDemultiplexingFunction::new(master_channel(1), &mut valid_access_points).is_ok());
        assert!(matches!(VirtualChannelDemultiplexingFunction::new(master_channel(1), &mut invalid_virtual_channel_identifier), Err(VirtualChannelDemultiplexingFunctionError::InvalidVirtualChannelIdentifier)));
        assert!(matches!(VirtualChannelDemultiplexingFunction::new(master_channel(1), &mut invalid_master_channel_identifier), Err(VirtualChannelDemultiplexingFunctionError::InvalidVirtualChannelIdentifier)));
    }

    #[test]
    fn demultiplexes_transfer_frames() {
        let mut virtual_channel_frame_service_access_points = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(1, 2))];

        let mut virtual_channel_demultiplexing_function = match VirtualChannelDemultiplexingFunction::new(master_channel(1), &mut virtual_channel_frame_service_access_points) {
            Ok(virtual_channel_demultiplexing_function) => virtual_channel_demultiplexing_function,
            Err(virtual_channel_demultiplexing_function_error) => panic!("invalid virtual channel demultiplexing function: {:?}", virtual_channel_demultiplexing_function_error),
        };

        assert!(virtual_channel_demultiplexing_function.matches(&master_channel_identifier(1)));
        assert!(!virtual_channel_demultiplexing_function.matches(&master_channel_identifier(2)));
        assert_eq!(virtual_channel_demultiplexing_function.virtual_channel_frame_service_access_points(), &[VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(1, 2))]);
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(1, 0, None)), Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(global_virtual_channel_identifier(1, 1)))));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(2, 5, None)), Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), frame_loss_flag: false })));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(2, 6, None)), Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), frame_loss_flag: false })));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(2, 8, None)), Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), frame_loss_flag: true })));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(2, 9, Some(1))), Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), frame_loss_flag: false })));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(2, 10, Some(2))), Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 2), frame_loss_flag: true })));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(4, 0, None)), Ok(None));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(63, 0, None)), Ok(None));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(1, 0, None)[..5]), Err(VirtualChannelDemultiplexingFunctionError::InvalidTransferFrameLength));

        let mut invalid_master_channel_identifier = transfer_frame(1, 0, None);

        invalid_master_channel_identifier[1] = 0x81;

        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&invalid_master_channel_identifier), Err(VirtualChannelDemultiplexingFunctionError::InvalidMasterChannelIdentifier));
    }
}
