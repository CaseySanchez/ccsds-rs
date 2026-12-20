pub use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingFunctionError;
pub use crate::function::virtual_channel_demultiplexing_function::VirtualChannelDemultiplexingRoute;
pub use crate::function::virtual_channel_demultiplexing_function::VirtualChannelFrameServiceAccessPoint;

use crate::function::managed_parameters::MasterChannelManagedParameters;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::TRANSFER_FRAME_PRIMARY_HEADER_LENGTH;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::master_channel_identifier::TRANSFER_FRAME_VERSION_NUMBER_VERSION_1;
use crate::protocol_data_unit::tm_transfer_frame::transfer_frame_primary_header::transfer_frame_primary_header::TransferFramePrimaryHeader;
use crate::service::GlobalVirtualChannelIdentifier;
use crate::service::MasterChannelIdentifier;

/// CCSDS 132.0-B-3 - 4.3.4 Virtual Channel Demultiplexing Function
pub struct VirtualChannelDemultiplexingFunction<'c, 'b> {
    master_channel_identifier: MasterChannelIdentifier,
    valid_virtual_channel_identifiers: &'c [u8],
    virtual_channel_frame_service_access_points: &'b mut [VirtualChannelFrameServiceAccessPoint],
}

impl<'c, 'b> VirtualChannelDemultiplexingFunction<'c, 'b> {
    /// CCSDS 132.0-B-3 - 4.3.4 Virtual Channel Demultiplexing Function
    pub fn new(master_channel: MasterChannelManagedParameters<'c>, virtual_channel_frame_service_access_points: &'b mut [VirtualChannelFrameServiceAccessPoint]) -> Result<Self, VirtualChannelDemultiplexingFunctionError> {
        if let Err(managed_parameters_error) = master_channel.validate() {
            return Err(VirtualChannelDemultiplexingFunctionError::ManagedParametersError(managed_parameters_error));
        }

        let master_channel_identifier = MasterChannelIdentifier { transfer_frame_version_number: TRANSFER_FRAME_VERSION_NUMBER_VERSION_1, spacecraft_identifier: master_channel.spacecraft_identifier };

        for virtual_channel_frame_service_access_point in virtual_channel_frame_service_access_points.iter() {
            if virtual_channel_frame_service_access_point.global_virtual_channel_identifier.master_channel_identifier != master_channel_identifier || !master_channel.valid_virtual_channel_identifiers.contains(&virtual_channel_frame_service_access_point.global_virtual_channel_identifier.virtual_channel_identifier) {
                return Err(VirtualChannelDemultiplexingFunctionError::InvalidVirtualChannelIdentifier);
            }
        }

        Ok(Self { master_channel_identifier, valid_virtual_channel_identifiers: master_channel.valid_virtual_channel_identifiers, virtual_channel_frame_service_access_points })
    }

    /// CCSDS 132.0-B-3 - 2.1.3 Addressing
    pub fn matches(&self, master_channel_identifier: &MasterChannelIdentifier) -> bool {
        self.master_channel_identifier == *master_channel_identifier
    }

    /// CCSDS 132.0-B-3 - 4.3.4.2 Virtual Channel Demultiplexing Function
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
        let virtual_channel_frame_count = transfer_frame_primary_header.virtual_channel_frame_count();

        for virtual_channel_frame_service_access_point in self.virtual_channel_frame_service_access_points.iter_mut() {
            if virtual_channel_frame_service_access_point.global_virtual_channel_identifier == global_virtual_channel_identifier {
                let frame_loss_flag = match virtual_channel_frame_service_access_point.virtual_channel_frame_count {
                    Some(previous_virtual_channel_frame_count) => virtual_channel_frame_count != previous_virtual_channel_frame_count.wrapping_add(1),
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

    fn transfer_frame(virtual_channel_identifier: u8, virtual_channel_frame_count: u8) -> [u8; 8] {
        [0x00, 0x10 | (virtual_channel_identifier << 1), 0x00, virtual_channel_frame_count, 0x18, 0x00, 0x00, 0x00]
    }

    #[test]
    fn rejects_invalid_managed_parameters() {
        let mut virtual_channel_frame_service_access_points = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(1, 2))];

        assert!(VirtualChannelDemultiplexingFunction::new(master_channel(None, false), &mut []).is_ok());
        assert!(matches!(VirtualChannelDemultiplexingFunction::new(master_channel(None, false), &mut virtual_channel_frame_service_access_points), Err(VirtualChannelDemultiplexingFunctionError::InvalidVirtualChannelIdentifier)));

        virtual_channel_frame_service_access_points[0] = VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(2, 1));

        assert!(matches!(VirtualChannelDemultiplexingFunction::new(master_channel(None, false), &mut virtual_channel_frame_service_access_points), Err(VirtualChannelDemultiplexingFunctionError::InvalidVirtualChannelIdentifier)));
    }

    #[test]
    fn demultiplexes_transfer_frames() {
        let mut virtual_channel_frame_service_access_points = [VirtualChannelFrameServiceAccessPoint::new(global_virtual_channel_identifier(1, 1))];

        let mut virtual_channel_demultiplexing_function = match VirtualChannelDemultiplexingFunction::new(master_channel(None, false), &mut virtual_channel_frame_service_access_points) {
            Ok(virtual_channel_demultiplexing_function) => virtual_channel_demultiplexing_function,
            Err(virtual_channel_demultiplexing_function_error) => panic!("invalid virtual channel demultiplexing function: {:?}", virtual_channel_demultiplexing_function_error),
        };

        assert!(virtual_channel_demultiplexing_function.matches(&master_channel_identifier(1)));
        assert!(!virtual_channel_demultiplexing_function.matches(&master_channel_identifier(2)));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(0, 0)), Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelReception(global_virtual_channel_identifier(1, 0)))));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(1, 7)), Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1), frame_loss_flag: false })));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(1, 8)), Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1), frame_loss_flag: false })));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(1, 10)), Ok(Some(VirtualChannelDemultiplexingRoute::VirtualChannelFrameService { global_virtual_channel_identifier: global_virtual_channel_identifier(1, 1), frame_loss_flag: true })));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(2, 0)), Ok(None));
        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&transfer_frame(0, 0)[..5]), Err(VirtualChannelDemultiplexingFunctionError::InvalidTransferFrameLength));

        let mut other_master_channel = transfer_frame(0, 0);

        other_master_channel[1] = 0x20;

        assert_eq!(virtual_channel_demultiplexing_function.demultiplex(&other_master_channel), Err(VirtualChannelDemultiplexingFunctionError::InvalidMasterChannelIdentifier));
    }
}
